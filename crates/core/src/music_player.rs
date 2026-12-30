use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, SystemTime};

#[derive(Debug, Clone, Default)]
pub struct BuiltinPlayerSnapshot {
    pub track_id: Option<String>,
    pub playing: bool,
    pub loading: bool,
    pub position_secs: u64,
    pub duration_secs: u64,
    pub ended_track_id: Option<String>,
    pub error: Option<String>,
    pub ytdlp_available: bool,
    pub ytdlp_status: String,
    pub web_player_active: bool,
}

#[cfg(feature = "audio-capture")]
enum PlayerCmd {
    LoadAndPlay {
        track_id: String,
        path: PathBuf,
        volume: f32,
        known_duration: u64,
        output_device: Option<String>,
    },
    Pause,
    Resume,
    Stop,
    SetVolume(f32),
    Seek(u64),
    SetOutputDevice(Option<String>),
}

/// Clean-room lightweight built-in audio player handle.
/// Uses `yt-dlp` (optional, user-downloaded or on PATH) + `rodio` (mp3/m4a AAC) with a single
/// rotating cache file (`data_dir/cache/current_track.<ext>`) to minimize RAM and disk footprint.
/// Sleeps at 0% CPU when idle or paused.
#[derive(Clone)]
pub struct MusicPlayerHandle {
    data_dir: PathBuf,
    status: Arc<Mutex<BuiltinPlayerSnapshot>>,
    load_gen: Arc<std::sync::atomic::AtomicU64>,
    #[cfg(feature = "audio-capture")]
    cmd_tx: std::sync::mpsc::Sender<PlayerCmd>,
}

impl MusicPlayerHandle {
    pub fn new(data_dir: PathBuf) -> Self {
        let has_ytdlp = detect_ytdlp(&data_dir).is_some();
        let status = Arc::new(Mutex::new(BuiltinPlayerSnapshot {
            ytdlp_available: has_ytdlp,
            ytdlp_status: if has_ytdlp {
                "ready".to_string()
            } else {
                "missing".to_string()
            },
            ..Default::default()
        }));

        #[cfg(feature = "audio-capture")]
        let cmd_tx = spawn_audio_thread(Arc::clone(&status));

        Self {
            data_dir,
            status,
            load_gen: Arc::new(std::sync::atomic::AtomicU64::new(0)),
            #[cfg(feature = "audio-capture")]
            cmd_tx,
        }
    }

    pub fn snapshot(&self) -> BuiltinPlayerSnapshot {
        self.status.lock().map(|g| g.clone()).unwrap_or_default()
    }

    pub fn take_ended_track(&self) -> Option<String> {
        self.status.lock().ok().and_then(|mut g| g.ended_track_id.take())
    }

    pub fn refresh_ytdlp_detection(&self) -> bool {
        let avail = detect_ytdlp(&self.data_dir).is_some();
        if let Ok(mut g) = self.status.lock() {
            g.ytdlp_available = avail;
            if g.ytdlp_status != "downloading" {
                g.ytdlp_status = if avail {
                    "ready".to_string()
                } else {
                    "missing".to_string()
                };
            }
        }
        avail
    }

    pub fn set_ytdlp_status(&self, avail: bool, status_str: impl Into<String>, err: Option<String>) {
        if let Ok(mut g) = self.status.lock() {
            g.ytdlp_available = avail;
            g.ytdlp_status = status_str.into();
            g.error = err;
        }
    }

    pub fn set_web_player_active(&self, active: bool) {
        if let Ok(mut g) = self.status.lock() {
            g.web_player_active = active;
        }
    }

    pub fn apply_web_player_event(
        &self,
        track_id: Option<String>,
        playing: bool,
        position_secs: u64,
        duration_secs: u64,
        ended: bool,
    ) {
        if let Ok(mut g) = self.status.lock() {
            g.web_player_active = true;
            if let Some(ref tid) = track_id {
                g.track_id = Some(tid.clone());
            }
            g.playing = playing;
            g.loading = false;
            g.position_secs = position_secs;
            if duration_secs > 0 {
                g.duration_secs = duration_secs;
            }
            if ended {
                g.playing = false;
                if let Some(tid) = track_id.or_else(|| g.track_id.clone()) {
                    g.ended_track_id = Some(tid);
                }
            }
        }
    }

    pub fn pause(&self) {
        #[cfg(feature = "audio-capture")]
        let _ = self.cmd_tx.send(PlayerCmd::Pause);
        if let Ok(mut g) = self.status.lock() {
            g.playing = false;
        }
    }

    pub fn resume(&self) {
        #[cfg(feature = "audio-capture")]
        let _ = self.cmd_tx.send(PlayerCmd::Resume);
        if let Ok(mut g) = self.status.lock() {
            if g.track_id.is_some() {
                g.playing = true;
            }
        }
    }

    pub fn stop(&self) {
        self.load_gen.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        #[cfg(feature = "audio-capture")]
        let _ = self.cmd_tx.send(PlayerCmd::Stop);
        if let Ok(mut g) = self.status.lock() {
            g.playing = false;
            g.loading = false;
            g.position_secs = 0;
            g.ended_track_id = None;
        }
    }

    pub fn set_volume(&self, volume: f32) {
        let v = volume.clamp(0.0, 1.0);
        #[cfg(feature = "audio-capture")]
        let _ = self.cmd_tx.send(PlayerCmd::SetVolume(v));
        let _ = v;
    }

    pub fn set_output_device(&self, device: Option<String>) {
        let clean = device.map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
        #[cfg(feature = "audio-capture")]
        let _ = self.cmd_tx.send(PlayerCmd::SetOutputDevice(clean));
        let _ = clean;
    }

    pub fn seek(&self, secs: u64) {
        #[cfg(feature = "audio-capture")]
        let _ = self.cmd_tx.send(PlayerCmd::Seek(secs));
        if let Ok(mut g) = self.status.lock() {
            g.position_secs = secs;
        }
    }

    /// Downloads the active YouTube track into a single rotating cache file via `yt-dlp`
    /// and starts native `rodio` playback. If `yt-dlp` is not yet installed, automatically
    /// downloads it once on first play so the user can play music directly without Aeri.
    pub async fn load_and_play_youtube(
        &self,
        http_client: &reqwest::Client,
        track_id: String,
        known_duration: u64,
        volume: f32,
        output_device: Option<String>,
    ) -> Result<bool, String> {
        if !crate::music_resolver::is_valid_video_id(&track_id) {
            return Err("ID video YouTube tidak valid.".to_string());
        }

        let my_gen = self.load_gen.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
        if let Ok(mut g) = self.status.lock() {
            g.track_id = Some(track_id.clone());
            g.loading = true;
            g.playing = false;
            g.position_secs = 0;
            g.duration_secs = known_duration;
            g.ended_track_id = None;
            g.error = None;
        }

        let ytdlp_bin = match detect_ytdlp(&self.data_dir) {
            Some(p) => {
                self.set_ytdlp_status(true, "ready", None);
                maybe_spawn_ytdlp_refresh(http_client.clone(), self.data_dir.clone(), &p);
                p
            }
            None => {
                self.set_ytdlp_status(false, "downloading", None);
                match download_ytdlp(http_client, &self.data_dir).await {
                    Ok(p) => {
                        self.set_ytdlp_status(true, "ready", None);
                        p
                    }
                    Err(e) => {
                        self.set_ytdlp_status(false, "error", Some(e.clone()));
                        if let Ok(mut g) = self.status.lock() {
                            g.loading = false;
                        }
                        return Err(format!("Gagal menyiapkan mesin audio (yt-dlp): {e}"));
                    }
                }
            }
        };

        if self.load_gen.load(std::sync::atomic::Ordering::SeqCst) != my_gen {
            return Ok(false);
        }

        let cache_dir = self.data_dir.join("cache");
        let cache_res = download_track_with_ytdlp(&ytdlp_bin, &cache_dir, &track_id).await;

        if self.load_gen.load(std::sync::atomic::Ordering::SeqCst) != my_gen {
            return Ok(false);
        }

        let audio_path = match cache_res {
            Ok(p) => p,
            Err(e) => {
                if let Ok(mut g) = self.status.lock() {
                    g.loading = false;
                    g.error = Some(e.clone());
                }
                return Err(e);
            }
        };

        #[cfg(feature = "audio-capture")]
        {
            let clean_out = output_device
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
            let _ = self.cmd_tx.send(PlayerCmd::LoadAndPlay {
                track_id,
                path: audio_path,
                volume: volume.clamp(0.0, 1.0),
                known_duration,
                output_device: clean_out,
            });
            Ok(true)
        }
        #[cfg(not(feature = "audio-capture"))]
        {
            let _ = (audio_path, volume, output_device);
            if let Ok(mut g) = self.status.lock() {
                g.loading = false;
            }
            Ok(false)
        }
    }
}

pub fn ytdlp_bin_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("bin")
}

pub fn ytdlp_local_path(data_dir: &Path) -> PathBuf {
    let fname = if cfg!(windows) { "yt-dlp.exe" } else { "yt-dlp" };
    ytdlp_bin_dir(data_dir).join(fname)
}

pub fn detect_ytdlp(data_dir: &Path) -> Option<PathBuf> {
    let fname = if cfg!(windows) { "yt-dlp.exe" } else { "yt-dlp" };
    let mut candidates: Vec<PathBuf> = Vec::new();

    // 1. Check bundled binary packaged with the installer next to the executable
    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(exe_dir) = exe_path.parent() {
            for cand in [
                exe_dir.join(fname),
                exe_dir.join("resources").join(fname),
                exe_dir.join("bin").join(fname),
            ] {
                if cand.is_file() {
                    candidates.push(cand);
                }
            }
        }
    }

    // 2. Check user data directory cache (may hold a newer auto-updated binary)
    let local = ytdlp_local_path(data_dir);
    if local.is_file() {
        candidates.push(local);
    }

    if !candidates.is_empty() {
        // Pick the newest binary by mtime so an updated user copy isn't shadowed by an older bundled exe.
        candidates.sort_by_key(|p| {
            std::fs::metadata(p)
                .and_then(|m| m.modified())
                .ok()
        });
        return candidates.pop();
    }

    // 3. Fallback to system PATH
    if let Some(paths) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&paths) {
            let cand = dir.join(fname);
            if cand.is_file() {
                return Some(cand);
            }
        }
    }
    None
}

const YTDLP_RELEASE_BASE: &str = "https://github.com/yt-dlp/yt-dlp/releases/latest/download";
const YTDLP_REFRESH_MAX_AGE: Duration = Duration::from_secs(7 * 24 * 3600);
static YTDLP_REFRESHING: AtomicBool = AtomicBool::new(false);
static YTDLP_DOWNLOAD_LOCK: OnceLock<tokio::sync::Mutex<()>> = OnceLock::new();

pub fn ytdlp_asset_name() -> &'static str {
    if cfg!(windows) {
        "yt-dlp.exe"
    } else if cfg!(target_os = "macos") {
        "yt-dlp_macos"
    } else {
        "yt-dlp_linux"
    }
}

pub fn parse_sha256_sum_for_asset(sums_text: &str, asset_name: &str) -> Option<String> {
    for raw in sums_text.lines() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        let mut parts = line.split_whitespace();
        let digest = parts.next()?;
        let file = parts.next()?.trim_start_matches('*');
        if file == asset_name
            && digest.len() == 64
            && digest.bytes().all(|b| b.is_ascii_hexdigit())
        {
            return Some(digest.to_ascii_lowercase());
        }
    }
    None
}

pub fn verify_sha256_digest(bytes: &[u8], expected_hex: &str) -> bool {
    let expected = expected_hex.trim().to_ascii_lowercase();
    if expected.len() != 64 || !expected.bytes().all(|b| b.is_ascii_hexdigit()) {
        return false;
    }
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let actual = format!("{:x}", hasher.finalize());
    actual == expected
}

pub fn ytdlp_is_stale(path: &Path, max_age: Duration) -> bool {
    let Ok(meta) = std::fs::metadata(path) else {
        return false;
    };
    let Ok(modified) = meta.modified() else {
        return false;
    };
    SystemTime::now()
        .duration_since(modified)
        .map(|age| age >= max_age)
        .unwrap_or(false)
}

fn maybe_spawn_ytdlp_refresh(client: reqwest::Client, data_dir: PathBuf, active_bin: &Path) {
    if !ytdlp_is_stale(active_bin, YTDLP_REFRESH_MAX_AGE) {
        return;
    }
    if YTDLP_REFRESHING.swap(true, Ordering::AcqRel) {
        return;
    }
    tracing::info!("yt-dlp at {} is >= 7 days old; refreshing in background...", active_bin.display());
    tokio::spawn(async move {
        match download_ytdlp(&client, &data_dir).await {
            Ok(p) => tracing::info!("Background yt-dlp refresh succeeded: {}", p.display()),
            Err(e) => tracing::warn!("Background yt-dlp refresh skipped: {e}"),
        }
        YTDLP_REFRESHING.store(false, Ordering::Release);
    });
}

pub async fn download_ytdlp(client: &reqwest::Client, data_dir: &Path) -> Result<PathBuf, String> {
    let _guard = YTDLP_DOWNLOAD_LOCK
        .get_or_init(|| tokio::sync::Mutex::new(()))
        .lock()
        .await;

    let asset = ytdlp_asset_name();
    let sums_url = format!("{YTDLP_RELEASE_BASE}/SHA2-256SUMS");
    let url = format!("{YTDLP_RELEASE_BASE}/{asset}");

    tracing::info!("Fetching official yt-dlp SHA2-256SUMS from {sums_url}");
    let sums_resp = client
        .get(&sums_url)
        .timeout(Duration::from_secs(20))
        .send()
        .await
        .map_err(|e| format!("Gagal mengunduh checksum yt-dlp: {e}"))?;
    if !sums_resp.status().is_success() {
        return Err(format!("Unduhan SHA2-256SUMS gagal (HTTP {})", sums_resp.status()));
    }
    let sums_text = sums_resp
        .text()
        .await
        .map_err(|e| format!("Gagal membaca SHA2-256SUMS: {e}"))?;
    let expected_sha = parse_sha256_sum_for_asset(&sums_text, asset)
        .ok_or_else(|| format!("Checksum resmi untuk {asset} tidak ditemukan di SHA2-256SUMS."))?;

    tracing::info!("Downloading yt-dlp binary from {url}");
    let resp = client
        .get(&url)
        .timeout(Duration::from_secs(120))
        .send()
        .await
        .map_err(|e| format!("Gagal mengunduh yt-dlp: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("Unduhan yt-dlp gagal (HTTP {})", resp.status()));
    }
    let bytes = resp
        .bytes()
        .await
        .map_err(|e| format!("Gagal membaca binary yt-dlp: {e}"))?;
    if bytes.len() < 1_000_000 {
        return Err("File yt-dlp tidak lengkap / terlalu kecil.".to_string());
    }
    if !verify_sha256_digest(&bytes, &expected_sha) {
        return Err("Verifikasi SHA-256 yt-dlp gagal (file tidak cocok dengan rilis resmi).".to_string());
    }

    let dir = ytdlp_bin_dir(data_dir);
    std::fs::create_dir_all(&dir).map_err(|e| format!("Gagal membuat folder bin: {e}"))?;
    let target = ytdlp_local_path(data_dir);
    let tmp = target.with_extension("download");
    std::fs::write(&tmp, &bytes).map_err(|e| format!("Gagal menyimpan yt-dlp: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(meta) = std::fs::metadata(&tmp) {
            let mut perms = meta.permissions();
            perms.set_mode(0o755);
            let _ = std::fs::set_permissions(&tmp, perms);
        }
    }
    if let Err(e) = std::fs::rename(&tmp, &target) {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("Gagal memindahkan yt-dlp: {e}"));
    }
    tracing::info!("Verified yt-dlp ready at {} (sha256={expected_sha})", target.display());
    Ok(target)
}

fn cleanup_old_cache_files(cache_dir: &Path) {
    if let Ok(entries) = std::fs::read_dir(cache_dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with("current_track.") {
                let _ = std::fs::remove_file(entry.path());
            }
        }
    }
}

const YTDLP_FMT_AUDIO: &str =
    "bestaudio[ext=m4a][acodec^=mp4a]/bestaudio[ext=m4a]/140/bestaudio[ext=mp3]/bestaudio[ext=ogg][acodec^=vorbis]";
const YTDLP_FMT_HLS_MP4: &str =
    "bestaudio[ext=m4a][acodec^=mp4a]/bestaudio[ext=m4a]/140/bestaudio[ext=mp3]/bestaudio[ext=ogg][acodec^=vorbis]/best[ext=mp4][acodec^=mp4a][height<=360]/91/92";

fn is_non_retryable_ytdlp_error(err: &str) -> bool {
    let lower = err.to_ascii_lowercase();
    lower.contains("private video")
        || lower.contains("video unavailable")
        || lower.contains("has been removed")
        || lower.contains("this video is not available")
        || lower.contains("sign in to confirm your age")
        || lower.contains("members-only")
}

async fn run_ytdlp_attempt(
    ytdlp_bin: &Path,
    cache_dir: &Path,
    track_id: &str,
    format_spec: &str,
    extractor_args: Option<&str>,
    no_cache: bool,
) -> Result<PathBuf, String> {
    cleanup_old_cache_files(cache_dir);
    let out_tpl = cache_dir.join("current_track.%(ext)s");
    let url = format!("https://www.youtube.com/watch?v={track_id}");

    let mut cmd = tokio::process::Command::new(ytdlp_bin);
    cmd.args([
        "-f",
        format_spec,
        "--no-playlist",
        "--no-part",
        "--no-warnings",
        "--force-overwrites",
        "--retries",
        "2",
        "--fragment-retries",
        "2",
        "-o",
        &out_tpl.to_string_lossy(),
    ]);
    if no_cache {
        cmd.arg("--no-cache-dir");
    }
    if let Some(ext_args) = extractor_args {
        cmd.args(["--extractor-args", ext_args]);
    }
    cmd.arg(&url);

    #[cfg(windows)]
    {
        // CREATE_NO_WINDOW prevents flashing console popup on Windows.
        cmd.creation_flags(0x08000000);
    }

    let output = tokio::time::timeout(Duration::from_secs(35), cmd.output())
        .await
        .map_err(|_| "Timeout mengunduh audio via yt-dlp.".to_string())?
        .map_err(|e| format!("Gagal menjalankan yt-dlp: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let snippet = stderr
            .lines()
            .rev()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("gagal ekstraksi audio");
        return Err(format!("yt-dlp error: {snippet}"));
    }

    let entries = std::fs::read_dir(cache_dir)
        .map_err(|e| format!("Gagal membaca cache musik: {e}"))?;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with("current_track.") && !name.ends_with(".part") {
            let meta = entry.metadata().map_err(|e| format!("Cache stat error: {e}"))?;
            if meta.len() < 4096 {
                return Err("File audio hasil unduhan terlalu kecil / rusak.".to_string());
            }
            return Ok(entry.path());
        }
    }
    Err("File audio hasil yt-dlp tidak ditemukan.".to_string())
}

async fn download_track_with_ytdlp(
    ytdlp_bin: &Path,
    cache_dir: &Path,
    track_id: &str,
) -> Result<PathBuf, String> {
    std::fs::create_dir_all(cache_dir)
        .map_err(|e| format!("Gagal membuat folder cache musik: {e}"))?;

    // YouTube PO-Token enforcement (2026): avoid forcing `android,web` (both often 403).
    // Try default first, then PO-token-free android_vr, tv_simply, and web_safari HLS MP4.
    let strategies: [(&str, Option<&str>, bool, &str); 4] = [
        (YTDLP_FMT_AUDIO, None, false, "default"),
        (
            YTDLP_FMT_AUDIO,
            Some("youtube:player_client=android_vr"),
            false,
            "android_vr",
        ),
        (
            YTDLP_FMT_AUDIO,
            Some("youtube:player_client=tv_simply,default"),
            false,
            "tv_simply",
        ),
        (
            YTDLP_FMT_HLS_MP4,
            Some("youtube:player_client=web_safari"),
            true,
            "web_safari-hls",
        ),
    ];

    let mut last_err = String::from("Gagal mengunduh audio.");
    for (idx, (fmt, ext_args, no_cache, label)) in strategies.iter().enumerate() {
        match run_ytdlp_attempt(ytdlp_bin, cache_dir, track_id, fmt, *ext_args, *no_cache).await {
            Ok(p) => {
                if idx > 0 {
                    tracing::info!("yt-dlp succeeded on fallback strategy '{label}' for {track_id}");
                }
                return Ok(p);
            }
            Err(e) => {
                tracing::warn!("yt-dlp attempt '{label}' failed for {track_id}: {e}");
                let stop = is_non_retryable_ytdlp_error(&e);
                last_err = e;
                if stop {
                    break;
                }
            }
        }
    }

    if last_err.contains("403") || last_err.to_ascii_lowercase().contains("forbidden") {
        Err(format!(
            "{last_err} — YouTube membatasi stream audio untuk video/IP ini. Coba klik \"Siapkan Audio\" untuk perbarui yt-dlp, pilih lagu/upload lain, atau gunakan \"Cadangan Web\" / sinkron Aeri asli."
        ))
    } else {
        Err(last_err)
    }
}

/// Panic-free direct `symphonia` decoder implementing `rodio::Source`.
/// Replaces `rodio 0.19.0`'s `Decoder::new` which calls `unreachable!()` on `Error::SeekError`
/// during initialization when probing YouTube DASH/fragmented `.m4a` files.
#[cfg(feature = "audio-capture")]
struct SymphoniaAudioSource {
    format: Box<dyn symphonia::core::formats::FormatReader>,
    decoder: Box<dyn symphonia::core::codecs::Decoder>,
    track_id: u32,
    sample_buf: Vec<f32>,
    sample_pos: usize,
    channels: u16,
    sample_rate: u32,
    total_duration: Option<Duration>,
    consecutive_errors: usize,
}

#[cfg(feature = "audio-capture")]
impl SymphoniaAudioSource {
    fn open(path: &Path) -> Result<Self, String> {
        use symphonia::core::codecs::DecoderOptions;
        use symphonia::core::formats::FormatOptions;
        use symphonia::core::io::MediaSourceStream;
        use symphonia::core::meta::MetadataOptions;
        use symphonia::core::probe::Hint;

        let file = std::fs::File::open(path)
            .map_err(|e| format!("Gagal membuka file audio: {e}"))?;
        let mss = MediaSourceStream::new(Box::new(file), Default::default());

        let mut hint = Hint::new();
        if let Some(ext) = path.extension().and_then(|s| s.to_str()) {
            hint.with_extension(ext);
        }

        let probed = symphonia::default::get_probe()
            .format(
                &hint,
                mss,
                &FormatOptions {
                    enable_gapless: false,
                    ..Default::default()
                },
                &MetadataOptions::default(),
            )
            .map_err(|e| format!("Format audio tidak dikenali: {e}"))?;

        let format = probed.format;
        let track = format
            .tracks()
            .iter()
            .find(|t| {
                t.codec_params.codec != symphonia::core::codecs::CODEC_TYPE_NULL
                    && t.codec_params.sample_rate.is_some()
                    && t.codec_params.channels.is_some()
            })
            .or_else(|| {
                format
                    .tracks()
                    .iter()
                    .find(|t| t.codec_params.codec != symphonia::core::codecs::CODEC_TYPE_NULL)
            })
            .ok_or_else(|| "File audio tidak memiliki stream suara.".to_string())?;

        let track_id = track.id;
        let channels = track
            .codec_params
            .channels
            .map(|c| c.count() as u16)
            .unwrap_or(2)
            .max(1);
        let sample_rate = track.codec_params.sample_rate.unwrap_or(44_100).max(8000);
        let total_duration = match (track.codec_params.n_frames, track.codec_params.time_base) {
            (Some(frames), Some(tb)) if frames > 0 => {
                let t = tb.calc_time(frames);
                Some(Duration::from_secs(t.seconds) + Duration::from_secs_f64(t.frac))
            }
            (Some(frames), None) if frames > 0 => {
                Some(Duration::from_secs_f64(frames as f64 / sample_rate as f64))
            }
            _ => None,
        };

        let decoder = symphonia::default::get_codecs()
            .make(&track.codec_params, &DecoderOptions::default())
            .map_err(|e| format!("Codec audio tidak didukung: {e}"))?;

        Ok(Self {
            format,
            decoder,
            track_id,
            sample_buf: Vec::new(),
            sample_pos: 0,
            channels,
            sample_rate,
            total_duration,
            consecutive_errors: 0,
        })
    }

    fn decode_next_packet(&mut self) -> bool {
        use symphonia::core::audio::SampleBuffer;
        use symphonia::core::errors::Error;

        loop {
            let packet = match self.format.next_packet() {
                Ok(p) => p,
                Err(Error::IoError(ref e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => {
                    return false;
                }
                Err(Error::ResetRequired) => {
                    self.decoder.reset();
                    continue;
                }
                Err(_) => return false,
            };

            if packet.track_id() != self.track_id {
                continue;
            }

            match self.decoder.decode(&packet) {
                Ok(decoded) => {
                    self.consecutive_errors = 0;
                    let spec = *decoded.spec();
                    let dur = decoded.capacity() as u64;
                    if dur == 0 {
                        continue;
                    }
                    self.channels = (spec.channels.count() as u16).max(1);
                    self.sample_rate = spec.rate.max(8000);
                    let mut buf = SampleBuffer::<f32>::new(dur, spec);
                    buf.copy_interleaved_ref(decoded);
                    self.sample_buf.clear();
                    self.sample_buf.extend_from_slice(buf.samples());
                    self.sample_pos = 0;
                    if !self.sample_buf.is_empty() {
                        return true;
                    }
                }
                Err(Error::IoError(_)) | Err(Error::DecodeError(_)) => {
                    self.consecutive_errors += 1;
                    if self.consecutive_errors > 12 {
                        return false;
                    }
                    continue;
                }
                Err(_) => return false,
            }
        }
    }
}

#[cfg(feature = "audio-capture")]
impl Iterator for SymphoniaAudioSource {
    type Item = f32;

    fn next(&mut self) -> Option<Self::Item> {
        while self.sample_pos >= self.sample_buf.len() {
            if !self.decode_next_packet() {
                return None;
            }
        }
        let s = self.sample_buf[self.sample_pos];
        self.sample_pos += 1;
        Some(s)
    }
}

#[cfg(feature = "audio-capture")]
impl rodio::Source for SymphoniaAudioSource {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> u16 {
        self.channels
    }

    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    fn total_duration(&self) -> Option<Duration> {
        self.total_duration
    }
}

#[cfg(feature = "audio-capture")]
fn open_output_stream(
    wanted_device: Option<&str>,
) -> Result<(rodio::OutputStream, rodio::OutputStreamHandle, Option<String>), String> {
    use cpal::traits::{DeviceTrait, HostTrait};

    let host = cpal::default_host();
    let chosen = if let Some(target) = wanted_device.map(str::trim).filter(|s| !s.is_empty()) {
        let t_low = target.to_ascii_lowercase();
        let exact = host
            .output_devices()
            .ok()
            .and_then(|mut ds| ds.find(|d| d.name().ok().as_deref() == Some(target)));
        exact
            .or_else(|| {
                host.output_devices().ok().and_then(|mut ds| {
                    ds.find(|d| {
                        d.name()
                            .ok()
                            .is_some_and(|n| n.to_ascii_lowercase().contains(&t_low))
                    })
                })
            })
            .or_else(|| {
                tracing::warn!(
                    "Requested music output device '{target}' not found; falling back to default output"
                );
                host.default_output_device()
            })
    } else {
        host.default_output_device()
    };

    let Some(device) = chosen else {
        return Err("Tidak ada driver output audio (speaker/headphone) yang terdeteksi.".to_string());
    };
    let used_name = device.name().ok();
    let (stream, handle) = rodio::OutputStream::try_from_device(&device).map_err(|e| {
        format!(
            "Gagal membuka output musik '{}': {e}",
            used_name.as_deref().unwrap_or("default")
        )
    })?;
    Ok((stream, handle, used_name))
}

#[cfg(feature = "audio-capture")]
fn spawn_audio_thread(status: Arc<Mutex<BuiltinPlayerSnapshot>>) -> std::sync::mpsc::Sender<PlayerCmd> {
    let (tx, rx) = std::sync::mpsc::channel::<PlayerCmd>();

    std::thread::Builder::new()
        .name("forminge-music-player".to_string())
        .spawn(move || {
            use rodio::{OutputStream, Sink, Source};

            let mut _stream: Option<OutputStream> = None;
            let mut stream_handle: Option<rodio::OutputStreamHandle> = None;
            let mut sink: Option<Sink> = None;
            let mut current_id: Option<String> = None;
            let mut current_path: Option<PathBuf> = None;
            let mut current_dur: u64 = 0;
            let mut active_device_key: Option<String> = None;
            let mut is_paused = false;
            #[allow(unused_assignments)]
            let mut volume: f32 = 0.8;

            loop {
                // Sleep completely (0% CPU) when nothing is playing; poll every 250ms when active.
                let cmd_opt = if sink.as_ref().is_some_and(|s| !s.empty() && !is_paused) {
                    match rx.recv_timeout(Duration::from_millis(250)) {
                        Ok(c) => Some(c),
                        Err(std::sync::mpsc::RecvTimeoutError::Timeout) => None,
                        Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return,
                    }
                } else {
                    match rx.recv() {
                        Ok(c) => Some(c),
                        Err(_) => return,
                    }
                };

                if let Some(cmd) = cmd_opt {
                    match cmd {
                        PlayerCmd::LoadAndPlay {
                            track_id,
                            path,
                            volume: vol,
                            known_duration,
                            output_device,
                        } => {
                            volume = vol.clamp(0.0, 1.0);
                            if stream_handle.is_none() || active_device_key != output_device {
                                if let Some(old) = sink.take() {
                                    old.stop();
                                }
                                stream_handle = None;
                                _stream = None;
                                match open_output_stream(output_device.as_deref()) {
                                    Ok((st, h, used)) => {
                                        tracing::info!("Music player output opened: {:?}", used);
                                        _stream = Some(st);
                                        stream_handle = Some(h);
                                        active_device_key = output_device;
                                    }
                                    Err(e) => {
                                        if let Ok(mut g) = status.lock() {
                                            g.loading = false;
                                            g.playing = false;
                                            g.error = Some(e);
                                        }
                                        continue;
                                    }
                                }
                            }
                            if let Some(old) = sink.take() {
                                old.stop();
                            }
                            let open_res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                                SymphoniaAudioSource::open(&path)
                            }));
                            let source = match open_res {
                                Ok(Ok(d)) => d,
                                Ok(Err(e)) => {
                                    if let Ok(mut g) = status.lock() {
                                        g.loading = false;
                                        g.playing = false;
                                        g.error = Some(e);
                                    }
                                    continue;
                                }
                                Err(_) => {
                                    if let Ok(mut g) = status.lock() {
                                        g.loading = false;
                                        g.playing = false;
                                        g.error = Some("Decoder audio mengalami error internal (ditangkap aman tanpa crash).".to_string());
                                    }
                                    continue;
                                }
                            };
                            let dur = source
                                .total_duration()
                                .map(|d| d.as_secs())
                                .unwrap_or(known_duration);
                            if let Some(ref h) = stream_handle {
                                match Sink::try_new(h) {
                                    Ok(new_sink) => {
                                        new_sink.set_volume(volume);
                                        new_sink.append(source);
                                        new_sink.play();
                                        is_paused = false;
                                        current_id = Some(track_id.clone());
                                        current_path = Some(path);
                                        current_dur = dur;
                                        sink = Some(new_sink);
                                        if let Ok(mut g) = status.lock() {
                                            g.track_id = Some(track_id);
                                            g.loading = false;
                                            g.playing = true;
                                            g.position_secs = 0;
                                            g.duration_secs = dur;
                                            g.ended_track_id = None;
                                            g.error = None;
                                        }
                                    }
                                    Err(e) => {
                                        if let Ok(mut g) = status.lock() {
                                            g.loading = false;
                                            g.playing = false;
                                            g.error = Some(format!("Sink audio error: {e}"));
                                        }
                                    }
                                }
                            }
                        }
                        PlayerCmd::SetOutputDevice(next_dev) => {
                            if active_device_key == next_dev {
                                continue;
                            }
                            let resume_pos = sink.as_ref().map(|s| s.get_pos().as_secs()).unwrap_or(0);
                            let was_active = current_id.is_some()
                                && current_path.as_ref().is_some_and(|p| p.is_file());
                            let was_paused = is_paused;

                            if let Some(old) = sink.take() {
                                old.stop();
                            }
                            stream_handle = None;
                            _stream = None;

                            match open_output_stream(next_dev.as_deref()) {
                                Ok((st, h, used)) => {
                                    tracing::info!("Music player output switched to: {:?}", used);
                                    _stream = Some(st);
                                    active_device_key = next_dev;
                                    if was_active {
                                        if let Some(ref path) = current_path {
                                            let open_res = std::panic::catch_unwind(
                                                std::panic::AssertUnwindSafe(|| {
                                                    SymphoniaAudioSource::open(path)
                                                }),
                                            );
                                            if let Ok(Ok(source)) = open_res {
                                                if let Ok(new_sink) = Sink::try_new(&h) {
                                                    new_sink.set_volume(volume);
                                                    new_sink.append(source);
                                                    if resume_pos > 0 {
                                                        let _ = new_sink.try_seek(Duration::from_secs(resume_pos));
                                                    }
                                                    if was_paused {
                                                        new_sink.pause();
                                                    } else {
                                                        new_sink.play();
                                                    }
                                                    sink = Some(new_sink);
                                                    if let Ok(mut g) = status.lock() {
                                                        g.playing = !was_paused;
                                                        g.position_secs = resume_pos;
                                                        g.duration_secs = current_dur;
                                                        g.error = None;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    stream_handle = Some(h);
                                }
                                Err(e) => {
                                    if let Ok(mut g) = status.lock() {
                                        g.playing = false;
                                        g.error = Some(e);
                                    }
                                }
                            }
                        }
                        PlayerCmd::Pause => {
                            is_paused = true;
                            if let Some(ref s) = sink {
                                s.pause();
                            }
                            if let Ok(mut g) = status.lock() {
                                g.playing = false;
                            }
                        }
                        PlayerCmd::Resume => {
                            is_paused = false;
                            if let Some(ref s) = sink {
                                s.play();
                                if let Ok(mut g) = status.lock() {
                                    g.playing = !s.empty();
                                }
                            }
                        }
                        PlayerCmd::Stop => {
                            is_paused = false;
                            current_id = None;
                            current_path = None;
                            if let Some(old) = sink.take() {
                                old.stop();
                            }
                            if let Ok(mut g) = status.lock() {
                                g.playing = false;
                                g.loading = false;
                                g.position_secs = 0;
                            }
                        }
                        PlayerCmd::SetVolume(v) => {
                            volume = v.clamp(0.0, 1.0);
                            if let Some(ref s) = sink {
                                s.set_volume(volume);
                            }
                        }
                        PlayerCmd::Seek(secs) => {
                            if let Some(ref s) = sink {
                                let _ = s.try_seek(Duration::from_secs(secs));
                            }
                            if let Ok(mut g) = status.lock() {
                                g.position_secs = secs;
                            }
                        }
                    }
                }

                // Update live position & detect track completion
                if let Some(ref s) = sink {
                    if s.empty() {
                        let finished_id = current_id.take();
                        current_path = None;
                        sink = None;
                        is_paused = false;
                        if let Ok(mut g) = status.lock() {
                            g.playing = false;
                            if finished_id.is_some() {
                                g.ended_track_id = finished_id;
                            }
                        }
                    } else if !is_paused {
                        let pos = s.get_pos().as_secs();
                        if let Ok(mut g) = status.lock() {
                            g.position_secs = pos;
                            g.playing = true;
                        }
                    }
                }
            }
        })
        .ok();

    tx
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg(feature = "audio-capture")]
    fn symphonia_source_handles_corrupt_or_empty_file_without_panic() {
        let dir = tempfile::tempdir().unwrap();
        let bad = dir.path().join("current_track.m4a");
        std::fs::write(&bad, b"not a valid mp4 file").unwrap();
        let res = SymphoniaAudioSource::open(&bad);
        assert!(res.is_err());

        let empty = dir.path().join("current_track.mp3");
        std::fs::write(&empty, b"").unwrap();
        let res2 = SymphoniaAudioSource::open(&empty);
        assert!(res2.is_err());
    }

    #[test]
    fn parses_ytdlp_sha256_sums_strictly() {
        let sample = "\
aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa  yt-dlp.exe.zip
bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb *yt-dlp.exe
CCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCC  yt-dlp_linux
short  yt-dlp_macos
";
        assert_eq!(
            parse_sha256_sum_for_asset(sample, "yt-dlp.exe").as_deref(),
            Some("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb")
        );
        assert_eq!(
            parse_sha256_sum_for_asset(sample, "yt-dlp_linux").as_deref(),
            Some("cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc")
        );
        assert_eq!(parse_sha256_sum_for_asset(sample, "yt-dlp_macos"), None);
        assert_eq!(parse_sha256_sum_for_asset(sample, "yt-dlp"), None);
    }

    #[test]
    fn verifies_ytdlp_sha256_digest() {
        // SHA-256("abc")
        let expected = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        assert!(verify_sha256_digest(b"abc", expected));
        assert!(verify_sha256_digest(b"abc", &expected.to_uppercase()));
        assert!(!verify_sha256_digest(b"abd", expected));
        assert!(!verify_sha256_digest(b"abc", "not-a-hash"));
    }

    #[test]
    fn ytdlp_staleness_check_works_for_fresh_file() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("yt-dlp");
        std::fs::write(&file, b"binary").unwrap();
        assert!(!ytdlp_is_stale(&file, YTDLP_REFRESH_MAX_AGE));
        assert!(ytdlp_is_stale(&file, Duration::ZERO));
        assert!(!ytdlp_is_stale(&dir.path().join("missing"), Duration::ZERO));
    }
}
