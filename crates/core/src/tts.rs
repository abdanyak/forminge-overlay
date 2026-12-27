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

    let encoded = urlencode_query(&text);
    let endpoints = [
        format!("https://translate.googleapis.com/translate_tts?ie=UTF-8&client=gtx&tl={lang}&q={encoded}"),
        format!("https://translate.google.com/translate_tts?ie=UTF-8&client=tw-ob&tl={lang}&q={encoded}"),
    ];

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
                        let looks_html = v.starts_with(b"<!") || v.starts_with(b"<h") || v.starts_with(b"<H");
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
    }
}
