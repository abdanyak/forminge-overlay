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

pub async fn sync_local_queues_to_state(ctx: &AppContext) {
    let top_gifter_name = ctx
        .gifters
        .read()
        .await
        .top_gifter_no1()
        .map(|g| g.user);
    let ps = ctx.music_player.snapshot();
    let (reqs, playlist, total_req) = {
        let t = ctx.music_tracker.read().await;
        (t.local_requests.clone(), t.local_playlist.clone(), t.total_requests)
    };
    let music_state = {
        let mut s = ctx.state.write().await;
        s.music.ytdlp_available = ps.ytdlp_available;
        s.music.ytdlp_status = ps.ytdlp_status;
        s.music.top_gifter_name = top_gifter_name;
        s.music.total_requests = total_req;
        if !s.music.aeri_connected {
            s.music.request_queue = reqs;
            s.music.playlist_queue = playlist;
            s.music.recompute_up_next();
            if ps.playing || ps.loading {
                s.music.playing = ps.playing;
                s.music.position_secs = ps.position_secs;
                if ps.duration_secs > 0 {
                    s.music.duration_secs = ps.duration_secs;
                }
                s.music.player_source = if ps.web_player_active && !ps.ytdlp_available {
                    "web".to_string()
                } else {
                    "builtin".to_string()
                };
            }
        }
        s.music.updated_at = Some(Utc::now());
        s.music.clone()
    };
    ctx.broadcast(WsMessage::Music(music_state));
}

async fn apply_snapshot(ctx: &AppContext, snap: AeriSnapshot, url: &str) {
    // External Aeri asli takes strict priority: pause built-in player so audio never doubles!
    let ps = ctx.music_player.snapshot();
    if ps.playing || ps.loading {
        ctx.music_player.pause();
    }

    let prev_cur_id = {
        let s = ctx.state.read().await;
        s.music.current.as_ref().map(|t| t.id.clone())
    };
    if let Some(old_id) = prev_cur_id {
        if snap.id.as_deref() != Some(old_id.as_str()) {
            ctx.music_tracker.write().await.remove_requester_for(&old_id);
        }
    }

    let top_gifter_name = ctx
        .gifters
        .read()
        .await
        .top_gifter_no1()
        .map(|g| g.user);

    let mut occ: HashMap<String, usize> = HashMap::new();
    let tracker = ctx.music_tracker.read().await;
    let total_requests = tracker.total_requests;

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
            from_gift: false,
            is_request: meta.is_some(),
            boosted: meta.is_some_and(|m| m.boosted),
        })
    });

    // Separate Aeri up_next into PRIORITY request_queue vs background playlist_queue!
    let mut request_queue: Vec<MusicTrack> = Vec::new();
    let mut playlist_queue: Vec<MusicTrack> = Vec::new();
    for q in snap.up_next.into_iter().take(60) {
        let entry_occ = occ.entry(q.id.clone()).or_insert(0);
        let meta = tracker.lookup_requester(&q.id, *entry_occ);
        *entry_occ += 1;
        let is_req = meta.is_some();
        let track = MusicTrack {
            id: q.id,
            index: Some(q.index),
            title: q.title,
            artist: q.artist,
            album: None,
            cover_url: q.cover_url,
            duration_secs: q.duration.unwrap_or(0) as u64,
            requested_by: meta.map(|m| m.user.clone()),
            requester_role: meta.map(|m| m.role.clone()),
            from_gift: false,
            is_request: is_req,
            boosted: meta.is_some_and(|m| m.boosted),
        };
        if is_req {
            request_queue.push(track);
        } else {
            playlist_queue.push(track);
        }
    }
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
        let prev_source = m.player_source.clone();
        let prev_cur = m.current.clone();
        let prev_req = m.request_queue.clone();
        let prev_pl = m.playlist_queue.clone();

        m.aeri_connected = true;
        m.aeri_status = "connected".to_string();
        m.aeri_error = None;
        m.aeri_url = url.to_string();
        m.player_source = "aeri".to_string();
        m.ytdlp_available = ps.ytdlp_available;
        m.ytdlp_status = ps.ytdlp_status;
        m.playing = snap.playing;
        m.liked = snap.liked;
        m.disliked = snap.disliked;
        m.repeat = snap.repeat;
        m.shuffle = snap.shuffle;
        m.volume = snap.volume;
        m.position_secs = snap.position;
        m.duration_secs = snap.duration;
        m.current = current;
        m.request_queue = request_queue;
        m.playlist_queue = playlist_queue;
        m.recompute_up_next();
        m.total_requests = total_requests;
        m.top_gifter_name = top_gifter_name;

        let changed = !prev_connected
            || prev_source != m.player_source
            || prev_pos != m.position_secs
            || prev_dur != m.duration_secs
            || prev_playing != m.playing
            || prev_liked != m.liked
            || prev_disliked != m.disliked
            || prev_repeat != m.repeat
            || prev_shuffle != m.shuffle
            || (prev_vol - m.volume).abs() > 0.01
            || prev_cur != m.current
            || prev_req != m.request_queue
            || prev_pl != m.playlist_queue;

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
    let (local_reqs, local_pl) = {
        let t = ctx.music_tracker.read().await;
        (t.local_requests.clone(), t.local_playlist.clone())
    };
    let ps = ctx.music_player.snapshot();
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
            m.ytdlp_available = ps.ytdlp_available;
            m.ytdlp_status = ps.ytdlp_status;
            if !connected && m.player_source == "aeri" {
                m.player_source = if ps.playing { "builtin".to_string() } else { "idle".to_string() };
                m.playing = ps.playing;
                m.request_queue = local_reqs;
                m.playlist_queue = local_pl;
                m.recompute_up_next();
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
    let top_gifter_name = ctx.gifters.read().await.top_gifter_no1().map(|g| g.user);
    let music_state = {
        let mut s = ctx.state.write().await;
        if let Ok(t) = ctx.music_tracker.try_read() {
            s.music.total_requests = t.total_requests;
        }
        s.music.top_gifter_name = top_gifter_name;
        s.music.last_feedback = Some(text);
        s.music.last_feedback_err = is_err;
        s.music.updated_at = Some(Utc::now());
        s.music.clone()
    };
    ctx.broadcast(WsMessage::Music(music_state));
}

pub async fn play_track_builtin(ctx: &AppContext, track: MusicTrack) -> Result<(), String> {
    let cfg = ctx.config.read().await.music.clone();
    let has_ytdlp = crate::music_player::detect_ytdlp(&ctx.data_dir).is_some();
    {
        let mut s = ctx.state.write().await;
        s.music.current = Some(track.clone());
        s.music.position_secs = 0;
        s.music.duration_secs = track.duration_secs;
        s.music.player_source = "builtin".to_string();
        s.music.playing = false;
        if !has_ytdlp {
            s.music.ytdlp_status = "downloading".to_string();
            s.music.last_feedback = Some("Menyiapkan pemutar musik bawaan (yt-dlp) untuk pertama kali...".to_string());
            s.music.last_feedback_err = false;
        }
        s.music.updated_at = Some(Utc::now());
    }
    sync_local_queues_to_state(ctx).await;

    let music_out = {
        let t = cfg.output_device.trim();
        if t.is_empty() { None } else { Some(t.to_string()) }
    };
    match ctx
        .music_player
        .load_and_play_youtube(
            &ctx.http_client,
            track.id.clone(),
            track.duration_secs,
            cfg.builtin_volume,
            music_out,
        )
        .await
    {
        Ok(true) => {
            let mut s = ctx.state.write().await;
            s.music.player_source = "builtin".to_string();
            s.music.ytdlp_available = true;
            s.music.ytdlp_status = "ready".to_string();
            s.music.playing = true;
            s.music.aeri_error = None;
            s.music.updated_at = Some(Utc::now());
            let snap = s.music.clone();
            drop(s);
            ctx.broadcast(WsMessage::Music(snap));
            Ok(())
        }
        Ok(false) => {
            // Non-audio-capture fallback
            let mut s = ctx.state.write().await;
            s.music.player_source = "web".to_string();
            s.music.playing = true;
            s.music.updated_at = Some(Utc::now());
            let snap = s.music.clone();
            drop(s);
            ctx.broadcast(WsMessage::Music(snap));
            Ok(())
        }
        Err(e) => {
            {
                let mut s = ctx.state.write().await;
                s.music.playing = false;
                s.music.aeri_error = Some(e.clone());
                s.music.updated_at = Some(Utc::now());
            }
            set_music_feedback(ctx, &e, true).await;
            Err(e)
        }
    }
}

pub async fn advance_builtin_queue(ctx: &AppContext) -> Option<MusicTrack> {
    let next = ctx.music_tracker.write().await.pop_next_local_track();
    if let Some(ref track) = next {
        let _ = play_track_builtin(ctx, track.clone()).await;
    } else {
        ctx.music_player.stop();
        let snap = {
            let mut s = ctx.state.write().await;
            s.music.playing = false;
            s.music.current = None;
            s.music.position_secs = 0;
            s.music.duration_secs = 0;
            s.music.player_source = "idle".to_string();
            s.music.request_queue.clear();
            s.music.playlist_queue.clear();
            s.music.recompute_up_next();
            s.music.updated_at = Some(Utc::now());
            s.music.clone()
        };
        ctx.broadcast(WsMessage::Music(snap));
    }
    next
}

pub async fn handle_builtin_control(ctx: &AppContext, action: &str, value: Option<f64>) -> Result<(), String> {
    match action {
        "toggle" => {
            let (is_playing, has_current) = {
                let s = ctx.state.read().await;
                (s.music.playing, s.music.current.is_some())
            };
            if is_playing {
                ctx.music_player.pause();
                let snap = {
                    let mut s = ctx.state.write().await;
                    s.music.playing = false;
                    s.music.updated_at = Some(Utc::now());
                    s.music.clone()
                };
                ctx.broadcast(WsMessage::Music(snap));
            } else if has_current {
                ctx.music_player.resume();
                let snap = {
                    let mut s = ctx.state.write().await;
                    s.music.playing = true;
                    s.music.updated_at = Some(Utc::now());
                    s.music.clone()
                };
                ctx.broadcast(WsMessage::Music(snap));
            } else {
                advance_builtin_queue(ctx).await;
            }
        }
        "next" | "skip" => {
            advance_builtin_queue(ctx).await;
        }
        "prev" => {
            ctx.music_player.seek(0);
            let snap = {
                let mut s = ctx.state.write().await;
                s.music.position_secs = 0;
                s.music.updated_at = Some(Utc::now());
                s.music.clone()
            };
            ctx.broadcast(WsMessage::Music(snap));
        }
        "seek" => {
            let pos = value.unwrap_or(0.0).max(0.0) as u64;
            ctx.music_player.seek(pos);
            let snap = {
                let mut s = ctx.state.write().await;
                s.music.position_secs = pos;
                s.music.updated_at = Some(Utc::now());
                s.music.clone()
            };
            ctx.broadcast(WsMessage::Music(snap));
        }
        "volume" => {
            let vol = value.unwrap_or(0.8).clamp(0.0, 1.0) as f32;
            ctx.music_player.set_volume(vol);
            {
                let mut cfg = ctx.config.write().await;
                cfg.music.builtin_volume = vol;
            }
            let snap = {
                let mut s = ctx.state.write().await;
                s.music.volume = vol;
                s.music.updated_at = Some(Utc::now());
                s.music.clone()
            };
            ctx.broadcast(WsMessage::Music(snap));
        }
        "stop" => {
            ctx.music_player.stop();
            let snap = {
                let mut s = ctx.state.write().await;
                s.music.playing = false;
                s.music.position_secs = 0;
                s.music.updated_at = Some(Utc::now());
                s.music.clone()
            };
            ctx.broadcast(WsMessage::Music(snap));
        }
        _ => {}
    }
    Ok(())
}

/// Polls native built-in player progress at 1 Hz *only while actively playing* (sleeps at 0% CPU when idle).
pub fn spawn_builtin_player_monitor(ctx: AppContext) {
    tokio::spawn(async move {
        let mut last_pos = u64::MAX;
        let mut last_playing = false;
        let mut last_err: Option<String> = None;
        loop {
            let aeri_conn = ctx.state.read().await.music.aeri_connected;
            let ps = ctx.music_player.snapshot();

            if !aeri_conn {
                if let Some(_finished) = ctx.music_player.take_ended_track() {
                    advance_builtin_queue(&ctx).await;
                    last_pos = u64::MAX;
                    last_playing = false;
                    continue;
                }
                if ps.error != last_err && ps.error.is_some() {
                    last_err = ps.error.clone();
                    if let Some(ref e) = last_err {
                        set_music_feedback(&ctx, e, true).await;
                    }
                }
                if ps.playing && (ps.position_secs != last_pos || !last_playing) {
                    last_pos = ps.position_secs;
                    last_playing = true;
                    let snap = {
                        let mut s = ctx.state.write().await;
                        s.music.playing = true;
                        s.music.position_secs = ps.position_secs;
                        if ps.duration_secs > 0 {
                            s.music.duration_secs = ps.duration_secs;
                        }
                        s.music.player_source = if ps.web_player_active && !ps.ytdlp_available {
                            "web".to_string()
                        } else {
                            "builtin".to_string()
                        };
                        s.music.ytdlp_available = ps.ytdlp_available;
                        s.music.ytdlp_status = ps.ytdlp_status;
                        s.music.updated_at = Some(Utc::now());
                        s.music.clone()
                    };
                    ctx.broadcast(WsMessage::Music(snap));
                } else if !ps.playing && last_playing {
                    last_playing = false;
                    let snap = {
                        let mut s = ctx.state.write().await;
                        if s.music.player_source == "builtin" {
                            s.music.playing = false;
                            s.music.updated_at = Some(Utc::now());
                        }
                        s.music.clone()
                    };
                    ctx.broadcast(WsMessage::Music(snap));
                }
            }

            let sleep_ms = if ps.playing || ps.loading { 1000 } else { 2500 };
            tokio::time::sleep(Duration::from_millis(sleep_ms)).await;
        }
    });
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
                loop {
                    tokio::select! {
                        r = reload_rx.changed() => {
                            if r.is_err() { return; }
                            backoff_secs = 2;
                            break;
                        }
                        cmd = cmd_rx.recv() => {
                            if cmd.is_none() { return; }
                            set_music_feedback(&ctx, "Sinkronisasi Aeri nonaktif — gunakan Built-in Player atau aktifkan Aeri.", true).await;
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
                    Duration::from_secs(3),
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
                    let msg = format!("Aeri asli tidak terbuka ({url}) — Built-in Player siap dipakai.");
                    tracing::debug!("[aeri] {e}");
                    set_aeri_status(&ctx, false, "error", Some(msg), &url).await;
                    let delay = Duration::from_secs(backoff_secs);
                    backoff_secs = (backoff_secs * 2).min(15);
                    tokio::select! {
                        r = reload_rx.changed() => { if r.is_err() { return; } backoff_secs = 2; }
                        cmd = cmd_rx.recv() => {
                            if cmd.is_none() { return; }
                        }
                        _ = tokio::time::sleep(delay) => {}
                    }
                    continue;
                }
                Err(_) => {
                    let msg = format!("Timeout koneksi Aeri ({url})");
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
                                set_aeri_status(&ctx, false, "connecting", Some("Aeri asli ditutup — kembali ke Built-in Player.".to_string()), &url).await;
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
    if !cfg.enabled && !cfg.builtin_player_enabled && !bypass_permissions {
        return Err("Fitur request lagu sedang nonaktif.".to_string());
    }

    // max_queue_size applies STRICTLY to request_queue (NOT background playlist recommendations!).
    let (aeri_connected, current_id, req_len, existing_req_ids, has_playing) = {
        let s = ctx.state.read().await;
        (
            s.music.aeri_connected,
            s.music.current.as_ref().map(|t| t.id.clone()),
            s.music.request_queue.len(),
            s.music.request_queue.iter().map(|t| t.id.clone()).collect::<Vec<_>>(),
            s.music.current.is_some() && s.music.playing,
        )
    };

    if !bypass_permissions {
        if !cfg.requests_enabled {
            return Err("Request lagu dari chat sedang ditutup.".to_string());
        }
        if req_len >= cfg.max_queue_size as usize {
            let msg = format!("Antrean request penuh (maks {} lagu).", cfg.max_queue_size);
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

    let cache_key = format!("{}:{}", cfg.max_duration_secs, query.trim());
    let cached = ctx.music_tracker.read().await.search_cache.get(&cache_key);
    let resolved = if let Some(hit) = cached {
        hit
    } else {
        let temp_cache = crate::music_resolver::SearchCache::default();
        match resolve_request_query(&ctx.http_client, &temp_cache, query, cfg.max_duration_secs).await {
            Ok(track) => {
                ctx.music_tracker.read().await.search_cache.insert(&cache_key, track.clone());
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
        let dup_queue = existing_req_ids.iter().any(|id| id == &resolved.video_id);
        if dup_playing || dup_queue {
            let msg = format!("\"{}\" sudah ada di antrean request / sedang diputar.", resolved.title);
            set_music_feedback(ctx, &msg, true).await;
            return Err(msg);
        }
    }

    let new_track = MusicTrack {
        id: resolved.video_id.clone(),
        index: Some(req_len),
        title: resolved.title.clone(),
        artist: resolved.artist.clone(),
        album: None,
        cover_url: resolved.cover_url.clone(),
        duration_secs: resolved.duration_secs.unwrap_or(0),
        requested_by: Some(user.trim().to_string()),
        requester_role: Some(roles.badge_label().to_string()),
        from_gift: false,
        is_request: true,
        boosted: false,
    };

    {
        let mut tracker = ctx.music_tracker.write().await;
        if !bypass_permissions {
            tracker.mark_cooldown(user);
        }
        tracker.record_requester(&resolved.video_id, user, roles.badge_label(), false);
        if !aeri_connected {
            tracker.push_local_request(new_track.clone());
        }
    }

    if aeri_connected {
        // Place viewer request BEFORE background playlist tracks when Aeri asli is active.
        let send_next = req_len == 0;
        if ctx
            .aeri_cmd_tx
            .send(AeriCommand::Enqueue {
                id: resolved.video_id.clone(),
                next: send_next,
            })
            .await
            .is_err()
        {
            set_music_feedback(ctx, "Channel Aeri tidak aktif.", true).await;
            return Err("Channel Aeri tidak aktif.".to_string());
        }
    } else if !has_playing && cfg.builtin_player_enabled {
        // Immediately start playback if idle on built-in player!
        let _ = advance_builtin_queue(ctx).await;
    } else {
        sync_local_queues_to_state(ctx).await;
    }

    let source_tag = match resolved.source.as_str() {
        "spotify_url" => "Spotify",
        "youtube_url" => "YouTube URL",
        _ => "Search",
    };
    let ok_msg = format!(
        "{} - {} ({source_tag}) masuk Antrean Request oleh @{user}",
        resolved.title, resolved.artist
    );
    {
        let mut s = ctx.state.write().await;
        let entry = s.push_log_rich(
            "music",
            user.to_string(),
            format!("!req {} - {}", resolved.title, resolved.artist),
            simulated,
            Some(roles.role_key().to_string()),
            None,
        );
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
    let (aeri_connected, cur_req, cur_title) = {
        let s = ctx.state.read().await;
        (
            s.music.aeri_connected,
            s.music.current.as_ref().and_then(|t| t.requested_by.clone()),
            s.music.current.as_ref().map(|t| t.title.clone()).unwrap_or_default(),
        )
    };
    if !bypass_permissions {
        if let Err(err) =
            crate::music::MusicTracker::check_skip_permission(user, roles, cur_req.as_deref(), &cfg)
        {
            set_music_feedback(ctx, &err, true).await;
            return Err(err);
        }
    }
    if aeri_connected {
        let _ = ctx.aeri_cmd_tx.send(AeriCommand::Next).await;
    } else {
        advance_builtin_queue(ctx).await;
    }
    let msg = format!("@{user} melewati lagu: {cur_title}");
    {
        let mut s = ctx.state.write().await;
        let entry = s.push_log_rich(
            "music",
            user.to_string(),
            format!("!skip {cur_title}"),
            simulated,
            Some(roles.role_key().to_string()),
            None,
        );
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
    let cfg = ctx.config.read().await.music.clone();
    let (aeri_connected, req_queue) = {
        let s = ctx.state.read().await;
        (s.music.aeri_connected, s.music.request_queue.clone())
    };
    let user_low = user.trim().to_ascii_lowercase();

    let (local_idx, target) = if let Some(n) = pos_1based {
        let idx = n.saturating_sub(1);
        let item = req_queue
            .get(idx)
            .cloned()
            .ok_or_else(|| format!("Nomor antrean request #{n} tidak ditemukan."))?;
        (idx, item)
    } else {
        req_queue
            .iter()
            .enumerate()
            .rev()
            .find(|(_, item)| {
                item.requested_by
                    .as_deref()
                    .is_some_and(|r| r.trim().to_ascii_lowercase() == user_low)
            })
            .map(|(i, t)| (i, t.clone()))
            .ok_or_else(|| format!("Tidak ada request milik @{user} di antrean."))?
    };

    if !bypass_permissions {
        if let Err(err) = crate::music::MusicTracker::check_revoke_permission(
            user,
            roles,
            target.requested_by.as_deref(),
            &cfg,
        ) {
            set_music_feedback(ctx, &err, true).await;
            return Err(err);
        }
    }

    if aeri_connected {
        let q_index = target.index.unwrap_or(0);
        let _ = ctx
            .aeri_cmd_tx
            .send(AeriCommand::Remove {
                index: q_index,
                id: Some(target.id.clone()),
            })
            .await;
        ctx.music_tracker.write().await.remove_requester_for(&target.id);
    } else {
        let mut tracker = ctx.music_tracker.write().await;
        tracker.remove_local_request(local_idx);
        tracker.remove_requester_for(&target.id);
        drop(tracker);
        sync_local_queues_to_state(ctx).await;
    }

    let msg = format!("@{user} menghapus \"{}\" dari antrean request.", target.title);
    {
        let mut s = ctx.state.write().await;
        let entry = s.push_log_rich(
            "music",
            user.to_string(),
            format!("!revoke {}", target.title),
            simulated,
            Some(roles.role_key().to_string()),
            None,
        );
        ctx.broadcast(WsMessage::EventLog(entry));
    }
    set_music_feedback(ctx, &msg, false).await;
    Ok(msg)
}

/// Boosts a song upward in the request queue (`!up` / `;up`) — strictly Top Gift No.1 or Host.
pub async fn handle_up_command(
    ctx: &AppContext,
    user: &str,
    roles: &ViewerRoles,
    pos_1based: Option<usize>,
    simulated: bool,
    bypass_permissions: bool,
) -> Result<String, String> {
    let cfg = ctx.config.read().await.music.clone();
    if !bypass_permissions {
        if let Err(err) = crate::music::MusicTracker::check_up_permission(user, roles, &cfg) {
            set_music_feedback(ctx, &err, true).await;
            return Err(err);
        }
    }

    let (aeri_connected, req_queue) = {
        let s = ctx.state.read().await;
        (s.music.aeri_connected, s.music.request_queue.clone())
    };
    if req_queue.is_empty() {
        let msg = "Antrean request masih kosong.".to_string();
        set_music_feedback(ctx, &msg, true).await;
        return Err(msg);
    }

    let user_low = user.trim().to_ascii_lowercase();
    let from_idx = if let Some(n) = pos_1based {
        let idx = n.saturating_sub(1);
        if idx >= req_queue.len() {
            let msg = format!("Nomor antrean request #{n} tidak ditemukan.");
            set_music_feedback(ctx, &msg, true).await;
            return Err(msg);
        }
        idx
    } else {
        // Default: caller's own latest request, or the last request in queue
        req_queue
            .iter()
            .enumerate()
            .rev()
            .find(|(_, item)| {
                item.requested_by
                    .as_deref()
                    .is_some_and(|r| r.trim().to_ascii_lowercase() == user_low)
            })
            .map(|(i, _)| i)
            .unwrap_or(req_queue.len() - 1)
    };

    let target_title = req_queue[from_idx].title.clone();
    let target_id = req_queue[from_idx].id.clone();

    if aeri_connected {
        let dest_idx = if cfg.up_mode == "step" {
            from_idx.saturating_sub(1)
        } else {
            0
        };
        let aeri_from = req_queue[from_idx].index.unwrap_or(from_idx);
        let aeri_to = req_queue[dest_idx].index.unwrap_or(dest_idx);
        ctx.music_tracker.write().await.mark_requester_boosted(&target_id, true);
        let _ = ctx
            .aeri_cmd_tx
            .send(AeriCommand::Move {
                from: aeri_from,
                to: aeri_to,
                id: Some(target_id),
            })
            .await;
    } else {
        let mode = cfg.up_mode.clone();
        ctx.music_tracker.write().await.boost_request(from_idx, &mode);
        sync_local_queues_to_state(ctx).await;
    }

    let label = if cfg.up_mode == "step" { "naik 1 posisi" } else { "ke #1" };
    let msg = format!("⚡ @{user} (Top #1) menaikkan \"{target_title}\" {label}!");
    {
        let mut s = ctx.state.write().await;
        let entry = s.push_log_rich(
            "music",
            user.to_string(),
            format!("!up {target_title}"),
            simulated,
            Some(roles.role_key().to_string()),
            None,
        );
        ctx.broadcast(WsMessage::EventLog(entry));
    }
    set_music_feedback(ctx, &msg, false).await;
    Ok(msg)
}

/// Host-only drag-and-drop / arrow reorder on `request_queue`.
pub async fn handle_reorder_queue(ctx: &AppContext, from: usize, to: usize) -> Result<(), String> {
    let (aeri_connected, req_queue) = {
        let s = ctx.state.read().await;
        (s.music.aeri_connected, s.music.request_queue.clone())
    };
    if from >= req_queue.len() || to >= req_queue.len() {
        return Err("Posisi antrean tidak valid.".to_string());
    }
    if from == to {
        return Ok(());
    }
    if aeri_connected {
        let aeri_from = req_queue[from].index.unwrap_or(from);
        let aeri_to = req_queue[to].index.unwrap_or(to);
        let vid = req_queue[from].id.clone();
        ctx.aeri_cmd_tx
            .send(AeriCommand::Move {
                from: aeri_from,
                to: aeri_to,
                id: Some(vid),
            })
            .await
            .map_err(|_| "Channel Aeri tidak aktif.".to_string())?;
    } else {
        ctx.music_tracker.write().await.reorder_request(from, to);
        sync_local_queues_to_state(ctx).await;
    }
    Ok(())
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
