use crate::music::{MusicTrack, ViewerRoles};
use crate::music_resolver::resolve_request_query;
use crate::state::{AppContext, WsMessage};
use chrono::Utc;
use futures_util::{SinkExt, StreamExt};
use serde::Deserialize;
use std::collections::HashMap;
use std::time::Duration;
use tokio::sync::{mpsc, watch};
use tokio_tungstenite::tungstenite::Message;

#[derive(Debug, Clone)]
pub enum AeriCommand {
    Toggle,
    Next,
    Prev,
    SetVolume(f32),
    Like,
    Dislike,
    Shuffle,
    Repeat,
    Jump { index: usize, id: Option<String> },
    Seek(f64),
    Enqueue { id: String, next: bool },
    Remove { index: usize, id: Option<String> },
    Move { from: usize, to: usize, id: Option<String> },
}

pub fn command_to_json(cmd: &AeriCommand) -> String {
    match cmd {
        AeriCommand::Toggle => serde_json::json!({ "cmd": "toggle" }).to_string(),
        AeriCommand::Next => serde_json::json!({ "cmd": "next" }).to_string(),
        AeriCommand::Prev => serde_json::json!({ "cmd": "prev" }).to_string(),
        AeriCommand::SetVolume(v) => {
            serde_json::json!({ "cmd": "set_volume", "value": v.clamp(0.0, 1.0) }).to_string()
        }
        AeriCommand::Like => serde_json::json!({ "cmd": "like" }).to_string(),
        AeriCommand::Dislike => serde_json::json!({ "cmd": "dislike" }).to_string(),
        AeriCommand::Shuffle => serde_json::json!({ "cmd": "shuffle" }).to_string(),
        AeriCommand::Repeat => serde_json::json!({ "cmd": "repeat" }).to_string(),
        AeriCommand::Jump { index, id } => {
            let mut obj = serde_json::json!({ "cmd": "jump", "value": index });
            if let Some(vid) = id {
                obj["id"] = serde_json::Value::String(vid.clone());
            }
            obj.to_string()
        }
        AeriCommand::Seek(secs) => {
            serde_json::json!({ "cmd": "seek", "value": secs.max(0.0) }).to_string()
        }
        AeriCommand::Enqueue { id, next } => {
            serde_json::json!({ "cmd": "enqueue", "value": id, "next": next }).to_string()
        }
        AeriCommand::Remove { index, id } => {
            let mut obj = serde_json::json!({ "cmd": "remove", "value": index });
            if let Some(vid) = id {
                obj["id"] = serde_json::Value::String(vid.clone());
            }
            obj.to_string()
        }
        AeriCommand::Move { from, to, id } => {
            let mut obj = serde_json::json!({ "cmd": "move", "value": from, "to": to });
            if let Some(vid) = id {
                obj["id"] = serde_json::Value::String(vid.clone());
            }
            obj.to_string()
        }
    }
}

/// Normalizes Aeri WebSocket URL. Aeri binds `127.0.0.1:26540` (IPv4 only), so
/// `localhost` is rewritten to `127.0.0.1` to prevent IPv6 resolution failures.
pub fn normalize_aeri_ws_url(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return crate::music::DEFAULT_AERI_WS_URL.to_string();
    }
    let with_scheme = if trimmed.starts_with("ws://") || trimmed.starts_with("wss://") {
        trimmed.to_string()
    } else if let Some(rest) = trimmed.strip_prefix("http://") {
        format!("ws://{rest}")
    } else if let Some(rest) = trimmed.strip_prefix("https://") {
        format!("wss://{rest}")
    } else {
        format!("ws://{trimmed}")
    };
    with_scheme
        .replace("://localhost:", "://127.0.0.1:")
        .replace("://localhost/", "://127.0.0.1/")
}

#[derive(Debug, Clone, Deserialize)]
pub struct AeriQueueItem {
    pub index: usize,
    pub id: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub artist: String,
    pub cover_url: Option<String>,
    pub duration: Option<u32>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AeriSnapshot {
    pub id: Option<String>,
    pub index: Option<usize>,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub artist: String,
    pub album: Option<String>,
    pub cover_url: Option<String>,
    #[serde(default)]
    pub playing: bool,
    #[serde(default)]
    pub liked: bool,
    #[serde(default)]
    pub disliked: bool,
    #[serde(default = "default_repeat")]
    pub repeat: String,
    #[serde(default)]
    pub shuffle: bool,
    #[serde(default = "default_volume")]
    pub volume: f32,
    #[serde(default)]
    pub position: u64,
    #[serde(default)]
    pub duration: u64,
    #[serde(default)]
    pub up_next: Vec<AeriQueueItem>,
}

fn default_repeat() -> String {
    "off".to_string()
}

fn default_volume() -> f32 {
    1.0
}

async fn apply_snapshot(ctx: &AppContext, snap: AeriSnapshot, url: &str) {
    let prev_cur_id = {
        let s = ctx.state.read().await;
        s.music.current.as_ref().map(|t| t.id.clone())
    };
    if let Some(old_id) = prev_cur_id {
        if snap.id.as_deref() != Some(old_id.as_str()) {
            ctx.music_tracker.write().await.remove_requester_for(&old_id);
        }
    }

    let mut occ: HashMap<String, usize> = HashMap::new();
    let tracker = ctx.music_tracker.read().await;
    let total_requests = tracker.total_requests;
    let gift_users = tracker.gift_credit_users_count();

    let current = snap.id.as_ref().and_then(|vid| {
        if vid.trim().is_empty() && snap.title.trim().is_empty() {
            return None;
        }
        let meta = tracker.lookup_requester(vid, 0);
        *occ.entry(vid.clone()).or_insert(0) += 1;
        Some(MusicTrack {
            id: vid.clone(),
            index: snap.index,
            title: snap.title.clone(),
            artist: snap.artist.clone(),
            album: snap.album.clone(),
            cover_url: snap.cover_url.clone(),
            duration_secs: snap.duration,
            requested_by: meta.map(|m| m.user.clone()),
            requester_role: meta.map(|m| m.role.clone()),
            from_gift: meta.is_some_and(|m| m.from_gift),
        })
    });

    let up_next: Vec<MusicTrack> = snap
        .up_next
        .into_iter()
        .take(50)
        .map(|q| {
            let entry_occ = occ.entry(q.id.clone()).or_insert(0);
            let meta = tracker.lookup_requester(&q.id, *entry_occ);
            *entry_occ += 1;
            MusicTrack {
                id: q.id,
                index: Some(q.index),
                title: q.title,
                artist: q.artist,
                album: None,
                cover_url: q.cover_url,
                duration_secs: q.duration.unwrap_or(0) as u64,
                requested_by: meta.map(|m| m.user.clone()),
                requester_role: meta.map(|m| m.role.clone()),
                from_gift: meta.is_some_and(|m| m.from_gift),
            }
        })
        .collect();
    drop(tracker);

    let maybe_broadcast = {
        let mut s = ctx.state.write().await;
        let m = &mut s.music;
        let prev_pos = m.position_secs;
        let prev_dur = m.duration_secs;
        let prev_playing = m.playing;
        let prev_liked = m.liked;
        let prev_disliked = m.disliked;
        let prev_repeat = m.repeat.clone();
        let prev_shuffle = m.shuffle;
        let prev_vol = m.volume;
        let prev_connected = m.aeri_connected;
        let prev_cur = m.current.clone();
        let prev_next = m.up_next.clone();

        m.aeri_connected = true;
        m.aeri_status = "connected".to_string();
        m.aeri_error = None;
        m.aeri_url = url.to_string();
        m.playing = snap.playing;
        m.liked = snap.liked;
        m.disliked = snap.disliked;
        m.repeat = snap.repeat;
        m.shuffle = snap.shuffle;
        m.volume = snap.volume;
        m.position_secs = snap.position;
        m.duration_secs = snap.duration;
        m.current = current;
        m.up_next = up_next;
        m.total_requests = total_requests;
        m.gift_credit_users = gift_users;

        let changed = !prev_connected
            || prev_pos != m.position_secs
            || prev_dur != m.duration_secs
            || prev_playing != m.playing
            || prev_liked != m.liked
            || prev_disliked != m.disliked
            || prev_repeat != m.repeat
            || prev_shuffle != m.shuffle
            || (prev_vol - m.volume).abs() > 0.01
            || prev_cur != m.current
            || prev_next != m.up_next;

        if changed {
            m.updated_at = Some(Utc::now());
            Some(m.clone())
        } else {
            None
        }
    };

    if let Some(music_state) = maybe_broadcast {
        ctx.broadcast(WsMessage::Music(music_state));
    }
}

async fn set_aeri_status(
    ctx: &AppContext,
    connected: bool,
    status: &str,
    error: Option<String>,
    url: &str,
) {
    let maybe_state = {
        let mut s = ctx.state.write().await;
        let m = &mut s.music;
        if m.aeri_connected == connected
            && m.aeri_status == status
            && m.aeri_error == error
            && m.aeri_url == url
        {
            None
        } else {
            m.aeri_connected = connected;
            m.aeri_status = status.to_string();
            m.aeri_error = error;
            m.aeri_url = url.to_string();
            if !connected {
                m.playing = false;
            }
            m.updated_at = Some(Utc::now());
            Some(m.clone())
        }
    };
    if let Some(music_state) = maybe_state {
        ctx.broadcast(WsMessage::Music(music_state));
    }
}

pub async fn set_music_feedback(ctx: &AppContext, message: impl Into<String>, is_err: bool) {
    let text = message.into();
    let music_state = {
        let mut s = ctx.state.write().await;
        let tracker_opt = ctx.music_tracker.try_read().ok();
        if let Some(t) = tracker_opt {
            s.music.total_requests = t.total_requests;
            s.music.gift_credit_users = t.gift_credit_users_count();
        }
        s.music.last_feedback = Some(text);
        s.music.last_feedback_err = is_err;
        s.music.updated_at = Some(Utc::now());
        s.music.clone()
    };
    ctx.broadcast(WsMessage::Music(music_state));
}

/// Background worker syncing with Aeri over local WebSocket (`ws://127.0.0.1:26540`).
/// Sleeps completely at 0% CPU when disabled, and uses exponential backoff when Aeri is closed.
pub fn spawn_aeri_client(
    ctx: AppContext,
    mut cmd_rx: mpsc::Receiver<AeriCommand>,
    mut reload_rx: watch::Receiver<u64>,
) {
    tokio::spawn(async move {
        let mut backoff_secs = 2u64;
        loop {
            let (enabled, url) = {
                let cfg = ctx.config.read().await;
                (cfg.music.enabled, normalize_aeri_ws_url(&cfg.music.aeri_ws_url))
            };

            if !enabled {
                set_aeri_status(&ctx, false, "disabled", None, &url).await;
                // Drain stale commands without waking sockets while disabled.
                loop {
                    tokio::select! {
                        r = reload_rx.changed() => {
                            if r.is_err() { return; }
                            backoff_secs = 2;
                            break;
                        }
                        cmd = cmd_rx.recv() => {
                            if cmd.is_none() { return; }
                            set_music_feedback(&ctx, "Integrasi Aeri sedang nonaktif. Aktifkan dulu di halaman Musik.", true).await;
                        }
                    }
                }
                continue;
            }

            set_aeri_status(&ctx, false, "connecting", None, &url).await;
            let connect_res = tokio::select! {
                r = reload_rx.changed() => {
                    if r.is_err() { return; }
                    backoff_secs = 2;
                    continue;
                }
                res = tokio::time::timeout(
                    Duration::from_secs(4),
                    tokio_tungstenite::connect_async(&url),
                ) => res,
            };

            let ws_stream = match connect_res {
                Ok(Ok((ws, _))) => {
                    tracing::info!("[aeri] Connected to {url}");
                    backoff_secs = 2;
                    ws
                }
                Ok(Err(e)) => {
                    let msg = format!("Aeri belum terjangkau di {url} ({e})");
                    tracing::debug!("[aeri] {msg}");
                    set_aeri_status(&ctx, false, "error", Some(msg), &url).await;
                    let delay = Duration::from_secs(backoff_secs);
                    backoff_secs = (backoff_secs * 2).min(15);
                    tokio::select! {
                        r = reload_rx.changed() => { if r.is_err() { return; } backoff_secs = 2; }
                        cmd = cmd_rx.recv() => {
                            if cmd.is_none() { return; }
                            set_music_feedback(&ctx, "Aeri belum terhubung — pastikan Aeri terbuka & Remote Control aktif.", true).await;
                        }
                        _ = tokio::time::sleep(delay) => {}
                    }
                    continue;
                }
                Err(_) => {
                    let msg = format!("Timeout koneksi ke Aeri ({url})");
                    set_aeri_status(&ctx, false, "error", Some(msg), &url).await;
                    let delay = Duration::from_secs(backoff_secs);
                    backoff_secs = (backoff_secs * 2).min(15);
                    tokio::select! {
                        r = reload_rx.changed() => { if r.is_err() { return; } backoff_secs = 2; }
                        _ = tokio::time::sleep(delay) => {}
                    }
                    continue;
                }
            };

            let (mut write, mut read) = ws_stream.split();
            loop {
                tokio::select! {
                    r = reload_rx.changed() => {
                        if r.is_err() { return; }
                        let _ = write.close().await;
                        backoff_secs = 2;
                        break;
                    }
                    cmd_opt = cmd_rx.recv() => {
                        let Some(cmd) = cmd_opt else { return; };
                        let payload = command_to_json(&cmd);
                        if let Err(e) = write.send(Message::Text(payload.into())).await {
                            tracing::warn!("[aeri] Failed sending command: {e}");
                            set_music_feedback(&ctx, "Gagal mengirim perintah ke Aeri (koneksi terputus).", true).await;
                            break;
                        }
                    }
                    frame = read.next() => {
                        match frame {
                            Some(Ok(Message::Text(txt))) => {
                                if let Ok(snap) = serde_json::from_str::<AeriSnapshot>(&txt) {
                                    apply_snapshot(&ctx, snap, &url).await;
                                }
                            }
                            Some(Ok(Message::Ping(data))) => {
                                let _ = write.send(Message::Pong(data)).await;
                            }
                            Some(Ok(Message::Close(_))) | None => {
                                tracing::info!("[aeri] Connection closed");
                                set_aeri_status(&ctx, false, "connecting", Some("Koneksi Aeri terputus, mencoba ulang...".to_string()), &url).await;
                                break;
                            }
                            Some(Ok(_)) => {}
                            Some(Err(e)) => {
                                tracing::warn!("[aeri] Read error: {e}");
                                set_aeri_status(&ctx, false, "error", Some(format!("Koneksi Aeri error: {e}")), &url).await;
                                break;
                            }
                        }
                    }
                }
            }
        }
    });
}

pub async fn handle_song_request(
    ctx: &AppContext,
    user: &str,
    roles: &ViewerRoles,
    query: &str,
    simulated: bool,
    bypass_permissions: bool,
) -> Result<String, String> {
    let cfg = ctx.config.read().await.music.clone();
    if !cfg.enabled && !bypass_permissions {
        return Err("Fitur request lagu sedang nonaktif.".to_string());
    }

    let (aeri_connected, current_id, queue_len, duplicate_exists) = {
        let s = ctx.state.read().await;
        let q_len = s.music.up_next.len();
        (s.music.aeri_connected, s.music.current.as_ref().map(|t| t.id.clone()), q_len, s.music.up_next.iter().map(|t| t.id.clone()).collect::<Vec<_>>())
    };

    if !bypass_permissions {
        if !cfg.requests_enabled {
            return Err("Request lagu dari chat sedang ditutup.".to_string());
        }
        if queue_len >= cfg.max_queue_size as usize {
            let msg = format!("Antrean penuh (maks {} lagu).", cfg.max_queue_size);
            set_music_feedback(ctx, &msg, true).await;
            return Err(msg);
        }
        let tracker = ctx.music_tracker.read().await;
        if let Err(wait_secs) = tracker.check_cooldown(user, cfg.cooldown_secs) {
            let msg = format!("@{user} tunggu {wait_secs}d sebelum request lagi.");
            set_music_feedback(ctx, &msg, true).await;
            return Err(msg);
        }
        if let Err(err) = tracker.check_request_permission(user, roles, &cfg) {
            set_music_feedback(ctx, &err, true).await;
            return Err(err);
        }
    }

    let uses_gift_credit = if bypass_permissions {
        false
    } else {
        ctx.music_tracker
            .read()
            .await
            .check_request_permission(user, roles, &cfg)
            .unwrap_or(false)
    };

    // Clone search cache handle quickly without holding lock during HTTP request.
    let cache_key_q = query.trim().to_string();
    let cached = ctx.music_tracker.read().await.search_cache.get(&format!("{}:{cache_key_q}", cfg.max_duration_secs));
    let resolved = if let Some(hit) = cached {
        hit
    } else {
        let temp_cache = crate::music_resolver::SearchCache::default();
        let res = resolve_request_query(&ctx.http_client, &temp_cache, &cache_key_q, cfg.max_duration_secs).await;
        match res {
            Ok(track) => {
                ctx.music_tracker
                    .read()
                    .await
                    .search_cache
                    .insert(&format!("{}:{cache_key_q}", cfg.max_duration_secs), track.clone());
                track
            }
            Err(e) => {
                set_music_feedback(ctx, &e, true).await;
                return Err(e);
            }
        }
    };

    if cfg.anti_duplicate {
        let dup_playing = current_id.as_deref() == Some(resolved.video_id.as_str());
        let dup_queue = duplicate_exists.iter().any(|id| id == &resolved.video_id);
        if dup_playing || dup_queue {
            let msg = format!("\"{}\" sudah ada di antrean / sedang diputar.", resolved.title);
            set_music_feedback(ctx, &msg, true).await;
            return Err(msg);
        }
    }

    if !aeri_connected {
        let msg = format!(
            "Ditemukan: {} - {} (tapi Aeri belum terhubung di {}).",
            resolved.title, resolved.artist, normalize_aeri_ws_url(&cfg.aeri_ws_url)
        );
        set_music_feedback(ctx, &msg, true).await;
        return Err(msg);
    }

    {
        let mut tracker = ctx.music_tracker.write().await;
        if uses_gift_credit {
            tracker.consume_gift_access(user, &cfg);
        }
        if !bypass_permissions {
            tracker.mark_cooldown(user);
        }
        tracker.record_requester(
            &resolved.video_id,
            user,
            roles.badge_label(),
            uses_gift_credit,
        );
    }

    let send_res = ctx
        .aeri_cmd_tx
        .send(AeriCommand::Enqueue {
            id: resolved.video_id.clone(),
            next: false,
        })
        .await;
    if send_res.is_err() {
        let msg = "Channel Aeri tidak aktif.".to_string();
        set_music_feedback(ctx, &msg, true).await;
        return Err(msg);
    }

    let source_tag = match resolved.source.as_str() {
        "spotify_url" => "Spotify",
        "youtube_url" => "YouTube URL",
        _ => "Search",
    };
    let ok_msg = format!("{} - {} ({source_tag}) ditambahkan oleh @{user}", resolved.title, resolved.artist);
    {
        let mut s = ctx.state.write().await;
        let entry = s.push_log("music", user.to_string(), format!("!req {} - {}", resolved.title, resolved.artist), simulated);
        ctx.broadcast(WsMessage::EventLog(entry));
    }
    set_music_feedback(ctx, &ok_msg, false).await;
    Ok(ok_msg)
}

pub async fn handle_skip_command(
    ctx: &AppContext,
    user: &str,
    roles: &ViewerRoles,
    simulated: bool,
    bypass_permissions: bool,
) -> Result<String, String> {
    let cfg = ctx.config.read().await.music.clone();
    let (connected, cur_req, cur_title) = {
        let s = ctx.state.read().await;
        (
            s.music.aeri_connected,
            s.music.current.as_ref().and_then(|t| t.requested_by.clone()),
            s.music.current.as_ref().map(|t| t.title.clone()).unwrap_or_default(),
        )
    };
    if !bypass_permissions {
        if let Err(err) = crate::music::MusicTracker::check_skip_permission(user, roles, cur_req.as_deref(), &cfg) {
            set_music_feedback(ctx, &err, true).await;
            return Err(err);
        }
    }
    if !connected {
        let msg = "Aeri belum terhubung.".to_string();
        set_music_feedback(ctx, &msg, true).await;
        return Err(msg);
    }
    let _ = ctx.aeri_cmd_tx.send(AeriCommand::Next).await;
    let msg = format!("@{user} melewati lagu: {cur_title}");
    {
        let mut s = ctx.state.write().await;
        let entry = s.push_log("music", user.to_string(), format!("!skip {cur_title}"), simulated);
        ctx.broadcast(WsMessage::EventLog(entry));
    }
    set_music_feedback(ctx, &msg, false).await;
    Ok(msg)
}

pub async fn handle_remove_command(
    ctx: &AppContext,
    user: &str,
    roles: &ViewerRoles,
    pos_1based: Option<usize>,
    simulated: bool,
    bypass_permissions: bool,
) -> Result<String, String> {
    let (connected, queue) = {
        let s = ctx.state.read().await;
        (s.music.aeri_connected, s.music.up_next.clone())
    };
    if !connected {
        let msg = "Aeri belum terhubung.".to_string();
        set_music_feedback(ctx, &msg, true).await;
        return Err(msg);
    }
    let user_low = user.trim().to_ascii_lowercase();
    let is_mod = bypass_permissions || roles.is_moderator || roles.is_anchor;

    let target = if let Some(n) = pos_1based {
        let item = queue.get(n.saturating_sub(1)).cloned().ok_or_else(|| {
            format!("Nomor antrean #{n} tidak ditemukan.")
        })?;
        let owns_it = item
            .requested_by
            .as_deref()
            .is_some_and(|r| r.trim().to_ascii_lowercase() == user_low);
        if !is_mod && !owns_it {
            let msg = format!("@{user} hanya bisa menghapus request milik sendiri.");
            set_music_feedback(ctx, &msg, true).await;
            return Err(msg);
        }
        item
    } else {
        // Remove caller's latest queued request
        queue
            .iter()
            .rev()
            .find(|item| {
                item.requested_by
                    .as_deref()
                    .is_some_and(|r| r.trim().to_ascii_lowercase() == user_low)
            })
            .cloned()
            .ok_or_else(|| format!("Tidak ada request milik @{user} di antrean."))?
    };

    let q_index = target.index.unwrap_or(0);
    let _ = ctx
        .aeri_cmd_tx
        .send(AeriCommand::Remove {
            index: q_index,
            id: Some(target.id.clone()),
        })
        .await;
    ctx.music_tracker.write().await.remove_requester_for(&target.id);

    let msg = format!("@{user} menghapus \"{}\" dari antrean.", target.title);
    {
        let mut s = ctx.state.write().await;
        let entry = s.push_log("music", user.to_string(), format!("!remove {}", target.title), simulated);
        ctx.broadcast(WsMessage::EventLog(entry));
    }
    set_music_feedback(ctx, &msg, false).await;
    Ok(msg)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_aeri_commands_matching_remote_rs() {
        assert_eq!(command_to_json(&AeriCommand::Toggle), r#"{"cmd":"toggle"}"#);
        assert_eq!(command_to_json(&AeriCommand::Next), r#"{"cmd":"next"}"#);
        assert_eq!(
            command_to_json(&AeriCommand::Enqueue { id: "dQw4w9WgXcQ".into(), next: false }),
            r#"{"cmd":"enqueue","next":false,"value":"dQw4w9WgXcQ"}"#
        );
        assert_eq!(
            command_to_json(&AeriCommand::Remove { index: 3, id: Some("abc".into()) }),
            r#"{"cmd":"remove","id":"abc","value":3}"#
        );
        assert_eq!(
            normalize_aeri_ws_url("ws://localhost:26540"),
            "ws://127.0.0.1:26540"
        );
    }

    #[test]
    fn parses_aeri_snapshot_json() {
        let raw = r#"{
            "id": "dQw4w9WgXcQ",
            "index": 1,
            "title": "Evaluasi",
            "artist": "Hindia",
            "album": "Menari Dengan Bayangan",
            "cover_url": "https://i.ytimg.com/vi/dQw4w9WgXcQ/hqdefault.jpg",
            "playing": true,
            "liked": false,
            "disliked": false,
            "repeat": "all",
            "shuffle": false,
            "volume": 0.75,
            "position": 42,
            "duration": 194,
            "up_next": [
                { "index": 2, "id": "abcDEF123_-", "title": "Secukupnya", "artist": "Hindia", "cover_url": null, "duration": 205 }
            ]
        }"#;
        let snap: AeriSnapshot = serde_json::from_str(raw).unwrap();
        assert_eq!(snap.id.as_deref(), Some("dQw4w9WgXcQ"));
        assert_eq!(snap.position, 42);
        assert_eq!(snap.up_next.len(), 1);
        assert_eq!(snap.up_next[0].index, 2);
    }
}
