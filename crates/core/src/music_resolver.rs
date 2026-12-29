use serde::Deserialize;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

const CACHE_MAX_ENTRIES: usize = 64;
const CACHE_TTL: Duration = Duration::from_secs(10 * 60);
const MAX_HTML_BYTES: usize = 2 * 1024 * 1024;
const DESKTOP_UA: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/132.0.0.0 Safari/537.36";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedTrack {
    pub video_id: String,
    pub title: String,
    pub artist: String,
    pub duration_secs: Option<u64>,
    pub cover_url: Option<String>,
    pub source: String, // "youtube_url" | "spotify_url" | "youtube_search"
}

pub struct SearchCache {
    entries: Mutex<HashMap<String, (ResolvedTrack, Instant)>>,
}

impl Default for SearchCache {
    fn default() -> Self {
        Self {
            entries: Mutex::new(HashMap::new()),
        }
    }
}

impl SearchCache {
    pub fn get(&self, key: &str) -> Option<ResolvedTrack> {
        let mut map = self.entries.lock().ok()?;
        let norm = key.trim().to_ascii_lowercase();
        if let Some((track, saved_at)) = map.get(&norm) {
            if saved_at.elapsed() < CACHE_TTL {
                return Some(track.clone());
            }
            map.remove(&norm);
        }
        None
    }

    pub fn insert(&self, key: &str, track: ResolvedTrack) {
        if let Ok(mut map) = self.entries.lock() {
            let norm = key.trim().to_ascii_lowercase();
            if map.len() >= CACHE_MAX_ENTRIES && !map.contains_key(&norm) {
                map.retain(|_, (_, ts)| ts.elapsed() < CACHE_TTL);
                if map.len() >= CACHE_MAX_ENTRIES {
                    if let Some(oldest) = map
                        .iter()
                        .min_by_key(|(_, (_, ts))| *ts)
                        .map(|(k, _)| k.clone())
                    {
                        map.remove(&oldest);
                    }
                }
            }
            map.insert(norm, (track, Instant::now()));
        }
    }
}

pub fn is_valid_video_id(s: &str) -> bool {
    s.len() == 11 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

pub fn is_valid_spotify_id(s: &str) -> bool {
    (15..=32).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric())
}

pub fn extract_youtube_video_id(input: &str) -> Option<String> {
    let raw = input.trim().trim_matches(|c| c == '<' || c == '>' || c == '"' || c == '\'');
    if raw.is_empty() {
        return None;
    }
    let candidate = if raw.starts_with("http://") || raw.starts_with("https://") {
        raw.to_string()
    } else if raw.contains("youtube.com/") || raw.contains("youtu.be/") {
        format!("https://{raw}")
    } else {
        return None;
    };

    let after_scheme = candidate
        .strip_prefix("https://")
        .or_else(|| candidate.strip_prefix("http://"))?;
    let (host_port, rest) = match after_scheme.find('/') {
        Some(idx) => (&after_scheme[..idx], &after_scheme[idx + 1..]),
        None => return None,
    };
    let host = host_port
        .split(':')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();

    if host == "youtu.be" || host == "www.youtu.be" {
        let id = rest.split(['?', '#', '/']).next().unwrap_or("");
        return is_valid_video_id(id).then(|| id.to_string());
    }

    let is_yt_host = matches!(
        host.as_str(),
        "youtube.com" | "www.youtube.com" | "m.youtube.com" | "music.youtube.com" | "youtube-nocookie.com" | "www.youtube-nocookie.com"
    );
    if !is_yt_host {
        return None;
    }

    let (path, query_frag) = match rest.find('?') {
        Some(idx) => (&rest[..idx], &rest[idx + 1..]),
        None => (rest.split('#').next().unwrap_or(rest), ""),
    };

    // ?v=VIDEO_ID
    let query = query_frag.split('#').next().unwrap_or("");
    for pair in query.split('&') {
        if let Some(val) = pair.strip_prefix("v=") {
            if is_valid_video_id(val) {
                return Some(val.to_string());
            }
        }
    }

    // /shorts/ID, /live/ID, /embed/ID, /v/ID
    let mut segs = path.split('/').filter(|s| !s.is_empty());
    if let (Some(first), Some(second)) = (segs.next(), segs.next()) {
        if matches!(first, "shorts" | "live" | "embed" | "v") && is_valid_video_id(second) {
            return Some(second.to_string());
        }
    }

    None
}

pub fn extract_spotify_track_id(input: &str) -> Option<String> {
    let raw = input.trim().trim_matches(|c| c == '<' || c == '>' || c == '"' || c == '\'');
    if let Some(id) = raw.strip_prefix("spotify:track:") {
        let clean = id.split(['?', '#']).next().unwrap_or("");
        return is_valid_spotify_id(clean).then(|| clean.to_string());
    }
    let candidate = if raw.starts_with("http://") || raw.starts_with("https://") {
        raw.to_string()
    } else if raw.contains("open.spotify.com/") {
        format!("https://{raw}")
    } else {
        return None;
    };
    let after_scheme = candidate
        .strip_prefix("https://")
        .or_else(|| candidate.strip_prefix("http://"))?;
    let (host_port, rest) = after_scheme.split_once('/')?;
    let host = host_port.split(':').next().unwrap_or("").to_ascii_lowercase();
    if host != "open.spotify.com" {
        return None;
    }
    let path = rest.split(['?', '#']).next().unwrap_or("");
    let segs: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    // /track/{id} or /intl-xx/track/{id}
    for win in segs.windows(2) {
        if win[0] == "track" && is_valid_spotify_id(win[1]) {
            return Some(win[1].to_string());
        }
    }
    None
}

fn is_spotify_short_link(input: &str) -> bool {
    let lower = input.trim().to_ascii_lowercase();
    lower.starts_with("https://spotify.link/")
        || lower.starts_with("http://spotify.link/")
        || lower.starts_with("spotify.link/")
}

fn pct_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else if b == b' ' {
            out.push('+');
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

pub fn parse_duration_text(text: &str) -> Option<u64> {
    let clean: String = text
        .trim()
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == ':' || *c == '.')
        .collect();
    if clean.is_empty() {
        return None;
    }
    let parts: Vec<&str> = clean.split([':', '.']).filter(|s| !s.is_empty()).collect();
    match parts.as_slice() {
        [m, s] => {
            let mins = m.parse::<u64>().ok()?;
            let secs = s.parse::<u64>().ok()?;
            if secs >= 60 {
                return None;
            }
            Some(mins * 60 + secs)
        }
        [h, m, s] => {
            let hrs = h.parse::<u64>().ok()?;
            let mins = m.parse::<u64>().ok()?;
            let secs = s.parse::<u64>().ok()?;
            if mins >= 60 || secs >= 60 {
                return None;
            }
            Some(hrs * 3600 + mins * 60 + secs)
        }
        _ => None,
    }
}

fn extract_text_node(v: &Value) -> Option<String> {
    if let Some(s) = v.get("simpleText").and_then(Value::as_str) {
        let t = s.trim();
        if !t.is_empty() {
            return Some(t.to_string());
        }
    }
    if let Some(runs) = v.get("runs").and_then(Value::as_array) {
        let mut out = String::new();
        for r in runs {
            if let Some(t) = r.get("text").and_then(Value::as_str) {
                out.push_str(t);
            }
        }
        let trimmed = out.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }
    None
}

fn is_live_badge(vr: &Value) -> bool {
    if let Some(badges) = vr.get("badges").and_then(Value::as_array) {
        for b in badges {
            let lbl = b
                .pointer("/metadataBadgeRenderer/style")
                .and_then(Value::as_str)
                .unwrap_or("");
            if lbl.contains("LIVE") {
                return true;
            }
        }
    }
    false
}

fn parse_video_renderer(vr: &Value, max_duration_secs: u64) -> Option<ResolvedTrack> {
    let id = vr.get("videoId").and_then(Value::as_str)?;
    if !is_valid_video_id(id) || is_live_badge(vr) {
        return None;
    }
    let duration_secs = vr
        .get("lengthText")
        .and_then(extract_text_node)
        .and_then(|s| parse_duration_text(&s));

    if max_duration_secs > 0 {
        match duration_secs {
            Some(d) if d > max_duration_secs => return None,
            None => return None,
            _ => {}
        }
    }

    let title = vr
        .get("title")
        .and_then(extract_text_node)
        .unwrap_or_else(|| id.to_string());
    let artist = vr
        .get("ownerText")
        .or_else(|| vr.get("shortBylineText"))
        .or_else(|| vr.get("longBylineText"))
        .and_then(extract_text_node)
        .unwrap_or_else(|| "YouTube".to_string());
    let cover_url = vr
        .pointer("/thumbnail/thumbnails")
        .and_then(Value::as_array)
        .and_then(|arr| arr.last())
        .and_then(|t| t.get("url"))
        .and_then(Value::as_str)
        .map(|s| s.to_string())
        .or_else(|| Some(format!("https://i.ytimg.com/vi/{id}/hqdefault.jpg")));

    Some(ResolvedTrack {
        video_id: id.to_string(),
        title,
        artist,
        duration_secs,
        cover_url,
        source: "youtube_search".to_string(),
    })
}

fn collect_video_renderers_recursive(
    v: &Value,
    max_duration_secs: u64,
    depth: usize,
    out: &mut Vec<ResolvedTrack>,
    limit: usize,
) {
    if depth > 18 || out.len() >= limit {
        return;
    }
    match v {
        Value::Object(map) => {
            if let Some(vr) = map.get("videoRenderer") {
                if let Some(track) = parse_video_renderer(vr, max_duration_secs) {
                    if !out.iter().any(|x| x.video_id == track.video_id) {
                        out.push(track);
                        if out.len() >= limit {
                            return;
                        }
                    }
                }
            }
            for child in map.values() {
                collect_video_renderers_recursive(child, max_duration_secs, depth + 1, out, limit);
                if out.len() >= limit {
                    return;
                }
            }
        }
        Value::Array(arr) => {
            for item in arr {
                collect_video_renderers_recursive(item, max_duration_secs, depth + 1, out, limit);
                if out.len() >= limit {
                    return;
                }
            }
        }
        _ => {}
    }
}

pub fn parse_innertube_search_results(body: &str, max_duration_secs: u64, limit: usize) -> Vec<ResolvedTrack> {
    let Ok(val) = serde_json::from_str::<Value>(body) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    collect_video_renderers_recursive(&val, max_duration_secs, 0, &mut out, limit);
    out
}

pub fn parse_innertube_search_json(body: &str, max_duration_secs: u64) -> Option<ResolvedTrack> {
    let results = parse_innertube_search_results(body, max_duration_secs, 8);
    if results.is_empty() {
        return None;
    }
    results
        .iter()
        .find(|t| {
            let low = t.title.to_ascii_lowercase();
            (low.contains("official audio") || low.contains("official music video"))
                && t.duration_secs.is_none_or(|d| d <= 600)
        })
        .cloned()
        .or_else(|| results.into_iter().next())
}

pub fn extract_yt_initial_data(html: &str) -> Option<&str> {
    for marker in ["var ytInitialData = ", "window[\"ytInitialData\"] = ", "ytInitialData = "] {
        if let Some(start_marker) = html.find(marker) {
            let start = start_marker + marker.len();
            if let Some(end_rel) = html[start..].find(";</script>") {
                return Some(&html[start..start + end_rel]);
            }
        }
    }
    None
}

#[derive(Deserialize)]
struct OEmbedResp {
    title: Option<String>,
    author_name: Option<String>,
    thumbnail_url: Option<String>,
}

fn extract_html_meta_content(html: &str, attr_val: &str) -> Option<String> {
    let lower = html.to_ascii_lowercase();
    let needle = attr_val.to_ascii_lowercase();
    let mut pos = 0;
    while let Some(rel) = lower[pos..].find(&needle) {
        let idx = pos + rel;
        let tag_start = lower[..idx].rfind("<meta")?;
        let tag_end_rel = html[tag_start..].find('>')?;
        let tag = &html[tag_start..tag_start + tag_end_rel + 1];
        let tag_lower = tag.to_ascii_lowercase();
        if let Some(cidx) = tag_lower.find("content=") {
            let after = &tag[cidx + 8..];
            let quote = after.chars().next()?;
            if quote == '"' || quote == '\'' {
                let inner = &after[1..];
                if let Some(end_q) = inner.find(quote) {
                    let val = html_unescape(inner[..end_q].trim());
                    if !val.is_empty() {
                        return Some(val);
                    }
                }
            }
        }
        pos = idx + needle.len();
    }
    None
}

fn html_unescape(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&#x27;", "'")
        .replace("&#39;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
}

pub fn parse_spotify_html_query(html: &str, fallback_title: Option<&str>) -> Option<(String, String)> {
    let og_title = extract_html_meta_content(html, "property=\"og:title\"")
        .or_else(|| fallback_title.map(|s| s.to_string()));
    let og_desc = extract_html_meta_content(html, "property=\"og:description\"")
        .or_else(|| extract_html_meta_content(html, "name=\"description\""));

    let title = og_title?.trim().to_string();
    let artist = if let Some(desc) = og_desc {
        // Spotify og:description is typically "Artist · Song · Year" or "Artist1, Artist2 · Album · Song · Year"
        let first_seg = desc.split('·').next().unwrap_or("").trim();
        if !first_seg.is_empty()
            && !first_seg.to_ascii_lowercase().starts_with("listen to ")
            && !first_seg.eq_ignore_ascii_case(&title)
        {
            first_seg.to_string()
        } else {
            String::new()
        }
    } else {
        String::new()
    };

    if title.is_empty() {
        None
    } else {
        Some((title, artist))
    }
}

async fn read_body_limited(resp: reqwest::Response, max_bytes: usize) -> Option<String> {
    let bytes = resp.bytes().await.ok()?;
    let slice = if bytes.len() > max_bytes {
        &bytes[..max_bytes]
    } else {
        &bytes[..]
    };
    Some(String::from_utf8_lossy(slice).into_owned())
}

async fn fetch_youtube_oembed(client: &reqwest::Client, video_id: &str) -> Option<OEmbedResp> {
    let url = format!(
        "https://www.youtube.com/oembed?url=https://www.youtube.com/watch?v={video_id}&format=json"
    );
    let resp = client
        .get(&url)
        .timeout(Duration::from_secs(4))
        .send()
        .await
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    resp.json::<OEmbedResp>().await.ok()
}

async fn resolve_spotify_metadata(
    client: &reqwest::Client,
    track_id: &str,
) -> Result<(String, String, Option<String>), String> {
    let track_url = format!("https://open.spotify.com/track/{track_id}");
    let oembed_url = format!("https://open.spotify.com/oembed?url={}", pct_encode(&track_url));

    let mut title = String::new();
    let mut artist = String::new();
    let mut cover = None;

    if let Ok(resp) = client
        .get(&oembed_url)
        .header("User-Agent", DESKTOP_UA)
        .timeout(Duration::from_secs(5))
        .send()
        .await
    {
        if resp.status().is_success() {
            if let Ok(oe) = resp.json::<OEmbedResp>().await {
                if let Some(t) = oe.title {
                    title = t.trim().to_string();
                }
                if let Some(a) = oe.author_name {
                    artist = a.trim().to_string();
                }
                cover = oe.thumbnail_url;
            }
        }
    }

    // Spotify oEmbed often omits author_name; fetch lightweight meta tags for exact artist.
    if artist.is_empty() || title.is_empty() {
        if let Ok(resp) = client
            .get(&track_url)
            .header("User-Agent", DESKTOP_UA)
            .header("Accept-Language", "en-US,en;q=0.9,id;q=0.8")
            .timeout(Duration::from_secs(6))
            .send()
            .await
        {
            if resp.status().is_success() {
                if let Some(html) = read_body_limited(resp, 512 * 1024).await {
                    if let Some((t, a)) =
                        parse_spotify_html_query(&html, (!title.is_empty()).then_some(title.as_str()))
                    {
                        if title.is_empty() {
                            title = t;
                        }
                        if artist.is_empty() {
                            artist = a;
                        }
                    }
                }
            }
        }
    }

    if title.is_empty() {
        return Err("Gagal membaca judul lagu dari link Spotify.".to_string());
    }
    Ok((title, artist, cover))
}

pub async fn search_youtube_candidates(
    client: &reqwest::Client,
    query: &str,
    max_duration_secs: u64,
    limit: usize,
) -> Result<Vec<ResolvedTrack>, String> {
    let cap = limit.clamp(1, 12);
    // Primary: InnerTube JSON search (videos only via params="EgIQAQ==")
    let body = serde_json::json!({
        "context": {
            "client": {
                "clientName": "WEB",
                "clientVersion": "2.20250101.00.00",
                "hl": "id",
                "gl": "ID"
            }
        },
        "query": query,
        "params": "EgIQAQ=="
    });

    if let Ok(resp) = client
        .post("https://www.youtube.com/youtubei/v1/search?prettyPrint=false")
        .header("User-Agent", DESKTOP_UA)
        .header("Content-Type", "application/json")
        .json(&body)
        .timeout(Duration::from_secs(7))
        .send()
        .await
    {
        if resp.status().is_success() {
            if let Some(text) = read_body_limited(resp, MAX_HTML_BYTES).await {
                let items = parse_innertube_search_results(&text, max_duration_secs, cap);
                if !items.is_empty() {
                    return Ok(items);
                }
            }
        }
    }

    // Fallback: YouTube search HTML page (ytInitialData)
    let url = format!(
        "https://www.youtube.com/results?search_query={}&sp=EgIQAQ%253D%253D",
        pct_encode(query)
    );
    let resp = client
        .get(&url)
        .header("User-Agent", DESKTOP_UA)
        .header("Accept-Language", "id-ID,id;q=0.9,en-US;q=0.8")
        .timeout(Duration::from_secs(8))
        .send()
        .await
        .map_err(|e| format!("Gagal mencari di YouTube: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("Pencarian YouTube mengembalikan HTTP {}", resp.status()));
    }
    let html = read_body_limited(resp, MAX_HTML_BYTES)
        .await
        .ok_or_else(|| "Respons pencarian YouTube kosong.".to_string())?;
    let json_slice = extract_yt_initial_data(&html)
        .ok_or_else(|| "Hasil pencarian YouTube tidak ditemukan.".to_string())?;
    let items = parse_innertube_search_results(json_slice, max_duration_secs, cap);
    if items.is_empty() {
        Err(format!("Lagu \"{query}\" tidak ditemukan atau melebihi batas durasi."))
    } else {
        Ok(items)
    }
}

async fn search_youtube(
    client: &reqwest::Client,
    query: &str,
    max_duration_secs: u64,
) -> Result<ResolvedTrack, String> {
    let items = search_youtube_candidates(client, query, max_duration_secs, 8).await?;
    items
        .iter()
        .find(|t| {
            let low = t.title.to_ascii_lowercase();
            (low.contains("official audio") || low.contains("official music video"))
                && t.duration_secs.is_none_or(|d| d <= 600)
        })
        .cloned()
        .or_else(|| items.into_iter().next())
        .ok_or_else(|| format!("Lagu \"{query}\" tidak ditemukan."))
}

pub async fn resolve_request_query(
    client: &reqwest::Client,
    cache: &SearchCache,
    raw_query: &str,
    max_duration_secs: u64,
) -> Result<ResolvedTrack, String> {
    let query = raw_query.trim();
    if query.is_empty() {
        return Err("Masukkan judul lagu, artis, atau link YouTube/Spotify.".to_string());
    }
    if query.chars().count() > 200 {
        return Err("Query lagu terlalu panjang (maks 200 karakter).".to_string());
    }

    let cache_key = format!("{max_duration_secs}:{query}");
    if let Some(hit) = cache.get(&cache_key) {
        return Ok(hit);
    }

    // 1. Direct YouTube / YouTube Music link
    if let Some(vid) = extract_youtube_video_id(query) {
        let mut title = vid.clone();
        let mut artist = "YouTube".to_string();
        let mut cover_url = Some(format!("https://i.ytimg.com/vi/{vid}/hqdefault.jpg"));
        if let Some(oe) = fetch_youtube_oembed(client, &vid).await {
            if let Some(t) = oe.title.filter(|s| !s.trim().is_empty()) {
                title = t;
            }
            if let Some(a) = oe.author_name.filter(|s| !s.trim().is_empty()) {
                artist = a;
            }
            if let Some(c) = oe.thumbnail_url.filter(|s| !s.trim().is_empty()) {
                cover_url = Some(c);
            }
        }
        let resolved = ResolvedTrack {
            video_id: vid,
            title,
            artist,
            duration_secs: None,
            cover_url,
            source: "youtube_url".to_string(),
        };
        cache.insert(&cache_key, resolved.clone());
        return Ok(resolved);
    }

    // 2. Spotify short link or track URL -> read metadata -> match on YouTube
    let spotify_id = if let Some(id) = extract_spotify_track_id(query) {
        Some(id)
    } else if is_spotify_short_link(query) {
        let full_url = if query.starts_with("http") {
            query.to_string()
        } else {
            format!("https://{query}")
        };
        client
            .get(&full_url)
            .header("User-Agent", DESKTOP_UA)
            .timeout(Duration::from_secs(5))
            .send()
            .await
            .ok()
            .and_then(|r| extract_spotify_track_id(r.url().as_str()))
    } else {
        None
    };

    if let Some(sp_id) = spotify_id {
        let (sp_title, sp_artist, sp_cover) = resolve_spotify_metadata(client, &sp_id).await?;
        let search_term = if sp_artist.is_empty() {
            sp_title.clone()
        } else {
            format!("{sp_artist} - {sp_title}")
        };
        let mut yt = search_youtube(client, &search_term, max_duration_secs).await?;
        yt.title = sp_title;
        if !sp_artist.is_empty() {
            yt.artist = sp_artist;
        }
        if sp_cover.is_some() {
            yt.cover_url = sp_cover;
        }
        yt.source = "spotify_url".to_string();
        cache.insert(&cache_key, yt.clone());
        return Ok(yt);
    }

    // 3. Plain text Title & Artist search
    let resolved = search_youtube(client, query, max_duration_secs).await?;
    cache.insert(&cache_key, resolved.clone());
    Ok(resolved)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_youtube_video_ids() {
        assert_eq!(
            extract_youtube_video_id("https://www.youtube.com/watch?v=dQw4w9WgXcQ&list=RD123"),
            Some("dQw4w9WgXcQ".into())
        );
        assert_eq!(
            extract_youtube_video_id("https://music.youtube.com/watch?v=abcDEF123_-&si=xyz"),
            Some("abcDEF123_-".into())
        );
        assert_eq!(
            extract_youtube_video_id("https://youtu.be/dQw4w9WgXcQ?t=42"),
            Some("dQw4w9WgXcQ".into())
        );
        assert_eq!(
            extract_youtube_video_id("https://www.youtube.com/shorts/dQw4w9WgXcQ"),
            Some("dQw4w9WgXcQ".into())
        );
        assert_eq!(extract_youtube_video_id("Hindia Evaluasi"), None);
        assert_eq!(extract_youtube_video_id("https://youtube.com/watch?v=short"), None);
    }

    #[test]
    fn extracts_spotify_track_ids() {
        assert_eq!(
            extract_spotify_track_id("https://open.spotify.com/track/4cOdK2wGLETKBW3PvgPWqT?si=abc"),
            Some("4cOdK2wGLETKBW3PvgPWqT".into())
        );
        assert_eq!(
            extract_spotify_track_id("https://open.spotify.com/intl-id/track/4cOdK2wGLETKBW3PvgPWqT"),
            Some("4cOdK2wGLETKBW3PvgPWqT".into())
        );
        assert_eq!(
            extract_spotify_track_id("spotify:track:4cOdK2wGLETKBW3PvgPWqT"),
            Some("4cOdK2wGLETKBW3PvgPWqT".into())
        );
        assert_eq!(extract_spotify_track_id("https://open.spotify.com/playlist/4cOdK2wGLETKBW3PvgPWqT"), None);
    }

    #[test]
    fn parses_spotify_meta_and_innertube_json() {
        let html = r#"<meta property="og:title" content="Evaluasi" /><meta property="og:description" content="Hindia · Menari Dengan Bayangan · 2019" />"#;
        let parsed = parse_spotify_html_query(html, None).unwrap();
        assert_eq!(parsed, ("Evaluasi".into(), "Hindia".into()));

        let json = r#"{
            "contents": {
                "twoColumnSearchResultsRenderer": {
                    "primaryContents": {
                        "sectionListRenderer": {
                            "contents": [{
                                "itemSectionRenderer": {
                                    "contents": [{
                                        "videoRenderer": {
                                            "videoId": "dQw4w9WgXcQ",
                                            "title": { "runs": [{ "text": "Hindia - Evaluasi" }] },
                                            "ownerText": { "runs": [{ "text": "Hindia" }] },
                                            "lengthText": { "simpleText": "3:14" },
                                            "thumbnail": { "thumbnails": [{ "url": "https://i.ytimg.com/vi/dQw4w9WgXcQ/hqdefault.jpg" }] }
                                        }
                                    }]
                                }
                            }]
                        }
                    }
                }
            }
        }"#;
        let track = parse_innertube_search_json(json, 600).unwrap();
        assert_eq!(track.video_id, "dQw4w9WgXcQ");
        assert_eq!(track.title, "Hindia - Evaluasi");
        assert_eq!(track.artist, "Hindia");
        assert_eq!(track.duration_secs, Some(194));
        assert!(parse_innertube_search_json(json, 120).is_none());
    }

    #[test]
    fn parses_indonesian_dot_and_colon_durations() {
        assert_eq!(parse_duration_text("3:31"), Some(211));
        assert_eq!(parse_duration_text("3.31"), Some(211));
        assert_eq!(parse_duration_text("1.20.51"), Some(4851));
        assert_eq!(parse_duration_text("4.72"), None);
        assert_eq!(parse_duration_text("1.65.10"), None);
        assert_eq!(parse_duration_text(""), None);
    }
}
