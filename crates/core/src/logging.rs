use chrono::Utc;
use std::backtrace::Backtrace;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use tracing_subscriber::fmt::MakeWriter;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::EnvFilter;

const MAX_LOG_BYTES: u64 = 5 * 1024 * 1024; // 5 MB rotation threshold

static ACTIVE_LOGS_DIR: OnceLock<PathBuf> = OnceLock::new();
static LOG_FILE_HANDLE: OnceLock<Arc<Mutex<File>>> = OnceLock::new();

pub fn logs_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("logs")
}

pub fn active_logs_dir(fallback_data_dir: &Path) -> PathBuf {
    ACTIVE_LOGS_DIR
        .get()
        .cloned()
        .unwrap_or_else(|| logs_dir(fallback_data_dir))
}

fn ensure_writable_logs_dir(data_dir: &Path) -> PathBuf {
    let primary = logs_dir(data_dir);
    if fs::create_dir_all(&primary).is_ok() {
        return primary;
    }
    let temp = std::env::temp_dir().join("FormingeOverlay").join("logs");
    let _ = fs::create_dir_all(&temp);
    temp
}

fn open_rotated_log_file(dir: &Path, filename: &str) -> io::Result<File> {
    let path = dir.join(filename);
    if let Ok(meta) = fs::metadata(&path) {
        if meta.len() > MAX_LOG_BYTES {
            let old = dir.join(format!("{filename}.old"));
            let _ = fs::remove_file(&old);
            let _ = fs::rename(&path, &old);
        }
    }
    OpenOptions::new().create(true).append(true).open(path)
}

#[derive(Clone)]
struct SyncFileWriter {
    file: Arc<Mutex<File>>,
}

struct SyncFileGuard {
    file: Arc<Mutex<File>>,
}

impl Write for SyncFileGuard {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if let Ok(mut f) = self.file.lock() {
            let n = f.write(buf)?;
            let _ = f.flush();
            Ok(n)
        } else {
            Ok(buf.len())
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        if let Ok(mut f) = self.file.lock() {
            f.flush()?;
        }
        Ok(())
    }
}

impl<'a> MakeWriter<'a> for SyncFileWriter {
    type Writer = SyncFileGuard;
    fn make_writer(&'a self) -> Self::Writer {
        SyncFileGuard {
            file: self.file.clone(),
        }
    }
}

pub fn append_line(dir: &Path, filename: &str, text: &str) {
    if let Ok(mut f) = open_rotated_log_file(dir, filename) {
        let _ = writeln!(f, "{text}");
        let _ = f.flush();
    }
}

pub fn write_crash_report(dir: &Path, summary: &str, details: &str) {
    let now = Utc::now().to_rfc3339();
    let report = format!(
        "=== FORMINGE OVERLAY CRASH REPORT ===\n\
         Time: {now}\n\
         Version: v{}\n\
         OS: {} ({})\n\
         Summary: {summary}\n\
         Details:\n{details}\n\
         =====================================\n",
        crate::state::APP_VERSION,
        std::env::consts::OS,
        std::env::consts::ARCH,
    );
    append_line(dir, "crash.log", &report);
    append_line(dir, "app.log", &format!("{now} ERROR [crash] {summary}"));
}

#[cfg(windows)]
pub fn show_error_dialog(title: &str, message: &str) {
    #[link(name = "user32")]
    extern "system" {
        fn MessageBoxW(
            hwnd: *mut core::ffi::c_void,
            text: *const u16,
            caption: *const u16,
            utype: u32,
        ) -> i32;
    }
    const MB_OK: u32 = 0x0000_0000;
    const MB_ICONERROR: u32 = 0x0000_0010;
    let wide_title: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
    let wide_msg: Vec<u16> = message.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        let _ = MessageBoxW(
            std::ptr::null_mut(),
            wide_msg.as_ptr(),
            wide_title.as_ptr(),
            MB_OK | MB_ICONERROR,
        );
    }
}

#[cfg(not(windows))]
pub fn show_error_dialog(_title: &str, _message: &str) {}

pub fn init_logging(data_dir: &Path, app_label: &str) -> PathBuf {
    let dir = ensure_writable_logs_dir(data_dir);
    let _ = ACTIVE_LOGS_DIR.set(dir.clone());

    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,piratetok_live_rs=info,cpal=warn"));

    let file_handle = LOG_FILE_HANDLE.get_or_init(|| {
        let f = open_rotated_log_file(&dir, "app.log").unwrap_or_else(|_| {
            let fallback = std::env::temp_dir().join("forminge-overlay-app.log");
            OpenOptions::new()
                .create(true)
                .append(true)
                .open(fallback)
                .expect("cannot open fallback log file")
        });
        Arc::new(Mutex::new(f))
    });

    let file_writer = SyncFileWriter {
        file: file_handle.clone(),
    };

    let stderr_layer = tracing_subscriber::fmt::layer()
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .with_target(true);
    let file_layer = tracing_subscriber::fmt::layer()
        .with_writer(file_writer)
        .with_ansi(false)
        .with_target(true);

    let _ = tracing_subscriber::registry()
        .with(filter)
        .with(stderr_layer)
        .with(file_layer)
        .try_init();

    // Install panic hook that flushes crash.log and surfaces a visible Windows dialog
    let hook_dir = dir.clone();
    std::panic::set_hook(Box::new(move |info| {
        let payload = info
            .payload()
            .downcast_ref::<&str>()
            .copied()
            .or_else(|| info.payload().downcast_ref::<String>().map(String::as_str))
            .unwrap_or("Unknown panic payload");
        let location = info
            .location()
            .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
            .unwrap_or_else(|| "unknown location".to_string());
        let bt = Backtrace::force_capture();
        let summary = format!("Panic at {location}: {payload}");
        let details = format!("Backtrace:\n{bt}");
        write_crash_report(&hook_dir, &summary, &details);

        let popup_msg = format!(
            "Forminge Overlay mengalami error saat berjalan:\n\n{payload}\n({location})\n\nFile log tersimpan di:\n{}",
            hook_dir.display()
        );
        show_error_dialog("Forminge Overlay - Error", &popup_msg);
    }));

    tracing::info!(
        "=== Starting {app_label} v{} | OS={} ARCH={} | logs={} | data={} ===",
        crate::state::APP_VERSION,
        std::env::consts::OS,
        std::env::consts::ARCH,
        dir.display(),
        data_dir.display()
    );
    if let Ok(exe) = std::env::current_exe() {
        tracing::info!("Executable path: {}", exe.display());
    }

    dir
}

fn read_tail(path: &Path, max_lines: usize) -> String {
    let Ok(content) = fs::read_to_string(path) else {
        return String::new();
    };
    let lines: Vec<&str> = content.lines().collect();
    let start = lines.len().saturating_sub(max_lines);
    lines[start..].join("\n")
}

pub fn read_recent_logs(data_dir: &Path, max_lines: usize) -> serde_json::Value {
    let dir = active_logs_dir(data_dir);
    let _ = fs::create_dir_all(&dir);
    let app_log = read_tail(&dir.join("app.log"), max_lines);
    let crash_log = read_tail(&dir.join("crash.log"), max_lines);
    serde_json::json!({
        "logs_dir": dir.to_string_lossy().to_string(),
        "app_log": app_log,
        "crash_log": crash_log,
        "has_crash": !crash_log.trim().is_empty(),
    })
}

pub fn open_folder_in_os(dir: &Path) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|e| format!("Failed creating logs folder: {e}"))?;
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg(dir)
            .spawn()
            .map_err(|e| format!("Failed opening Explorer: {e}"))?;
        return Ok(());
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(dir)
            .spawn()
            .map_err(|e| format!("Failed opening Finder: {e}"))?;
        return Ok(());
    }
    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(dir)
            .spawn()
            .map_err(|e| format!("Failed opening file manager: {e}"))?;
        return Ok(());
    }
    #[allow(unreachable_code)]
    Err("Unsupported platform".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_log_dir_and_reads_tail() {
        let dir = tempfile::tempdir().unwrap();
        let ldir = ensure_writable_logs_dir(dir.path());
        append_line(&ldir, "app.log", "line 1");
        append_line(&ldir, "app.log", "line 2");
        append_line(&ldir, "app.log", "line 3");
        write_crash_report(&ldir, "test crash", "detail info");

        let app_tail = read_tail(&ldir.join("app.log"), 2);
        assert!(app_tail.contains("line 3"));
        assert!(app_tail.contains("test crash"));
        let crash = fs::read_to_string(ldir.join("crash.log")).unwrap();
        assert!(crash.contains("FORMINGE OVERLAY CRASH REPORT"));
        assert!(crash.contains("detail info"));
    }
}
