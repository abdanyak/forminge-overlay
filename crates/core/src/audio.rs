use crate::state::{AppContext, WsMessage};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::watch;

static TEST_TALK_ACTIVE: AtomicBool = AtomicBool::new(false);

pub async fn trigger_test_talk(ctx: AppContext, duration_ms: u64) {
    TEST_TALK_ACTIVE.store(true, Ordering::SeqCst);
    {
        let mut s = ctx.state.write().await;
        s.audio.test_talking = true;
        s.audio.speaking = true;
        s.audio.level = 0.72;
    }
    ctx.broadcast(WsMessage::Avatar {
        level: 0.72,
        speaking: true,
    });

    tokio::spawn(async move {
        let dur = Duration::from_millis(duration_ms.clamp(300, 10_000));
        let start = Instant::now();
        while start.elapsed() < dur {
            let phase = start.elapsed().as_secs_f32() * 11.0;
            let level = (0.45 + 0.35 * phase.sin().abs()).clamp(0.0, 1.0);
            ctx.broadcast(WsMessage::Avatar {
                level,
                speaking: true,
            });
            tokio::time::sleep(Duration::from_millis(55)).await;
        }
        TEST_TALK_ACTIVE.store(false, Ordering::SeqCst);
        {
            let mut s = ctx.state.write().await;
            s.audio.test_talking = false;
            s.audio.speaking = false;
            s.audio.level = 0.0;
        }
        ctx.broadcast(WsMessage::Avatar {
            level: 0.0,
            speaking: false,
        });
    });
}

#[cfg(feature = "audio-capture")]
pub fn list_input_devices() -> Vec<String> {
    use cpal::traits::{DeviceTrait, HostTrait};
    let host = cpal::default_host();
    let Ok(devices) = host.input_devices() else {
        return Vec::new();
    };
    devices.filter_map(|d| d.name().ok()).collect()
}

#[cfg(not(feature = "audio-capture"))]
pub fn list_input_devices() -> Vec<String> {
    Vec::new()
}

#[cfg(feature = "audio-capture")]
pub fn list_output_devices() -> (Vec<String>, Option<String>) {
    use cpal::traits::{DeviceTrait, HostTrait};
    let host = cpal::default_host();
    let default_name = host.default_output_device().and_then(|d| d.name().ok());
    let mut devices: Vec<String> = host
        .output_devices()
        .ok()
        .map(|ds| ds.filter_map(|d| d.name().ok()).collect())
        .unwrap_or_default();
    if let Some(ref def) = default_name {
        if !devices.iter().any(|n| n == def) {
            devices.insert(0, def.clone());
        }
    }
    // Deduplicate while preserving order
    let mut seen = std::collections::HashSet::new();
    devices.retain(|n| seen.insert(n.clone()));
    (devices, default_name)
}

#[cfg(not(feature = "audio-capture"))]
pub fn list_output_devices() -> (Vec<String>, Option<String>) {
    (Vec::new(), None)
}

#[cfg(feature = "audio-capture")]
fn spawn_capture_thread(
    selected_name: Option<String>,
    latest_rms: Arc<std::sync::Mutex<f32>>,
    stop_flag: Arc<AtomicBool>,
) -> (bool, Option<String>, Option<String>) {
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    let (ready_tx, ready_rx) = std::sync::mpsc::channel::<(bool, Option<String>, Option<String>)>();
    let ready_tx_panic = ready_tx.clone();

    std::thread::Builder::new()
        .name("forminge-mic-capture".to_string())
        .spawn(move || {
            let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let host = cpal::default_host();
                let chosen_device = if let Some(ref wanted) = selected_name {
                    host.input_devices().ok().and_then(|mut ds| {
                        ds.find(|d| d.name().ok().as_deref() == Some(wanted.as_str()))
                    })
                } else {
                    host.default_input_device()
                };

                let Some(device) = chosen_device else {
                    let _ = ready_tx.send((false, None, Some("No microphone input device detected".to_string())));
                    return;
                };

                let active_name = device.name().ok();
                let supported_cfg = match device.default_input_config() {
                    Ok(c) => c,
                    Err(e) => {
                        let _ = ready_tx.send((false, active_name, Some(format!("No default input config: {e}"))));
                        return;
                    }
                };

                let channels = supported_cfg.channels() as usize;
                let sample_fmt = supported_cfg.sample_format();
                let config: cpal::StreamConfig = supported_cfg.into();
                let rms_ref = latest_rms.clone();

                let stream_res = match sample_fmt {
                    cpal::SampleFormat::F32 => device.build_input_stream(
                        &config,
                        move |data: &[f32], _| {
                            let sum: f32 = data.iter().map(|s| s * s).sum();
                            let rms = (sum / data.len().max(1) as f32).sqrt();
                            if let Ok(mut g) = rms_ref.lock() {
                                *g = if rms > *g { rms } else { *g * 0.7 + rms * 0.3 };
                            }
                        },
                        |err| tracing::debug!("Audio input error: {err}"),
                        None,
                    ),
                    cpal::SampleFormat::I16 => device.build_input_stream(
                        &config,
                        move |data: &[i16], _| {
                            let sum: f32 = data
                                .iter()
                                .map(|s| {
                                    let f = *s as f32 / i16::MAX as f32;
                                    f * f
                                })
                                .sum();
                            let count = (data.len().max(1) / channels.max(1)).max(1) as f32;
                            let rms = (sum / (count * channels.max(1) as f32)).sqrt();
                            if let Ok(mut g) = rms_ref.lock() {
                                *g = rms.max(*g * 0.7);
                            }
                        },
                        |err| tracing::debug!("Audio input error: {err}"),
                        None,
                    ),
                    cpal::SampleFormat::U16 => device.build_input_stream(
                        &config,
                        move |data: &[u16], _| {
                            let mid = u16::MAX as f32 / 2.0;
                            let sum: f32 = data
                                .iter()
                                .map(|s| {
                                    let f = (*s as f32 - mid) / mid;
                                    f * f
                                })
                                .sum();
                            let rms = (sum / data.len().max(1) as f32).sqrt();
                            if let Ok(mut g) = rms_ref.lock() {
                                *g = rms.max(*g * 0.7);
                            }
                        },
                        |err| tracing::debug!("Audio input error: {err}"),
                        None,
                    ),
                    _ => Err(cpal::BuildStreamError::StreamConfigNotSupported),
                };

                let stream = match stream_res {
                    Ok(s) => s,
                    Err(e) => {
                        let _ = ready_tx.send((false, active_name, Some(format!("Cannot open mic stream: {e}"))));
                        return;
                    }
                };

                if let Err(e) = stream.play() {
                    let _ = ready_tx.send((false, active_name, Some(format!("Failed starting mic stream: {e}"))));
                    return;
                }

                let _ = ready_tx.send((true, active_name, None));

                while !stop_flag.load(Ordering::Relaxed) {
                    std::thread::sleep(Duration::from_millis(80));
                }
                drop(stream);
            }));

            if let Err(panic_val) = outcome {
                tracing::error!("Audio capture thread panicked: {panic_val:?}");
                let _ = ready_tx_panic.send((false, None, Some("Audio driver panicked during initialization".to_string())));
            }
        })
        .ok();

    ready_rx
        .recv_timeout(Duration::from_secs(3))
        .unwrap_or((false, None, Some("Timed out opening microphone".to_string())))
}

#[cfg(feature = "audio-capture")]
pub fn spawn_audio_monitor(ctx: AppContext, mut reload_rx: watch::Receiver<u64>) {
    tokio::spawn(async move {
        let latest_rms = Arc::new(std::sync::Mutex::new(0.0f32));

        loop {
            let devices = list_input_devices();
            let (selected_name, mut current_threshold, mut current_release, mut current_smoothing, mut current_gain) = {
                let cfg = ctx.config.read().await;
                (
                    cfg.avatar.mic_device.clone(),
                    cfg.avatar.threshold,
                    cfg.avatar.release_ms,
                    cfg.avatar.smoothing,
                    cfg.avatar.gain,
                )
            };

            let stop_flag = Arc::new(AtomicBool::new(false));
            let (active, active_name, err_msg) = spawn_capture_thread(
                selected_name,
                latest_rms.clone(),
                stop_flag.clone(),
            );

            {
                let mut state = ctx.state.write().await;
                state.audio.devices = devices;
                state.audio.device_active = active;
                state.audio.active_device = active_name;
                state.audio.error = err_msg;
            }

            let mut smoothed = 0.0f32;
            let mut speaking = false;
            let mut last_loud = Instant::now() - Duration::from_secs(10);
            let mut last_sent_level = -1.0f32;
            let mut last_sent_speaking = false;
            let mut ticker = tokio::time::interval(Duration::from_millis(45));
            let mut cfg_check_counter = 0u32;

            loop {
                tokio::select! {
                    changed = reload_rx.changed() => {
                        stop_flag.store(true, Ordering::Relaxed);
                        if changed.is_err() {
                            return;
                        }
                        break;
                    }
                    _ = ticker.tick() => {
                        cfg_check_counter = cfg_check_counter.wrapping_add(1);
                        if cfg_check_counter % 10 == 0 {
                            let cfg = ctx.config.read().await;
                            current_threshold = cfg.avatar.threshold;
                            current_release = cfg.avatar.release_ms;
                            current_smoothing = cfg.avatar.smoothing;
                            current_gain = cfg.avatar.gain;
                        }

                        if TEST_TALK_ACTIVE.load(Ordering::SeqCst) {
                            continue;
                        }

                        let raw = {
                            if let Ok(mut g) = latest_rms.lock() {
                                let v = *g;
                                *g *= 0.65;
                                v
                            } else {
                                0.0
                            }
                        };

                        let boosted = (raw * current_gain).clamp(0.0, 1.0);
                        let alpha = (1.0 - current_smoothing).clamp(0.05, 1.0);
                        smoothed = smoothed * (1.0 - alpha) + boosted * alpha;

                        if smoothed >= current_threshold {
                            last_loud = Instant::now();
                            speaking = true;
                        } else if speaking && last_loud.elapsed() >= Duration::from_millis(current_release) {
                            speaking = false;
                        }

                        let changed = speaking != last_sent_speaking
                            || (smoothed - last_sent_level).abs() > 0.015;
                        if changed {
                            last_sent_level = smoothed;
                            last_sent_speaking = speaking;
                            {
                                let mut s = ctx.state.write().await;
                                s.audio.level = smoothed;
                                s.audio.speaking = speaking;
                            }
                            ctx.broadcast(WsMessage::Avatar {
                                level: smoothed,
                                speaking,
                            });
                        }
                    }
                }
            }
        }
    });
}

#[cfg(not(feature = "audio-capture"))]
pub fn spawn_audio_monitor(ctx: AppContext, _reload_rx: watch::Receiver<u64>) {
    tokio::spawn(async move {
        let mut state = ctx.state.write().await;
        state.audio.device_active = false;
        state.audio.error = Some("Audio capture feature disabled in this build".to_string());
    });
}
