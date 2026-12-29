use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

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
    },
    Pause,
    Resume,
    Stop,
    SetVolume(f32),
    Seek(u64),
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

    pub fn seek(&self, secs: u64) {
        #[cfg(feature = "audio-capture")]
        let _ = self.cmd_tx.send(PlayerCmd::Seek(secs));
        if let Ok(mut g) = self.status.lock() {
            g.position_secs = secs;
        }
    }

    /// Downloads the active YouTube track into a single rotating cache file via `yt-dlp`
    /// and starts native `rodio` playback. Returns `Ok(true)` if native playback started,
    /// or `Ok(false)` when `yt-dlp` is missing (caller falls back to `/player` web embed).
    pub async fn load_and_play_youtube(
        &self,
        track_id: String,
        known_duration: u64,
        volume: f32,
    ) -> Result<bool, String> {
        let Some(ytdlp_bin) = detect_ytdlp(&self.data_dir) else {
            self.set_ytdlp_status(false, "missing", None);
            return Ok(false);
        };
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
            g.ytdlp_available = true;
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
            let _ = self.cmd_tx.send(PlayerCmd::LoadAndPlay {
                track_id,
                path: audio_path,
                volume: volume.clamp(0.0, 1.0),
                known_duration,
            });
            Ok(true)
        }
        #[cfg(not(feature = "audio-capture"))]
        {
            let _ = (audio_path, volume);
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
    let local = ytdlp_local_path(data_dir);
    if local.is_file() {
        return Some(local);
    }
    let fname = if cfg!(windows) { "yt-dlp.exe" } else { "yt-dlp" };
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

pub async fn download_ytdlp(client: &reqwest::Client, data_dir: &Path) -> Result<PathBuf, String> {
    let url = if cfg!(windows) {
        "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp.exe"
    } else if cfg!(target_os = "macos") {
        "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp_macos"
    } else {
        "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp_linux"
    };

    let resp = client
        .get(url)
        .timeout(Duration::from_secs(90))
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
    std::fs::rename(&tmp, &target).map_err(|e| format!("Gagal memindahkan yt-dlp: {e}"))?;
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

async fn download_track_with_ytdlp(
    ytdlp_bin: &Path,
    cache_dir: &Path,
    track_id: &str,
) -> Result<PathBuf, String> {
    std::fs::create_dir_all(cache_dir)
        .map_err(|e| format!("Gagal membuat folder cache musik: {e}"))?;
    cleanup_old_cache_files(cache_dir);

    let out_tpl = cache_dir.join("current_track.%(ext)s");
    let url = format!("https://www.youtube.com/watch?v={track_id}");

    let mut cmd = tokio::process::Command::new(ytdlp_bin);
    cmd.args([
        "-f",
        "bestaudio[ext=m4a]/bestaudio[ext=mp3]/bestaudio",
        "--no-playlist",
        "--no-warnings",
        "--quiet",
        "--force-overwrites",
        "-o",
        &out_tpl.to_string_lossy(),
        &url,
    ]);
    #[cfg(windows)]
    {
        // CREATE_NO_WINDOW prevents flashing console popup on Windows.
        cmd.creation_flags(0x08000000);
    }

    let output = tokio::time::timeout(Duration::from_secs(45), cmd.output())
        .await
        .map_err(|_| "Timeout mengunduh audio via yt-dlp.".to_string())?
        .map_err(|e| format!("Gagal menjalankan yt-dlp: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let snippet = stderr.lines().last().unwrap_or("gagal ekstraksi audio");
        return Err(format!("yt-dlp error: {snippet}"));
    }

    let entries = std::fs::read_dir(cache_dir)
        .map_err(|e| format!("Gagal membaca cache musik: {e}"))?;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with("current_track.") && !name.ends_with(".part") {
            return Ok(entry.path());
        }
    }
    Err("File audio hasil yt-dlp tidak ditemukan.".to_string())
}

#[cfg(feature = "audio-capture")]
fn spawn_audio_thread(status: Arc<Mutex<BuiltinPlayerSnapshot>>) -> std::sync::mpsc::Sender<PlayerCmd> {
    let (tx, rx) = std::sync::mpsc::channel::<PlayerCmd>();

    std::thread::Builder::new()
        .name("forminge-music-player".to_string())
        .spawn(move || {
            use rodio::{Decoder, OutputStream, Sink, Source};
            use std::fs::File;
            use std::io::BufReader;

            let mut _stream: Option<OutputStream> = None;
            let mut stream_handle: Option<rodio::OutputStreamHandle> = None;
            let mut sink: Option<Sink> = None;
            let mut current_id: Option<String> = None;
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
                        } => {
                            volume = vol.clamp(0.0, 1.0);
                            if stream_handle.is_none() {
                                match OutputStream::try_default() {
                                    Ok((st, h)) => {
                                        _stream = Some(st);
                                        stream_handle = Some(h);
                                    }
                                    Err(e) => {
                                        if let Ok(mut g) = status.lock() {
                                            g.loading = false;
                                            g.playing = false;
                                            g.error = Some(format!("Audio output error: {e}"));
                                        }
                                        continue;
                                    }
                                }
                            }
                            if let Some(old) = sink.take() {
                                old.stop();
                            }
                            let file = match File::open(&path) {
                                Ok(f) => f,
                                Err(e) => {
                                    if let Ok(mut g) = status.lock() {
                                        g.loading = false;
                                        g.playing = false;
                                        g.error = Some(format!("Gagal membuka file audio: {e}"));
                                    }
                                    continue;
                                }
                            };
                            let source = match Decoder::new(BufReader::new(file)) {
                                Ok(d) => d,
                                Err(e) => {
                                    if let Ok(mut g) = status.lock() {
                                        g.loading = false;
                                        g.playing = false;
                                        g.error = Some(format!("Format audio tidak didukung: {e}"));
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
