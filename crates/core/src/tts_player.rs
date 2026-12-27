use crate::tts::{normalize_lang, sanitize_tts_text, synthesize_tts_mp3};
use serde::Serialize;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const MAX_TTS_QUEUE: usize = 12;

#[derive(Debug, Clone)]
pub struct TtsSpeakJob {
    pub text: String,
    pub lang: String,
    pub volume: f32,
    pub rate: f32,
    pub output_device: Option<String>,
    pub bypass_pause: bool,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct TtsPlayerStatus {
    pub playing: bool,
    pub paused: bool,
    pub queued: usize,
    pub active_device: Option<String>,
    pub last_spoken: Option<String>,
    pub last_error: Option<String>,
    pub backend: String,
}

#[derive(Clone)]
pub struct TtsPlayerHandle {
    queue: Arc<Mutex<VecDeque<TtsSpeakJob>>>,
    notify: Arc<tokio::sync::Notify>,
    paused: Arc<AtomicBool>,
    generation: Arc<AtomicU64>,
    last_enqueued_ms: Arc<AtomicU64>,
    start_instant: Instant,
    status: Arc<Mutex<TtsPlayerStatus>>,
    http_client: reqwest::Client,
}

impl TtsPlayerHandle {
    pub fn new(http_client: reqwest::Client) -> Self {
        let handle = Self {
            queue: Arc::new(Mutex::new(VecDeque::new())),
            notify: Arc::new(tokio::sync::Notify::new()),
            paused: Arc::new(AtomicBool::new(false)),
            generation: Arc::new(AtomicU64::new(0)),
            last_enqueued_ms: Arc::new(AtomicU64::new(0)),
            start_instant: Instant::now(),
            status: Arc::new(Mutex::new(TtsPlayerStatus {
                backend: if cfg!(feature = "audio-capture") {
                    "rust-rodio".to_string()
                } else {
                    "disabled".to_string()
                },
                ..Default::default()
            })),
            http_client,
        };
        handle
    }

    pub fn spawn_worker(&self) {
        let this = self.clone();
        tokio::spawn(async move {
            this.run_loop().await;
        });
    }

    pub fn enqueue(&self, mut job: TtsSpeakJob, cooldown_ms: u64) -> Result<(), String> {
        let clean = sanitize_tts_text(&job.text);
        if clean.is_empty() {
            return Err("TTS text is empty".to_string());
        }
        job.text = clean;
        job.lang = normalize_lang(&job.lang).to_string();
        job.volume = job.volume.clamp(0.0, 1.0);
        job.rate = job.rate.clamp(0.6, 1.6);
        job.output_device = job
            .output_device
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());

        let now_ms = self.start_instant.elapsed().as_millis() as u64;
        if cooldown_ms > 0 {
            let prev = self.last_enqueued_ms.load(Ordering::Relaxed);
            if prev > 0 && now_ms.saturating_sub(prev) < cooldown_ms {
                let q_len = self.queue.lock().map(|q| q.len()).unwrap_or(0);
                if q_len >= 2 {
                    tracing::debug!("Skipping comment TTS due to cooldown ({cooldown_ms}ms)");
                    return Ok(());
                }
            }
        }
        self.last_enqueued_ms.store(now_ms, Ordering::Relaxed);

        {
            let mut q = self
                .queue
                .lock()
                .map_err(|_| "TTS queue lock poisoned".to_string())?;
            if q.len() >= MAX_TTS_QUEUE {
                q.pop_front();
            }
            q.push_back(job);
            if let Ok(mut st) = self.status.lock() {
                st.queued = q.len();
            }
        }
        self.notify.notify_one();
        Ok(())
    }

    pub fn set_paused(&self, paused: bool) {
        self.paused.store(paused, Ordering::SeqCst);
        if let Ok(mut st) = self.status.lock() {
            st.paused = paused;
        }
        if !paused {
            self.notify.notify_one();
        }
    }

    pub fn clear(&self) {
        self.generation.fetch_add(1, Ordering::SeqCst);
        if let Ok(mut q) = self.queue.lock() {
            q.clear();
        }
        if let Ok(mut st) = self.status.lock() {
            st.queued = 0;
            st.playing = false;
        }
    }

    pub fn status(&self) -> TtsPlayerStatus {
        self.status.lock().map(|s| s.clone()).unwrap_or_default()
    }

    fn set_error(&self, msg: impl Into<String>) {
        let m = msg.into();
        tracing::warn!("Private TTS player error: {m}");
        if let Ok(mut st) = self.status.lock() {
            st.last_error = Some(m);
            st.playing = false;
        }
    }

    async fn run_loop(self) {
        loop {
            let (job, locked) = {
                match self.queue.lock() {
                    Ok(mut q) => {
                        let next = if self.paused.load(Ordering::SeqCst) {
                            // Allow explicit test buttons (bypass_pause) even while paused
                            q.iter()
                                .position(|j| j.bypass_pause)
                                .and_then(|pos| q.remove(pos))
                        } else {
                            q.pop_front()
                        };
                        if let Ok(mut st) = self.status.lock() {
                            st.queued = q.len();
                        }
                        (next, true)
                    }
                    Err(_) => (None, false),
                }
            };

            if !locked {
                tokio::time::sleep(Duration::from_millis(200)).await;
                continue;
            }

            let Some(job) = job else {
                self.notify.notified().await;
                continue;
            };

            let gen = self.generation.load(Ordering::SeqCst);
            tracing::info!(
                "Private TTS speaking ({}, vol={:.2}, rate={:.2}, out={:?}): {}",
                job.lang,
                job.volume,
                job.rate,
                job.output_device,
                job.text
            );

            let mp3_bytes = match synthesize_tts_mp3(&self.http_client, &job.text, &job.lang).await {
                Ok(b) => b,
                Err(e) => {
                    self.set_error(format!("Gagal ambil suara AI: {e}"));
                    continue;
                }
            };

            if self.generation.load(Ordering::SeqCst) != gen {
                continue;
            }

            if let Ok(mut st) = self.status.lock() {
                st.playing = true;
                st.last_spoken = Some(job.text.clone());
                st.last_error = None;
            }

            let paused_ref = self.paused.clone();
            let gen_ref = self.generation.clone();
            let device_wanted = job.output_device.clone();
            let volume = job.volume;
            let rate = job.rate;
            let bypass_pause = job.bypass_pause;

            let play_res = tokio::task::spawn_blocking(move || {
                play_mp3_blocking(
                    mp3_bytes,
                    device_wanted,
                    volume,
                    rate,
                    bypass_pause,
                    gen,
                    gen_ref,
                    paused_ref,
                )
            })
            .await;

            match play_res {
                Ok(Ok(used_device)) => {
                    if let Ok(mut st) = self.status.lock() {
                        st.playing = false;
                        st.active_device = used_device;
                        st.last_error = None;
                    }
                }
                Ok(Err(e)) => {
                    self.set_error(e);
                }
                Err(e) => {
                    self.set_error(format!("TTS playback thread failed: {e}"));
                }
            }
        }
    }
}

#[cfg(feature = "audio-capture")]
#[allow(clippy::too_many_arguments)]
fn play_mp3_blocking(
    mp3_bytes: Vec<u8>,
    wanted_device: Option<String>,
    volume: f32,
    rate: f32,
    bypass_pause: bool,
    gen: u64,
    gen_ref: Arc<AtomicU64>,
    paused_ref: Arc<AtomicBool>,
) -> Result<Option<String>, String> {
    use cpal::traits::{DeviceTrait, HostTrait};
    use std::io::Cursor;

    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let host = cpal::default_host();
        let chosen = if let Some(ref target) = wanted_device {
            let t_low = target.to_ascii_lowercase();
            let exact = host
                .output_devices()
                .ok()
                .and_then(|mut ds| ds.find(|d| d.name().ok().as_deref() == Some(target.as_str())));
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
                    tracing::warn!("Requested TTS output device '{target}' not found; falling back to default output");
                    host.default_output_device()
                })
        } else {
            host.default_output_device()
        };

        let Some(device) = chosen else {
            return Err("Tidak ada driver output audio (speaker/headphone) yang terdeteksi.".to_string());
        };
        let used_name = device.name().ok();

        let (_stream, stream_handle) = rodio::OutputStream::try_from_device(&device)
            .map_err(|e| {
                format!(
                    "Gagal membuka output audio '{}': {e}",
                    used_name.as_deref().unwrap_or("default")
                )
            })?;
        let sink = rodio::Sink::try_new(&stream_handle)
            .map_err(|e| format!("Gagal membuat audio sink: {e}"))?;

        let source = rodio::Decoder::new_mp3(Cursor::new(mp3_bytes))
            .map_err(|e| format!("Gagal decode MP3 TTS: {e}"))?;

        sink.set_volume(volume);
        sink.set_speed(rate);
        sink.append(source);
        sink.play();

        let start = Instant::now();
        while !sink.empty() {
            if gen_ref.load(Ordering::SeqCst) != gen {
                sink.stop();
                break;
            }
            if !bypass_pause {
                if paused_ref.load(Ordering::SeqCst) {
                    sink.pause();
                } else {
                    sink.play();
                }
            }
            // Safety ceiling (30s) so a broken audio driver never hangs the queue forever.
            if start.elapsed() > Duration::from_secs(30) {
                sink.stop();
                break;
            }
            std::thread::sleep(Duration::from_millis(40));
        }
        Ok(used_name)
    }));

    match res {
        Ok(inner) => inner,
        Err(_) => Err("Audio output panic caught safely".to_string()),
    }
}

#[cfg(not(feature = "audio-capture"))]
#[allow(clippy::too_many_arguments)]
fn play_mp3_blocking(
    _mp3_bytes: Vec<u8>,
    _wanted_device: Option<String>,
    _volume: f32,
    _rate: f32,
    _bypass_pause: bool,
    _gen: u64,
    _gen_ref: Arc<AtomicU64>,
    _paused_ref: Arc<AtomicBool>,
) -> Result<Option<String>, String> {
    Err("Audio playback feature disabled in this build".to_string())
}

#[cfg(test)]
mod tests {
    #[cfg(feature = "audio-capture")]
    #[test]
    fn decodes_minimal_or_silence_mp3_error_cleanly() {
        use std::io::Cursor;
        // Invalid bytes should return Err cleanly, not panic
        assert!(rodio::Decoder::new_mp3(Cursor::new(b"not-an-mp3".to_vec())).is_err());
    }
}
