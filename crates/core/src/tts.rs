use std::collections::HashMap;
use std::sync::{Arc, OnceLock};
use tokio::sync::RwLock;

const MAX_CACHE_ENTRIES: usize = 48;
const MAX_TTS_CHARS: usize = 200;

static TTS_CACHE: OnceLock<Arc<RwLock<HashMap<String, Vec<u8>>>>> = OnceLock::new();

fn cache() -> Arc<RwLock<HashMap<String, Vec<u8>>>> {
    TTS_CACHE
        .get_or_init(|| Arc::new(RwLock::new(HashMap::new())))
        .clone()
}

pub fn sanitize_tts_text(input: &str) -> String {
    let cleaned: String = input
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let chars: Vec<char> = cleaned.chars().collect();
    if chars.len() > MAX_TTS_CHARS {
        chars[..MAX_TTS_CHARS].iter().collect()
    } else {
        cleaned
    }
}

pub fn normalize_lang(lang: &str) -> &'static str {
    match lang.trim().to_ascii_lowercase().as_str() {
        "en" | "en-us" | "en-gb" => "en",
        "ja" | "jp" | "ja-jp" => "ja",
        _ => "id",
    }
}

pub fn normalize_voice(voice: &str) -> &'static str {
    match voice.trim().to_ascii_lowercase().as_str() {
        "anime-cute" => "anime-cute",
        "anime-jp" => "anime-jp",
        "kawaii-soft" => "kawaii-soft",
        "energetic" => "energetic",
        "deep-narrator" => "deep-narrator",
        "demon-boss" => "demon-boss",
        "robot-mecha" => "robot-mecha",
        "en-brian" => "en-brian",
        _ => "default",
    }
}

#[derive(Debug, Clone, Copy)]
pub struct VoiceProfile {
    pub pitch_semitones: f32,
    pub speed_mul: f32,
    pub robot_ring_hz: f32, // 0.0 = off
    pub force_lang: Option<&'static str>,
    pub use_streamelements_brian: bool,
}

pub fn voice_profile(voice: &str) -> VoiceProfile {
    match normalize_voice(voice) {
        "anime-cute" => VoiceProfile {
            pitch_semitones: 5.5,
            speed_mul: 1.04,
            robot_ring_hz: 0.0,
            force_lang: None,
            use_streamelements_brian: false,
        },
        "anime-jp" => VoiceProfile {
            pitch_semitones: 3.5,
            speed_mul: 1.03,
            robot_ring_hz: 0.0,
            force_lang: Some("ja"),
            use_streamelements_brian: false,
        },
        "kawaii-soft" => VoiceProfile {
            pitch_semitones: 3.0,
            speed_mul: 0.96,
            robot_ring_hz: 0.0,
            force_lang: None,
            use_streamelements_brian: false,
        },
        "energetic" => VoiceProfile {
            pitch_semitones: 1.8,
            speed_mul: 1.10,
            robot_ring_hz: 0.0,
            force_lang: None,
            use_streamelements_brian: false,
        },
        "deep-narrator" => VoiceProfile {
            pitch_semitones: -4.5,
            speed_mul: 0.96,
            robot_ring_hz: 0.0,
            force_lang: None,
            use_streamelements_brian: false,
        },
        "demon-boss" => VoiceProfile {
            pitch_semitones: -7.0,
            speed_mul: 0.90,
            robot_ring_hz: 0.0,
            force_lang: None,
            use_streamelements_brian: false,
        },
        "robot-mecha" => VoiceProfile {
            pitch_semitones: -1.5,
            speed_mul: 1.0,
            robot_ring_hz: 42.0,
            force_lang: None,
            use_streamelements_brian: false,
        },
        "en-brian" => VoiceProfile {
            pitch_semitones: 0.0,
            speed_mul: 1.0,
            robot_ring_hz: 0.0,
            force_lang: Some("en"),
            use_streamelements_brian: true,
        },
        _ => VoiceProfile {
            pitch_semitones: 0.0,
            speed_mul: 1.0,
            robot_ring_hz: 0.0,
            force_lang: None,
            use_streamelements_brian: false,
        },
    }
}

fn urlencode_query(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 2);
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

pub async fn synthesize_tts_mp3(
    client: &reqwest::Client,
    raw_text: &str,
    raw_lang: &str,
) -> Result<Vec<u8>, String> {
    synthesize_tts_mp3_with_voice(client, raw_text, raw_lang, "default").await
}

pub async fn synthesize_tts_mp3_with_voice(
    client: &reqwest::Client,
    raw_text: &str,
    raw_lang: &str,
    raw_voice: &str,
) -> Result<Vec<u8>, String> {
    let text = sanitize_tts_text(raw_text);
    if text.is_empty() {
        return Err("TTS text is empty".to_string());
    }
    let profile = voice_profile(raw_voice);
    let lang = profile.force_lang.unwrap_or_else(|| normalize_lang(raw_lang));
    let provider_tag = if profile.use_streamelements_brian {
        "se-brian"
    } else {
        lang
    };
    let key = format!("{provider_tag}:{text}");

    let cache_handle = cache();
    {
        let r = cache_handle.read().await;
        if let Some(bytes) = r.get(&key) {
            return Ok(bytes.clone());
        }
    }

    let encoded = urlencode_query(&text);
    let mut endpoints = Vec::new();
    if profile.use_streamelements_brian {
        endpoints.push(format!(
            "https://api.streamelements.com/kappa/v2/speech?voice=Brian&text={encoded}"
        ));
    }
    endpoints.push(format!(
        "https://translate.googleapis.com/translate_tts?ie=UTF-8&client=gtx&tl={lang}&q={encoded}"
    ));
    endpoints.push(format!(
        "https://translate.google.com/translate_tts?ie=UTF-8&client=tw-ob&tl={lang}&q={encoded}"
    ));

    let mut last_err = String::from("No TTS endpoint succeeded");
    let mut fetched: Option<Vec<u8>> = None;

    for url in &endpoints {
        match client
            .get(url)
            .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/128.0.0.0 Safari/537.36")
            .header("Referer", "https://translate.google.com/")
            .send()
            .await
        {
            Ok(resp) => {
                if !resp.status().is_success() {
                    last_err = format!("TTS HTTP {}", resp.status());
                    tracing::warn!("TTS endpoint failed ({}): {last_err}", url);
                    continue;
                }
                match resp.bytes().await {
                    Ok(b) => {
                        let v = b.to_vec();
                        let looks_html =
                            v.starts_with(b"<!") || v.starts_with(b"<h") || v.starts_with(b"<H");
                        if v.len() > 128 && !looks_html {
                            fetched = Some(v);
                            break;
                        }
                        last_err = format!("TTS returned invalid audio payload ({} bytes)", v.len());
                    }
                    Err(e) => last_err = format!("Failed reading TTS audio bytes: {e}"),
                }
            }
            Err(e) => {
                last_err = format!("TTS request failed: {e}");
                tracing::warn!("TTS request error: {e}");
            }
        }
    }

    let Some(bytes) = fetched else {
        return Err(last_err);
    };

    {
        let mut w = cache_handle.write().await;
        if w.len() >= MAX_CACHE_ENTRIES {
            w.clear();
        }
        w.insert(key, bytes.clone());
    }

    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_and_truncates_tts_text() {
        assert_eq!(sanitize_tts_text("  halo\n\tdunia  "), "halo dunia");
        let long = "a".repeat(300);
        assert_eq!(sanitize_tts_text(&long).len(), MAX_TTS_CHARS);
        assert_eq!(normalize_lang("EN-US"), "en");
        assert_eq!(normalize_lang("id-ID"), "id");
        assert_eq!(normalize_lang("ja"), "ja");
        assert!(voice_profile("anime-cute").pitch_semitones > 4.0);
        assert!(voice_profile("deep-narrator").pitch_semitones < -3.0);
        assert_eq!(voice_profile("anime-jp").force_lang, Some("ja"));
        assert!(voice_profile("robot-mecha").robot_ring_hz > 0.0);
        assert!(voice_profile("en-brian").use_streamelements_brian);
    }
}
