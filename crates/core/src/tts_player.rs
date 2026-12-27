use crate::tts::{normalize_lang, normalize_voice, sanitize_tts_text, synthesize_tts_mp3_with_voice, voice_profile};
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
    pub voice: String,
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
        Self {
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
        }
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
        job.voice = normalize_voice(&job.voice).to_string();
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
                "Private TTS speaking (lang={}, voice={}, vol={:.2}, rate={:.2}, out={:?}): {}",
                job.lang,
                job.voice,
                job.volume,
                job.rate,
                job.output_device,
                job.text
            );

            let mp3_bytes = match synthesize_tts_mp3_with_voice(
                &self.http_client,
                &job.text,
                &job.lang,
                &job.voice,
            )
            .await
            {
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
            let voice = job.voice.clone();
            let bypass_pause = job.bypass_pause;

            let play_res = tokio::task::spawn_blocking(move || {
                play_mp3_blocking(
                    mp3_bytes,
                    device_wanted,
                    volume,
                    rate,
                    &voice,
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

/// Pure-Rust time-preserving pitch shifter using a dual-tap Hann-windowed delay line.
/// Shifts voice pitch by `semitones` without changing overall speech duration.
pub fn pitch_shift_pcm(samples: &[f32], channels: usize, sample_rate: u32, semitones: f32) -> Vec<f32> {
    if channels == 0 || samples.is_empty() || semitones.abs() < 0.05 {
        return samples.to_vec();
    }
    let ratio = 2.0f32.powf(semitones / 12.0);
    let frames = samples.len() / channels;
    let window_frames = ((sample_rate as f32 * 0.045) as usize).max(256); // ~45ms grain
    let win_f = window_frames as f32;

    let mut out = vec![0.0f32; frames * channels];
    let mut phase = 0.0f32;
    let step = (1.0 - ratio) / win_f;

    let sample_at = |pos_f: f32, ch: usize| -> f32 {
        if pos_f < 0.0 || pos_f >= (frames.saturating_sub(1)) as f32 {
            return 0.0;
        }
        let i0 = pos_f.floor() as usize;
        let frac = pos_f - i0 as f32;
        let a = samples[i0 * channels + ch];
        let b = samples[(i0 + 1) * channels + ch];
        a + (b - a) * frac
    };

    for i in 0..frames {
        phase = (phase + step).rem_euclid(1.0);
        let p0 = phase;
        let p1 = (phase + 0.5).rem_euclid(1.0);

        // Hann-like triangular/cosine window for click-free crossfade (w0 + w1 = 1.0)
        let w0 = 0.5 - 0.5 * (std::f32::consts::TAU * p0).cos();
        let w1 = 0.5 - 0.5 * (std::f32::consts::TAU * p1).cos();

        let d0 = p0 * win_f;
        let d1 = p1 * win_f;
        let pos0 = i as f32 - d0;
        let pos1 = i as f32 - d1;

        for ch in 0..channels {
            let v = sample_at(pos0, ch) * w0 + sample_at(pos1, ch) * w1;
            out[i * channels + ch] = v.clamp(-1.0, 1.0);
        }
    }
    out
}

/// Optional sinusoidal ring-modulation for mecha/robot AI voice effect.
pub fn apply_robot_ring_mod(samples: &mut [f32], channels: usize, sample_rate: u32, hz: f32) {
    if hz <= 0.0 || channels == 0 || sample_rate == 0 {
        return;
    }
    let frames = samples.len() / channels;
    let sr = sample_rate as f32;
    for i in 0..frames {
        let mod_val = 0.55 + 0.45 * (std::f32::consts::TAU * hz * (i as f32 / sr)).sin();
        for ch in 0..channels {
            let idx = i * channels + ch;
            samples[idx] = (samples[idx] * mod_val).clamp(-1.0, 1.0);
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
    voice: &str,
    bypass_pause: bool,
    gen: u64,
    gen_ref: Arc<AtomicU64>,
    paused_ref: Arc<AtomicBool>,
) -> Result<Option<String>, String> {
    use cpal::traits::{DeviceTrait, HostTrait};
    use rodio::Source;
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

        let (_stream, stream_handle) = rodio::OutputStream::try_from_device(&device).map_err(|e| {
            format!(
                "Gagal membuka output audio '{}': {e}",
                used_name.as_deref().unwrap_or("default")
            )
        })?;
        let sink = rodio::Sink::try_new(&stream_handle)
            .map_err(|e| format!("Gagal membuat audio sink: {e}"))?;

        let decoder = rodio::Decoder::new_mp3(Cursor::new(mp3_bytes))
            .map_err(|e| format!("Gagal decode MP3 TTS: {e}"))?;

        let profile = voice_profile(voice);
        let final_speed = (rate * profile.speed_mul).clamp(0.55, 1.8);

        if profile.pitch_semitones.abs() >= 0.05 || profile.robot_ring_hz > 0.0 {
            let channels = decoder.channels().max(1) as usize;
            let sample_rate = decoder.sample_rate().max(8000);
            let raw: Vec<f32> = decoder.convert_samples::<f32>().collect();
            let mut processed = if profile.pitch_semitones.abs() >= 0.05 {
                pitch_shift_pcm(&raw, channels, sample_rate, profile.pitch_semitones)
            } else {
                raw
            };
            if profile.robot_ring_hz > 0.0 {
                apply_robot_ring_mod(&mut processed, channels, sample_rate, profile.robot_ring_hz);
            }
            let buf = rodio::buffer::SamplesBuffer::new(channels as u16, sample_rate, processed);
            sink.set_volume(volume);
            sink.set_speed(final_speed);
            sink.append(buf);
        } else {
            sink.set_volume(volume);
            sink.set_speed(final_speed);
            sink.append(decoder);
        }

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
    _voice: &str,
    _bypass_pause: bool,
    _gen: u64,
    _gen_ref: Arc<AtomicU64>,
    _paused_ref: Arc<AtomicBool>,
) -> Result<Option<String>, String> {
    Err("Audio playback feature disabled in this build".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(feature = "audio-capture")]
    #[test]
    fn decodes_minimal_or_silence_mp3_error_cleanly() {
        use std::io::Cursor;
        assert!(rodio::Decoder::new_mp3(Cursor::new(b"not-an-mp3".to_vec())).is_err());
    }

    #[test]
    fn pitch_shift_preserves_length_and_bounds() {
        let sr = 24000u32;
        let samples: Vec<f32> = (0..4800)
            .map(|i| (std::f32::consts::TAU * 440.0 * (i as f32 / sr as f32)).sin() * 0.5)
            .collect();
        let shifted = pitch_shift_pcm(&samples, 1, sr, 5.5);
        assert_eq!(shifted.len(), samples.len());
        assert!(shifted.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
        let mut robo = shifted.clone();
        apply_robot_ring_mod(&mut robo, 1, sr, 42.0);
        assert_eq!(robo.len(), shifted.len());
    }
}
