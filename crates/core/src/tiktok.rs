use crate::state::{AlertKind, AppContext, TikTokStatus, WsMessage};
use piratetok_live_rs::errors::TikTokLiveError;
use piratetok_live_rs::http::parse::parse_room_id;
use piratetok_live_rs::structs::config::CdnEndpoint;
use piratetok_live_rs::structs::proto::UserIdentity;
use piratetok_live_rs::structs::TikTokLiveEvent;
use piratetok_live_rs::websocket::connection::{run_websocket, WsSession};
use reqwest::header::{HeaderMap, HeaderValue};
use serde_json::Value;
use std::sync::atomic::Ordering;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};
use tokio::sync::{mpsc, watch};

const DESKTOP_CHROME_UA: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/132.0.0.0 Safari/537.36";
const RESOLVE_TIMEOUT: Duration = Duration::from_secs(7);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
const TTWID_TIMEOUT: Duration = Duration::from_secs(6);
const TTWID_CACHE_TTL: Duration = Duration::from_secs(30 * 60);
const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(10);
const STALE_TIMEOUT: Duration = Duration::from_secs(45);
const MAX_RETRIES: u32 = 8;

static TTWID_CACHE: LazyLock<Mutex<Option<(String, Instant)>>> = LazyLock::new(|| Mutex::new(None));

fn get_cached_ttwid() -> Option<String> {
    let guard = TTWID_CACHE.lock().ok()?;
    let (tok, saved_at) = guard.as_ref()?;
    if saved_at.elapsed() < TTWID_CACHE_TTL && !tok.is_empty() {
        Some(tok.clone())
    } else {
        None
    }
}

fn cache_ttwid(token: &str) {
    if token.trim().is_empty() {
        return;
    }
    if let Ok(mut guard) = TTWID_CACHE.lock() {
        *guard = Some((token.trim().to_string(), Instant::now()));
    }
}

fn clear_cached_ttwid() {
    if let Ok(mut guard) = TTWID_CACHE.lock() {
        *guard = None;
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ResolvedRoom {
    room_id: String,
    ttwid: Option<String>,
    source: &'static str,
}

fn extract_user(user: &Option<UserIdentity>) -> (String, Option<String>) {
    let Some(u) = user else {
        return ("TikTok Viewer".to_string(), None);
    };
    let name = if !u.nickname.trim().is_empty() {
        u.nickname.trim().to_string()
    } else if !u.unique_id.trim().is_empty() {
        u.unique_id.trim().to_string()
    } else {
        "TikTok Viewer".to_string()
    };
    let avatar = u
        .avatar_thumb
        .as_ref()
        .and_then(|img| img.url_list.first().cloned())
        .or_else(|| {
            u.avatar_medium
                .as_ref()
                .and_then(|img| img.url_list.first().cloned())
        });
    (name, avatar)
}

fn pct_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn extract_ttwid_from_headers(headers: &HeaderMap) -> Option<String> {
    for header in headers.get_all("set-cookie") {
        let Ok(value) = header.to_str() else {
            continue;
        };
        let first_pair = value.split(';').next().unwrap_or("").trim();
        let Some((name, val)) = first_pair.split_once('=') else {
            continue;
        };
        if name.trim().eq_ignore_ascii_case("ttwid") {
            let token = val.trim();
            if !token.is_empty() {
                return Some(token.to_string());
            }
        }
    }
    None
}

fn cookie_names_for_log(headers: &HeaderMap) -> String {
    let names: Vec<String> = headers
        .get_all("set-cookie")
        .iter()
        .filter_map(|h| h.to_str().ok())
        .filter_map(|s| s.split(';').next())
        .filter_map(|p| p.split('=').next())
        .map(|n| n.trim().to_string())
        .filter(|n| !n.is_empty())
        .collect();
    if names.is_empty() {
        "none".to_string()
    } else {
        names.join(",")
    }
}

fn build_http_client(
    proxy: Option<&str>,
    http1_only: bool,
    follow_redirects: bool,
) -> Result<reqwest::Client, String> {
    let mut headers = HeaderMap::new();
    headers.insert("Referer", HeaderValue::from_static("https://www.tiktok.com/"));
    headers.insert(
        "Accept-Language",
        HeaderValue::from_static("id-ID,id;q=0.9,en-US;q=0.8,en;q=0.7"),
    );

    let mut builder = reqwest::Client::builder()
        .user_agent(DESKTOP_CHROME_UA)
        .default_headers(headers)
        .connect_timeout(CONNECT_TIMEOUT)
        .timeout(RESOLVE_TIMEOUT);

    if http1_only {
        builder = builder.http1_only();
    }
    if !follow_redirects {
        builder = builder.redirect(reqwest::redirect::Policy::none());
    }
    if let Some(p) = proxy {
        let parsed = reqwest::Proxy::all(p).map_err(|e| format!("Proxy tidak valid: {e}"))?;
        builder = builder.proxy(parsed);
    }
    builder.build().map_err(|e| format!("HTTP client error: {e}"))
}

fn parse_sigi_live_html(username: &str, html: &str) -> Result<String, TikTokLiveError> {
    let marker = r#"id="SIGI_STATE""#;
    let json_slice = if let Some(idx) = html.find(marker) {
        let after = &html[idx..];
        let start = idx
            + after
                .find('>')
                .ok_or_else(|| TikTokLiveError::invalid("Format halaman live tidak lengkap"))?
            + 1;
        let end = start
            + html[start..]
                .find("</script>")
                .ok_or_else(|| TikTokLiveError::invalid("Tag script SIGI_STATE tidak tertutup"))?;
        &html[start..end]
    } else {
        return Err(TikTokLiveError::TikTokBlocked(
            "SIGI_STATE tidak ditemukan di halaman TikTok LIVE".to_string(),
        ));
    };

    let json: Value = serde_json::from_str(json_slice)
        .map_err(|e| TikTokLiveError::invalid(format!("SIGI_STATE JSON invalid: {e}")))?;

    let room_info = json
        .pointer("/LiveRoom/liveRoomUserInfo")
        .ok_or_else(|| TikTokLiveError::UserNotFound(username.to_string()))?;

    let room_id = room_info
        .pointer("/user/roomId")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    if room_id.is_empty() || room_id == "0" {
        return Err(TikTokLiveError::HostNotOnline("no active room".to_string()));
    }

    let status = room_info
        .pointer("/liveRoom/status")
        .and_then(Value::as_i64)
        .or_else(|| room_info.pointer("/user/status").and_then(Value::as_i64))
        .unwrap_or(0);
    if status != 2 {
        return Err(TikTokLiveError::HostNotOnline(format!("status={status}")));
    }

    Ok(room_id.to_string())
}

async fn resolve_via_api(
    client: &reqwest::Client,
    clean: &str,
    region: &str,
    lang: &str,
) -> Result<ResolvedRoom, TikTokLiveError> {
    let encoded = pct_encode(clean);
    let url = format!(
        "https://www.tiktok.com/api-live/user/room?aid=1988&app_name=tiktok_web&device_platform=web_pc&app_language={lang}&browser_language={lang}-{region}&region={region}&user_is_login=false&uniqueId={encoded}&sourceType=54&staleTime=600000"
    );
    let resp = client.get(&url).send().await?;
    let status = resp.status().as_u16();
    let ttwid = extract_ttwid_from_headers(resp.headers());
    let body = resp.text().await?;
    let parsed = parse_room_id(clean, status, &body)?;
    Ok(ResolvedRoom {
        room_id: parsed.room_id,
        ttwid,
        source: if region == "ID" { "api-id" } else { "api-us" },
    })
}

async fn resolve_via_live_html(
    client: &reqwest::Client,
    clean: &str,
) -> Result<ResolvedRoom, TikTokLiveError> {
    let encoded = pct_encode(clean);
    let url = format!("https://www.tiktok.com/@{encoded}/live");
    let resp = client.get(&url).send().await?;
    let status = resp.status().as_u16();
    if status == 403 || status == 429 {
        return Err(TikTokLiveError::TikTokBlocked(format!("http {status}")));
    }
    let ttwid = extract_ttwid_from_headers(resp.headers());
    let body = resp.text().await?;
    let room_id = parse_sigi_live_html(clean, &body)?;
    Ok(ResolvedRoom {
        room_id,
        ttwid,
        source: "live-html",
    })
}

/// Resolves TikTok room_id quickly using Indonesia-region API first, falling back to
/// the `/@username/live` SIGI_STATE HTML page (which also returns a `ttwid` cookie) and
/// HTTP/1.1 if needed.
async fn resolve_room_fast(
    clean: &str,
    proxy: Option<&str>,
) -> Result<ResolvedRoom, TikTokLiveError> {
    let api_client = build_http_client(proxy, false, true).map_err(TikTokLiveError::invalid)?;
    let html_client = build_http_client(proxy, true, true).map_err(TikTokLiveError::invalid)?;

    let t0 = Instant::now();
    // Primary: Indonesia region API (typically ~100-300ms).
    let primary = resolve_via_api(&api_client, clean, "ID", "id").await;
    match primary {
        Ok(room) => {
            tracing::info!(
                "[tiktok @{clean}] Room {} found via {} in {}ms (ttwid={})",
                room.room_id,
                room.source,
                t0.elapsed().as_millis(),
                room.ttwid.is_some()
            );
            return Ok(room);
        }
        Err(ref e) if matches!(e, TikTokLiveError::UserNotFound(_)) => return primary,
        Err(e) => {
            tracing::warn!(
                "[tiktok @{clean}] Primary api-id failed in {}ms: {e}; trying /live HTML fallback",
                t0.elapsed().as_millis()
            );
            // Only keep trying other paths if not conclusively offline; still double-check /live HTML
            // once in case api-live gave a stale/blocked response.
            let html_res = resolve_via_live_html(&html_client, clean).await;
            match html_res {
                Ok(room) => {
                    tracing::info!(
                        "[tiktok @{clean}] Room {} found via {} in {}ms (ttwid={})",
                        room.room_id,
                        room.source,
                        t0.elapsed().as_millis(),
                        room.ttwid.is_some()
                    );
                    return Ok(room);
                }
                Err(html_err) => {
                    tracing::warn!(
                        "[tiktok @{clean}] /live HTML fallback failed in {}ms: {html_err}",
                        t0.elapsed().as_millis()
                    );
                    if matches!(e, TikTokLiveError::HostNotOnline(_)) {
                        return Err(e);
                    }
                    // Final fallback: US region API over HTTP/1.1.
                    let us_res = resolve_via_api(&html_client, clean, "US", "en").await;
                    match us_res {
                        Ok(room) => {
                            tracing::info!(
                                "[tiktok @{clean}] Room {} found via {} in {}ms (ttwid={})",
                                room.room_id,
                                room.source,
                                t0.elapsed().as_millis(),
                                room.ttwid.is_some()
                            );
                            return Ok(room);
                        }
                        Err(us_err) => {
                            tracing::warn!(
                                "[tiktok @{clean}] Final api-us fallback failed in {}ms: {us_err}",
                                t0.elapsed().as_millis()
                            );
                            return Err(if matches!(us_err, TikTokLiveError::HostNotOnline(_)) {
                                us_err
                            } else {
                                e
                            });
                        }
                    }
                }
            }
        }
    }
}

fn build_browser_nav_headers() -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert(
        "Accept",
        HeaderValue::from_static("text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8"),
    );
    headers.insert("Sec-Fetch-Dest", HeaderValue::from_static("document"));
    headers.insert("Sec-Fetch-Mode", HeaderValue::from_static("navigate"));
    headers.insert("Sec-Fetch-Site", HeaderValue::from_static("none"));
    headers.insert("Upgrade-Insecure-Requests", HeaderValue::from_static("1"));
    headers
}

async fn fetch_ttwid_get(
    client: &reqwest::Client,
    label: &str,
    url: &str,
    clean: &str,
) -> Option<String> {
    let resp = match client
        .get(url)
        .headers(build_browser_nav_headers())
        .timeout(TTWID_TIMEOUT)
        .send()
        .await
    {
        Ok(r) => r,
        Err(e) => {
            tracing::warn!("[tiktok @{clean}] ttwid source {label} failed: {e}");
            return None;
        }
    };
    let status = resp.status();
    if let Some(tok) = extract_ttwid_from_headers(resp.headers()) {
        return Some(tok);
    }
    tracing::warn!(
        "[tiktok @{clean}] ttwid source {label} returned HTTP {status} without ttwid (cookies={})",
        cookie_names_for_log(resp.headers())
    );
    None
}

async fn fetch_ttwid_bytedance_register(
    client: &reqwest::Client,
    clean: &str,
) -> Option<String> {
    let payload = serde_json::json!({
        "region": "union",
        "aid": 1768,
        "needFid": false,
        "service": "www.ixigua.com",
        "migrate_info": { "ticket": "", "source": "node" },
        "cbUrlProtocol": "https",
        "union": true
    });
    let resp = match client
        .post("https://ttwid.bytedance.com/ttwid/union/register/")
        .header("Content-Type", "application/json")
        .json(&payload)
        .timeout(TTWID_TIMEOUT)
        .send()
        .await
    {
        Ok(r) => r,
        Err(e) => {
            tracing::warn!("[tiktok @{clean}] ttwid source bytedance-register failed: {e}");
            return None;
        }
    };
    let status = resp.status();
    if let Some(tok) = extract_ttwid_from_headers(resp.headers()) {
        return Some(tok);
    }
    tracing::warn!(
        "[tiktok @{clean}] ttwid source bytedance-register returned HTTP {status} without ttwid (cookies={})",
        cookie_names_for_log(resp.headers())
    );
    None
}

async fn resolve_ttwid_fast(clean: &str, proxy: Option<&str>) -> Result<String, TikTokLiveError> {
    if let Some(cached) = get_cached_ttwid() {
        tracing::info!("[tiktok @{clean}] ttwid reused from session cache");
        return Ok(cached);
    }

    let t0 = Instant::now();
    let client = build_http_client(proxy, false, false).map_err(TikTokLiveError::invalid)?;
    let encoded = pct_encode(clean);
    let user_live_url = format!("https://www.tiktok.com/@{encoded}/live");

    // 1. Dedicated JSON API first or /live page (both verified HTTP 101 on webcast-ws.tiktok.com).
    let checks: [(&str, &str); 4] = [
        ("tiktok-live", "https://www.tiktok.com/live"),
        ("user-live", user_live_url.as_str()),
        ("tiktok-explore", "https://www.tiktok.com/explore"),
        ("tiktok-home", "https://www.tiktok.com/"),
    ];

    for (idx, (label, url)) in checks.iter().enumerate() {
        if let Some(tok) = fetch_ttwid_get(&client, label, url, clean).await {
            cache_ttwid(&tok);
            tracing::info!(
                "[tiktok @{clean}] ttwid fetched via {label} in {}ms",
                t0.elapsed().as_millis()
            );
            return Ok(tok);
        }
        // Try ByteDance union register JSON API right after /live in case HTML pages strip cookies.
        if idx == 0 {
            if let Some(tok) = fetch_ttwid_bytedance_register(&client, clean).await {
                cache_ttwid(&tok);
                tracing::info!(
                    "[tiktok @{clean}] ttwid fetched via bytedance-register in {}ms",
                    t0.elapsed().as_millis()
                );
                return Ok(tok);
            }
        }
    }

    Err(TikTokLiveError::ttwid(
        "tidak ada cookie ttwid dari semua sumber (tiktok/live, bytedance-register, user-live, explore, home)",
    ))
}

fn build_ws_url(room_id: &str, cdn: &CdnEndpoint) -> String {
    let tz = {
        let detected = piratetok_live_rs::http::ua::system_timezone();
        if detected == "UTC" {
            "Asia/Jakarta".to_string()
        } else {
            detected
        }
    };
    let last_rtt = format!("{:.3}", 40.0 + rand::random::<f64>() * 80.0);
    let heartbeat_ms = HEARTBEAT_INTERVAL.as_millis().to_string();
    let params: &[(&str, &str)] = &[
        ("version_code", "180800"),
        ("device_platform", "web"),
        ("cookie_enabled", "true"),
        ("screen_width", "1920"),
        ("screen_height", "1080"),
        ("browser_language", "id-ID"),
        ("browser_platform", "Win32"),
        ("browser_name", "Mozilla"),
        ("browser_version", "5.0 (Windows NT 10.0; Win64; x64)"),
        ("browser_online", "true"),
        ("tz_name", &tz),
        ("app_name", "tiktok_web"),
        ("sup_ws_ds_opt", "1"),
        ("update_version_code", "2.0.0"),
        ("compress", "gzip"),
        ("webcast_language", "id"),
        ("ws_direct", "1"),
        ("aid", "1988"),
        ("live_id", "12"),
        ("app_language", "id"),
        ("client_enter", "1"),
        ("room_id", room_id),
        ("identity", "audience"),
        ("history_comment_count", "6"),
        ("last_rtt", &last_rtt),
        ("heartbeat_duration", &heartbeat_ms),
        ("resp_content_type", "protobuf"),
        ("did_rule", "3"),
    ];
    let query = params
        .iter()
        .map(|(k, v)| format!("{}={}", pct_encode(k), pct_encode(v)))
        .collect::<Vec<_>>()
        .join("&");
    format!("wss://{}/webcast/im/ws_proxy/ws_reuse_supplement/?{query}", cdn.host())
}

fn friendly_tiktok_error(clean: &str, err: &TikTokLiveError) -> String {
    match err {
        TikTokLiveError::HostNotOnline(_) => {
            format!("Akun @{clean} sedang tidak Live saat ini. Mulai Live terlebih dahulu lalu coba sambungkan lagi.")
        }
        TikTokLiveError::UserNotFound(_) => {
            format!("Akun @{clean} tidak ditemukan di TikTok. Periksa kembali ejaan username.")
        }
        TikTokLiveError::TikTokBlocked(detail) => {
            format!("TikTok membatasi/memblokir permintaan sementara ({detail}). Tunggu sebentar atau cek koneksi/VPN.")
        }
        TikTokLiveError::DeviceBlocked => {
            "Sesi TikTok ditandai (DEVICE_BLOCKED), mengambil token ttwid baru...".to_string()
        }
        TikTokLiveError::Http(e) if e.is_timeout() => {
            "Timeout menghubungi server TikTok. Cek koneksi internet/firewall atau klik Buka Log.".to_string()
        }
        TikTokLiveError::Http(e) if e.is_connect() => {
            format!("Gagal menjangkau server TikTok ({e}). Cek koneksi/DNS/antivirus.")
        }
        other => format!("Gagal terhubung ke @{clean}: {other}"),
    }
}

fn retry_delay_for(attempt: u32) -> Duration {
    let secs = match attempt {
        1 => 1,
        2 => 2,
        3 => 4,
        4 => 6,
        5 => 8,
        6 => 10,
        7 => 15,
        _ => 20,
    };
    Duration::from_secs(secs)
}

async fn set_status_gen(
    ctx: &AppContext,
    gen: Option<u64>,
    status: TikTokStatus,
    username: Option<String>,
    room_id: Option<String>,
    error: Option<String>,
) -> bool {
    if let Some(expected) = gen {
        if ctx.tiktok_gen.load(Ordering::SeqCst) != expected {
            return false;
        }
    }
    let final_room_id = {
        let mut state = ctx.state.write().await;
        if let Some(expected) = gen {
            if ctx.tiktok_gen.load(Ordering::SeqCst) != expected {
                return false;
            }
        }
        state.tiktok_status = status.clone();
        if let Some(ref u) = username {
            state.tiktok_username = Some(u.clone());
        } else if status == TikTokStatus::Disconnected {
            state.tiktok_username = None;
            state.tiktok_room_id = None;
            state.clear_simulated_likers();
            state.recent_liker = None;
            state.last_tiktok_total_likes = 0;
        }
        if let Some(rid) = room_id {
            state.tiktok_room_id = Some(rid);
        }
        state.tiktok_error = error.clone();
        state.tiktok_room_id.clone()
    };
    let is_connected = status == TikTokStatus::Connected;
    let should_save = {
        let mut rep = ctx.reports.write().await;
        let was_tracking = rep.is_live_tracking();
        rep.set_live_tracking(is_connected, std::time::Instant::now());
        if was_tracking && !is_connected {
            rep.save_to_dir(&ctx.data_dir);
            Some(rep.summary())
        } else if !was_tracking && is_connected {
            Some(rep.summary())
        } else {
            None
        }
    };
    ctx.broadcast(WsMessage::TikTokStatus {
        status,
        username,
        room_id: final_room_id,
        error,
    });
    if let Some(summary) = should_save {
        ctx.broadcast(WsMessage::Reports(summary));
    }
    true
}

pub async fn disconnect(ctx: &AppContext) {
    // Bump generation FIRST so any in-flight task immediately stops mutating state.
    ctx.tiktok_gen.fetch_add(1, Ordering::SeqCst);

    let tx = {
        let mut guard = ctx.tiktok_stop_tx.write().await;
        guard.take()
    };
    if let Some(tx) = tx {
        let _ = tx.send(true);
    }

    let handle = {
        let mut guard = ctx.tiktok_task.write().await;
        guard.take()
    };
    if let Some(h) = handle {
        h.abort();
    }

    set_status_gen(ctx, None, TikTokStatus::Disconnected, None, None, None).await;
    let (total, goal, viewers, top_likers) = {
        let cfg = ctx.config.read().await;
        let s = ctx.state.read().await;
        (s.like_count, cfg.likes.goal, s.viewer_count, s.top_likers.clone())
    };
    ctx.broadcast(WsMessage::Likes {
        total,
        delta: 0,
        goal,
        recent_liker: None,
        top_likers,
        viewer_count: viewers,
    });
}

pub async fn connect(ctx: AppContext, raw_username: String) -> Result<(), String> {
    let clean = raw_username.trim().trim_start_matches('@').to_string();
    if clean.is_empty() {
        return Err("Username TikTok tidak boleh kosong".to_string());
    }
    if clean.len() > 64 || clean.contains(char::is_whitespace) || clean.contains('/') {
        return Err("Format username TikTok tidak valid".to_string());
    }

    // Stop and abort any previous connection before starting a new generation.
    disconnect(&ctx).await;

    let my_gen = ctx.tiktok_gen.fetch_add(1, Ordering::SeqCst) + 1;
    let (stop_tx, mut stop_rx) = watch::channel(false);
    {
        let mut guard = ctx.tiktok_stop_tx.write().await;
        *guard = Some(stop_tx);
    }

    let (cfg_snapshot, proxy) = {
        let mut cfg = ctx.config.write().await;
        cfg.tiktok.username = clean.clone();
        let proxy = cfg.tiktok.proxy.clone().filter(|p| !p.trim().is_empty());
        (cfg.clone(), proxy)
    };
    // Save config outside the write lock to avoid blocking async readers on slow disk/AV scans.
    let _ = cfg_snapshot.save_to_dir(&ctx.data_dir);

    set_status_gen(
        &ctx,
        Some(my_gen),
        TikTokStatus::Connecting,
        Some(clean.clone()),
        None,
        None,
    )
    .await;

    let task_ctx = ctx.clone();
    let task_clean = clean.clone();
    let handle = tokio::spawn(async move {
        let start_all = Instant::now();
        tracing::info!("[tiktok @{task_clean}] Connect started (gen={my_gen}, proxy={})", proxy.is_some());

        // Step 1: Start ttwid lookup in parallel, but abort immediately if room lookup fails
        // or already includes a ttwid cookie (keeps offline/error feedback instant).
        let ttwid_clean = task_clean.clone();
        let ttwid_proxy = proxy.clone();
        let mut ttwid_handle = tokio::spawn(async move {
            resolve_ttwid_fast(&ttwid_clean, ttwid_proxy.as_deref()).await
        });

        let room_res = tokio::select! {
            _ = stop_rx.changed() => {
                ttwid_handle.abort();
                tracing::info!("[tiktok @{task_clean}] Cancelled during room lookup (gen={my_gen})");
                return;
            }
            r = resolve_room_fast(&task_clean, proxy.as_deref()) => r,
        };

        let room = match room_res {
            Ok(r) => r,
            Err(e) => {
                ttwid_handle.abort();
                let msg = friendly_tiktok_error(&task_clean, &e);
                tracing::warn!(
                    "[tiktok @{task_clean}] Room lookup failed after {}ms: {e}",
                    start_all.elapsed().as_millis()
                );
                let _ = set_status_gen(
                    &task_ctx,
                    Some(my_gen),
                    TikTokStatus::Error,
                    Some(task_clean.clone()),
                    None,
                    Some(msg),
                )
                .await;
                return;
            }
        };

        let room_id = room.room_id.clone();
        let mut current_ttwid = if let Some(tok) = room.ttwid.clone() {
            ttwid_handle.abort();
            cache_ttwid(&tok);
            Some(tok)
        } else {
            tokio::select! {
                _ = stop_rx.changed() => {
                    ttwid_handle.abort();
                    return;
                }
                res = &mut ttwid_handle => res.ok().and_then(Result::ok),
            }
        };

        let _ = set_status_gen(
            &task_ctx,
            Some(my_gen),
            TikTokStatus::Connecting,
            Some(task_clean.clone()),
            Some(room_id.clone()),
            None,
        )
        .await;

        let cdns = [CdnEndpoint::Global, CdnEndpoint::Eu, CdnEndpoint::Us];
        let mut attempt: u32 = 0;

        loop {
            if *stop_rx.borrow() || task_ctx.tiktok_gen.load(Ordering::SeqCst) != my_gen {
                return;
            }

            // Ensure we have a ttwid token before opening WebSocket.
            let ttwid = match current_ttwid.take() {
                Some(tok) => tok,
                None => {
                    let fetched = tokio::select! {
                        _ = stop_rx.changed() => return,
                        r = resolve_ttwid_fast(&task_clean, proxy.as_deref()) => r,
                    };
                    match fetched {
                        Ok(tok) => tok,
                        Err(e) => {
                            attempt += 1;
                            let detail = friendly_tiktok_error(&task_clean, &e);
                            if attempt > MAX_RETRIES {
                                let _ = set_status_gen(
                                    &task_ctx,
                                    Some(my_gen),
                                    TikTokStatus::Error,
                                    Some(task_clean.clone()),
                                    Some(room_id.clone()),
                                    Some(format!("Gagal mendapatkan token TikTok (ttwid): {detail}")),
                                )
                                .await;
                                return;
                            }
                            let delay = retry_delay_for(attempt);
                            let _ = set_status_gen(
                                &task_ctx,
                                Some(my_gen),
                                TikTokStatus::Reconnecting,
                                Some(task_clean.clone()),
                                Some(room_id.clone()),
                                Some(format!(
                                    "Menyambung ulang ({attempt}/{MAX_RETRIES}) dalam {}d — token ttwid gagal",
                                    delay.as_secs()
                                )),
                            )
                            .await;
                            tokio::select! {
                                _ = stop_rx.changed() => return,
                                _ = tokio::time::sleep(delay) => continue,
                            }
                        }
                    }
                }
            };

            let cdn = &cdns[(attempt as usize) % cdns.len()];
            let ws_host = cdn.host().to_string();
            let ws_url = build_ws_url(&room_id, cdn);
            let ws_cookie = format!("ttwid={ttwid}");
            let ws_proxy = proxy.clone();
            let ws_room_id = room_id.clone();

            // Quick TCP reachability check when not using proxy so blocked ports fail in <4s.
            if ws_proxy.is_none() {
                let tcp_start = Instant::now();
                let tcp_res = tokio::select! {
                    _ = stop_rx.changed() => return,
                    r = tokio::time::timeout(
                        Duration::from_secs(4),
                        tokio::net::TcpStream::connect((ws_host.as_str(), 443)),
                    ) => r,
                };
                match tcp_res {
                    Ok(Ok(_)) => {
                        tracing::info!(
                            "[tiktok @{task_clean}] TCP {ws_host}:443 reachable in {}ms",
                            tcp_start.elapsed().as_millis()
                        );
                    }
                    other => {
                        attempt += 1;
                        let reason = match other {
                            Ok(Err(e)) => format!("Koneksi ke {ws_host}:443 ditolak ({e})"),
                            Err(_) => format!("Timeout menjangkau {ws_host}:443"),
                            _ => "Gagal membuka koneksi".to_string(),
                        };
                        tracing::warn!("[tiktok @{task_clean}] {reason}");
                        if attempt > MAX_RETRIES {
                            let _ = set_status_gen(
                                &task_ctx,
                                Some(my_gen),
                                TikTokStatus::Error,
                                Some(task_clean.clone()),
                                Some(room_id.clone()),
                                Some(format!("{reason}. Cek firewall/ISP/VPN.")),
                            )
                            .await;
                            return;
                        }
                        current_ttwid = Some(ttwid);
                        let delay = retry_delay_for(attempt);
                        let _ = set_status_gen(
                            &task_ctx,
                            Some(my_gen),
                            TikTokStatus::Reconnecting,
                            Some(task_clean.clone()),
                            Some(room_id.clone()),
                            Some(format!(
                                "Menyambung ulang ({attempt}/{MAX_RETRIES}) dalam {}d — {reason}",
                                delay.as_secs()
                            )),
                        )
                        .await;
                        tokio::select! {
                            _ = stop_rx.changed() => return,
                            _ = tokio::time::sleep(delay) => continue,
                        }
                    }
                }
            }

            let (ev_tx, mut ev_rx) = mpsc::channel::<TikTokLiveEvent>(256);
            let session_started = Instant::now();
            tracing::info!(
                "[tiktok @{task_clean}] Opening WebSocket to {ws_host} (room={room_id}, attempt={})",
                attempt + 1
            );

            let mut ws_task = tokio::spawn(async move {
                let session = WsSession {
                    url: &ws_url,
                    cookies: &ws_cookie,
                    user_agent: DESKTOP_CHROME_UA,
                    room_id: &ws_room_id,
                    heartbeat_interval: HEARTBEAT_INTERVAL,
                    stale_timeout: STALE_TIMEOUT,
                    proxy: ws_proxy.as_deref(),
                    accept_language: "id-ID,id;q=0.9,en-US;q=0.8",
                };
                run_websocket(&session, ev_tx).await
            });

            let mut connected_confirmed = false;
            let mut ws_exit: Option<Result<(), TikTokLiveError>> = None;
            let confirm_timer = tokio::time::sleep(Duration::from_millis(2500));
            tokio::pin!(confirm_timer);

            loop {
                tokio::select! {
                    _ = stop_rx.changed() => {
                        ws_task.abort();
                        return;
                    }
                    () = &mut confirm_timer, if !connected_confirmed => {
                        connected_confirmed = true;
                        mark_connected(&task_ctx, my_gen, &task_clean, &room_id, start_all.elapsed().as_millis()).await;
                    }
                    ev = ev_rx.recv() => {
                        let Some(event) = ev else {
                            break;
                        };
                        if !connected_confirmed {
                            connected_confirmed = true;
                            mark_connected(&task_ctx, my_gen, &task_clean, &room_id, start_all.elapsed().as_millis()).await;
                        }
                        if matches!(event, TikTokLiveEvent::LiveEnded(_)) {
                            ws_task.abort();
                            let _ = set_status_gen(
                                &task_ctx,
                                Some(my_gen),
                                TikTokStatus::Disconnected,
                                Some(task_clean.clone()),
                                Some(room_id.clone()),
                                Some("Live stream telah berakhir".to_string()),
                            )
                            .await;
                            tracing::info!("[tiktok @{task_clean}] Live ended cleanly");
                            return;
                        }
                        handle_tiktok_event(&task_ctx, &task_clean, event).await;
                    }
                    join_res = &mut ws_task => {
                        ws_exit = Some(match join_res {
                            Ok(inner) => inner,
                            Err(e) => Err(TikTokLiveError::invalid(format!("ws task aborted: {e}"))),
                        });
                        break;
                    }
                }
            }

            if *stop_rx.borrow() || task_ctx.tiktok_gen.load(Ordering::SeqCst) != my_gen {
                ws_task.abort();
                return;
            }

            let lived = session_started.elapsed();
            if lived >= Duration::from_secs(30) {
                attempt = 0;
            }
            attempt += 1;

            let was_clean_close = matches!(ws_exit, Some(Ok(())));
            let err_msg = match ws_exit {
                Some(Ok(())) => "Koneksi WebSocket ditutup oleh server TikTok".to_string(),
                Some(Err(TikTokLiveError::DeviceBlocked)) => {
                    clear_cached_ttwid();
                    tracing::warn!("[tiktok @{task_clean}] DEVICE_BLOCKED — rotating ttwid & CDN");
                    "Sesi ditandai TikTok (DEVICE_BLOCKED), mengambil token baru".to_string()
                }
                Some(Err(e)) => {
                    if lived < Duration::from_secs(30) {
                        clear_cached_ttwid();
                    }
                    tracing::warn!(
                        "[tiktok @{task_clean}] WebSocket error after {}s on {ws_host}: {e}",
                        lived.as_secs()
                    );
                    friendly_tiktok_error(&task_clean, &e)
                }
                None => "Stream WebSocket berhenti".to_string(),
            };

            if attempt > MAX_RETRIES {
                let _ = set_status_gen(
                    &task_ctx,
                    Some(my_gen),
                    TikTokStatus::Error,
                    Some(task_clean.clone()),
                    Some(room_id.clone()),
                    Some(format!("{err_msg} (batas percobaan {MAX_RETRIES}x tercapai)")),
                )
                .await;
                return;
            }

            // Rotate to fresh ttwid on next attempt if previous session died fast or was blocked.
            if lived >= Duration::from_secs(30) && was_clean_close {
                current_ttwid = Some(ttwid);
            }

            let delay = retry_delay_for(attempt);
            let _ = set_status_gen(
                &task_ctx,
                Some(my_gen),
                TikTokStatus::Reconnecting,
                Some(task_clean.clone()),
                Some(room_id.clone()),
                Some(format!(
                    "Menyambung ulang ({attempt}/{MAX_RETRIES}) dalam {}d — {err_msg}",
                    delay.as_secs()
                )),
            )
            .await;

            tokio::select! {
                _ = stop_rx.changed() => return,
                _ = tokio::time::sleep(delay) => {}
            }
        }
    });

    {
        let mut guard = ctx.tiktok_task.write().await;
        *guard = Some(handle);
    }

    Ok(())
}

async fn mark_connected(
    ctx: &AppContext,
    gen: u64,
    clean: &str,
    room_id: &str,
    elapsed_ms: u128,
) {
    let ok = set_status_gen(
        ctx,
        Some(gen),
        TikTokStatus::Connected,
        Some(clean.to_string()),
        Some(room_id.to_string()),
        None,
    )
    .await;
    if !ok {
        return;
    }
    tracing::info!(
        "[tiktok @{clean}] Connected live (room_id={room_id}, elapsed={elapsed_ms}ms)"
    );
    let (total, goal, viewers, top_likers) = {
        let cfg = ctx.config.read().await;
        let mut state = ctx.state.write().await;
        state.clear_simulated_likers();
        let entry = state.push_log(
            "system",
            format!("@{clean}"),
            format!("Connected to TikTok LIVE (room {room_id})"),
            false,
        );
        ctx.broadcast(WsMessage::EventLog(entry));
        (
            state.like_count,
            cfg.likes.goal,
            state.viewer_count,
            state.top_likers.clone(),
        )
    };
    ctx.broadcast(WsMessage::Likes {
        total,
        delta: 0,
        goal,
        recent_liker: None,
        top_likers,
        viewer_count: viewers,
    });
}

fn extract_user_roles(user: &Option<UserIdentity>) -> crate::music::ViewerRoles {
    let mut roles = crate::music::ViewerRoles::default();
    if let Some(ref u) = user {
        if let Some(ref fi) = u.follow_info {
            if fi.follow_status >= 1 {
                roles.is_follower = true;
            }
            if fi.follow_status == 2 {
                roles.is_friend = true;
            }
        }
        if let Some(ref si) = u.subscribe_info {
            if si.is_subscribe {
                roles.is_subscriber = true;
            }
        }
        if let Some(ref fc) = u.fans_club {
            if fc.data.as_ref().is_some_and(|d| d.user_fans_club_status >= 1) {
                roles.is_subscriber = true;
            }
        }
        if let Some(ref ua) = u.user_attr {
            if ua.is_admin || ua.is_super_admin {
                roles.is_moderator = true;
            }
        }
    }
    roles
}

async fn handle_tiktok_event(ctx: &AppContext, _clean: &str, event: TikTokLiveEvent) {
    match event {
        TikTokLiveEvent::Like(msg) => {
            let (user, avatar) = extract_user(&msg.user);
            let roles = extract_user_roles(&msg.user);
            let delta = (msg.like_count.max(1)) as u64;
            let auth_total = if msg.total_like_count > 0 {
                Some(msg.total_like_count as u64)
            } else {
                None
            };
            ctx.handle_like_with_meta(delta, auth_total, Some(user), avatar, roles, false)
                .await;
        }
        TikTokLiveEvent::Join(msg) => {
            let (user, avatar) = extract_user(&msg.user);
            let roles = extract_user_roles(&msg.user);
            ctx.handle_social_event_with_roles(AlertKind::Join, user, None, 1, 0, 0, avatar, roles, false)
                .await;
        }
        TikTokLiveEvent::Follow(msg) => {
            let (user, avatar) = extract_user(&msg.user);
            let roles = extract_user_roles(&msg.user);
            ctx.handle_social_event_with_roles(AlertKind::Follow, user, None, 1, 0, 0, avatar, roles, false)
                .await;
        }
        TikTokLiveEvent::Share(msg) => {
            let (user, avatar) = extract_user(&msg.user);
            let roles = extract_user_roles(&msg.user);
            ctx.handle_social_event_with_roles(AlertKind::Share, user, None, 1, 0, 0, avatar, roles, false)
                .await;
        }
        TikTokLiveEvent::Gift(msg) => {
            // For streakable gifts, wait until streak ends (`repeat_end == 1`) so we don't spam alerts.
            let is_combo = msg.gift_details.as_ref().is_some_and(|g| g.combo);
            if is_combo && msg.repeat_end == 0 {
                return;
            }
            let (user, avatar) = extract_user(&msg.user);
            let roles = extract_user_roles(&msg.user);
            let gift_name = msg
                .gift_details
                .as_ref()
                .map(|g| g.gift_name.clone())
                .filter(|n| !n.is_empty())
                .unwrap_or_else(|| "Gift".to_string());
            let count = (msg.repeat_count.max(1)) as u64;
            let unit_diamonds = msg
                .gift_details
                .as_ref()
                .map(|g| g.diamond_count.max(0) as u64)
                .unwrap_or(0);
            let total_diamonds = unit_diamonds.saturating_mul(count);
            ctx.handle_social_event_with_roles(
                AlertKind::Gift,
                user,
                Some(gift_name),
                count,
                total_diamonds,
                0,
                avatar,
                roles,
                false,
            )
            .await;
        }
        TikTokLiveEvent::Chat(msg) => {
            let (user, avatar) = extract_user(&msg.user);
            let mut roles = extract_user_roles(&msg.user);
            if let Some(ref ui) = msg.user_identity {
                roles.is_follower |= ui.is_follower_of_anchor;
                roles.is_friend |= ui.is_mutual_following_with_anchor;
                roles.is_subscriber |= ui.is_subscriber_of_anchor;
                roles.is_moderator |= ui.is_moderator_of_anchor;
                roles.is_anchor |= ui.is_anchor;
            }
            ctx.handle_chat_with_roles(user, msg.comment, avatar, roles, false)
                .await;
        }
        TikTokLiveEvent::SubNotify(_) | TikTokLiveEvent::SubscriptionNotify(_) => {
            // Subscription alerts hidden/paused per user preference (focus on TikTok core events)
        }
        TikTokLiveEvent::RoomUserSeq(msg) => {
            let viewers = msg.viewer_count.max(0) as u64;
            let (total, goal, recent_liker, top_likers) = {
                let cfg = ctx.config.read().await;
                let mut state = ctx.state.write().await;
                state.viewer_count = viewers;
                (
                    state.like_count,
                    cfg.likes.goal,
                    state.recent_liker.clone(),
                    state.top_likers.clone(),
                )
            };
            ctx.broadcast(WsMessage::Likes {
                total,
                delta: 0,
                goal,
                recent_liker,
                top_likers,
                viewer_count: viewers,
            });
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sigi_state_live_room() {
        let html = r#"<html><head></head><body><script id="SIGI_STATE" type="application/json">{"LiveRoom":{"liveRoomUserInfo":{"user":{"id":"123","uniqueId":".forminge","roomId":"7724045179216890644","status":2},"liveRoom":{"status":2,"title":"Valorant"}}}}</script></body></html>"#;
        let rid = parse_sigi_live_html(".forminge", html).unwrap();
        assert_eq!(rid, "7724045179216890644");
    }

    #[test]
    fn rejects_offline_sigi_state() {
        let html = r#"<script id="SIGI_STATE" type="application/json">{"LiveRoom":{"liveRoomUserInfo":{"user":{"roomId":"123","status":4},"liveRoom":{"status":4}}}}</script>"#;
        let err = parse_sigi_live_html("offline_user", html).unwrap_err();
        assert!(matches!(err, TikTokLiveError::HostNotOnline(_)));
    }

    #[test]
    fn extracts_ttwid_cookie() {
        let mut headers = HeaderMap::new();
        headers.append(
            "set-cookie",
            HeaderValue::from_static("other=1; Path=/"),
        );
        headers.append(
            "set-cookie",
            HeaderValue::from_static(" TTWID=abc123%7Cxyz; Domain=.tiktok.com; Path=/; HttpOnly"),
        );
        assert_eq!(
            extract_ttwid_from_headers(&headers).as_deref(),
            Some("abc123%7Cxyz")
        );
        assert_eq!(cookie_names_for_log(&headers), "other,TTWID");
    }

    #[test]
    fn formats_friendly_indonesian_errors() {
        let msg = friendly_tiktok_error(".forminge", &TikTokLiveError::HostNotOnline("status=4".into()));
        assert!(msg.contains("tidak Live"));
        let msg2 = friendly_tiktok_error(".forminge", &TikTokLiveError::UserNotFound(".forminge".into()));
        assert!(msg2.contains("tidak ditemukan"));
    }
}
