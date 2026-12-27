use std::collections::HashMap;
use std::sync::{Arc, OnceLock};
use tokio::sync::RwLock;

const MAX_CACHE_ENTRIES: usize = 32;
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
        _ => "id",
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
    let text = sanitize_tts_text(raw_text);
    if text.is_empty() {
        return Err("TTS text is empty".to_string());
    }
    let lang = normalize_lang(raw_lang);
    let key = format!("{lang}:{text}");

    let cache_handle = cache();
    {
        let r = cache_handle.read().await;
        if let Some(bytes) = r.get(&key) {
            return Ok(bytes.clone());
        }
    }

    let url = format!(
        "https://translate.googleapis.com/translate_tts?ie=UTF-8&client=gtx&tl={lang}&q={}",
        urlencode_query(&text)
    );

    let resp = client
        .get(&url)
        .header("User-Agent", "Mozilla/5.0")
        .send()
        .await
        .map_err(|e| format!("TTS request failed: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("TTS endpoint returned HTTP {}", resp.status()));
    }

    let bytes = resp
        .bytes()
        .await
        .map_err(|e| format!("Failed reading TTS audio bytes: {e}"))?
        .to_vec();

    if bytes.is_empty() {
        return Err("TTS returned empty audio".to_string());
    }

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
    }
}
