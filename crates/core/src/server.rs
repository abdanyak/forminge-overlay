use crate::assets::{
    assets_dir, is_safe_filename, mime_for_filename, synthesize_default_sound,
    validate_and_save_asset, AssetKind, MAX_UPLOAD_BYTES,
};
use crate::config::AppConfig;
use crate::simulator::{simulate_multi_likes, start_auto_sim, stop_auto_sim, trigger_simulated_event};
use crate::state::{AlertQueueCommand, AppContext, WsMessage, APP_VERSION};
use crate::tiktok;
use crate::valorant::{fetch_and_update_valorant, render_rank_svg};
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{DefaultBodyLimit, Multipart, Path, State};
use axum::http::{header, StatusCode};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use futures_util::{SinkExt, StreamExt};
use serde::Deserialize;
use std::path::PathBuf;
use tokio::sync::{mpsc, watch};
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::{ServeDir, ServeFile};

const OVERLAY_SHARED_JS: &str = include_str!("../overlays/shared.js");
const OVERLAY_LIKES_HTML: &str = include_str!("../overlays/likes.html");
const OVERLAY_GOALS_HTML: &str = include_str!("../overlays/goals.html");
const OVERLAY_ALERTS_HTML: &str = include_str!("../overlays/alerts.html");
const OVERLAY_AVATAR_HTML: &str = include_str!("../overlays/avatar.html");
const OVERLAY_VALORANT_HTML: &str = include_str!("../overlays/valorant.html");
const OVERLAY_MLBB_HTML: &str = include_str!("../overlays/mlbb.html");
const OVERLAY_MUSIC_HTML: &str = include_str!("../overlays/music.html");
const OVERLAY_GIFTERS_HTML: &str = include_str!("../overlays/gifters.html");
const OVERLAY_PLAYER_HTML: &str = include_str!("../overlays/player.html");
const OVERLAY_ALL_HTML: &str = include_str!("../overlays/all.html");
const DEFAULT_AVATAR_IDLE: &[u8] = include_bytes!("../overlays/defaults/avatar-idle.png");
const DEFAULT_AVATAR_TALKING: &[u8] = include_bytes!("../overlays/defaults/avatar-talking.png");

pub fn init_context(data_dir: PathBuf) -> AppContext {
    let config = AppConfig::load_from_dir(&data_dir);
    let (alert_tx, alert_rx) = mpsc::channel(128);
    let (audio_reload_tx, audio_reload_rx) = watch::channel(0u64);
    let (valorant_refresh_tx, valorant_refresh_rx) = mpsc::channel(8);
    let (aeri_cmd_tx, aeri_cmd_rx) = mpsc::channel(64);
    let (aeri_reload_tx, aeri_reload_rx) = watch::channel(0u64);

    let ctx = AppContext::new(
        data_dir,
        config,
        alert_tx,
        audio_reload_tx,
        valorant_refresh_tx,
        aeri_cmd_tx,
        aeri_reload_tx,
    );

    if let (Ok(cfg), Ok(mut s)) = (ctx.config.try_read(), ctx.state.try_write()) {
        s.mlbb.auth_logged_in = !cfg.mlbb.auth_jwt.trim().is_empty();
    }

    ctx.spawn_session_flusher();
    ctx.tts_player.spawn_worker();
    crate::alerts::spawn_alert_worker(ctx.clone(), alert_rx);
    crate::audio::spawn_audio_monitor(ctx.clone(), audio_reload_rx);
    crate::valorant::spawn_valorant_poller(ctx.clone(), valorant_refresh_rx);
    crate::aeri::spawn_aeri_client(ctx.clone(), aeri_cmd_rx, aeri_reload_rx);
    crate::aeri::spawn_builtin_player_monitor(ctx.clone());

    let auto_connect_user = ctx.config.try_read().ok().and_then(|cfg| {
        if cfg.tiktok.auto_connect && !cfg.tiktok.username.trim().is_empty() {
            Some(cfg.tiktok.username.clone())
        } else {
            None
        }
    });
    if let Some(username) = auto_connect_user {
        let c = ctx.clone();
        tokio::spawn(async move {
            let _ = tiktok::connect(c, username).await;
        });
    }

    ctx
}

pub fn build_router(ctx: AppContext, dashboard_dist: Option<PathBuf>) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let api = Router::new()
        .route("/health", get(health))
        .route("/state", get(get_state))
        .route("/config", get(get_config).put(update_config))
        .route("/tiktok/connect", post(tiktok_connect))
        .route("/tiktok/disconnect", post(tiktok_disconnect))
        .route("/tiktok/gifts", get(tiktok_gifts_get))
        .route("/tiktok/gifts/refresh", post(tiktok_gifts_refresh))
        .route("/likes/adjust", post(likes_adjust))
        .route("/likes/reset", post(likes_reset))
        .route("/goals/{kind}/adjust", post(goals_adjust))
        .route("/goals/{kind}/reset", post(goals_reset))
        .route("/alerts/skip", post(alerts_skip))
        .route("/alerts/clear", post(alerts_clear))
        .route("/audio/devices", get(audio_devices))
        .route("/audio/outputs", get(audio_outputs))
        .route("/audio/reload", post(audio_reload))
        .route("/avatar/test-talk", post(avatar_test_talk))
        .route("/valorant/refresh", post(valorant_refresh))
        .route("/valorant/manual", post(valorant_manual))
        .route("/valorant/reset-session", post(valorant_reset_session))
        .route("/valorant/badge/{tier_id}", get(valorant_badge_svg))
        .route("/mlbb/manual", post(mlbb_manual))
        .route("/mlbb/sync", post(mlbb_sync))
        .route("/mlbb/auth/send-vc", post(mlbb_auth_send_vc))
        .route("/mlbb/auth/login", post(mlbb_auth_login))
        .route("/mlbb/auth/logout", post(mlbb_auth_logout))
        .route("/mlbb/reset-session", post(mlbb_reset_session))
        .route("/mlbb/badge/{tier_id}", get(mlbb_badge_svg))
        .route("/music/state", get(music_state))
        .route("/music/search", get(music_search))
        .route("/music/request", post(music_request))
        .route("/music/control", post(music_control))
        .route("/music/reorder", post(music_reorder))
        .route("/music/up", post(music_up))
        .route("/music/playlist/add", post(music_playlist_add))
        .route("/music/playlist/remove", post(music_playlist_remove))
        .route("/music/player-event", post(music_player_event))
        .route("/music/ytdlp/download", post(music_ytdlp_download))
        .route("/music/reconnect", post(music_reconnect))
        .route("/gifters", get(gifters_get))
        .route("/gifters/adjust", post(gifters_adjust))
        .route("/gifters/simulate", post(gifters_simulate))
        .route("/gifters/clear-sim", post(gifters_clear_sim))
        .route("/gifters/reset", post(gifters_reset))
        .route("/simulator/fire", post(simulator_fire))
        .route("/simulator/auto", post(simulator_auto))
        .route("/simulator/likes-multi", post(simulator_likes_multi))
        .route("/counters/reset", post(counters_reset))
        .route("/events/clear", post(events_clear))
        .route("/reports", get(reports_get))
        .route("/reports/reset-today", post(reports_reset_today))
        .route("/pip-log", get(pip_log_get).post(pip_log_update))
        .route("/tts/speak", get(tts_speak))
        .route("/tts/status", get(tts_status))
        .route("/tts/play", post(tts_play))
        .route("/tts/pause", post(tts_pause))
        .route("/tts/clear", post(tts_clear))
        .route("/assets/upload/{kind}", post(upload_asset))
        .route("/assets/{filename}", get(serve_asset))
        .route("/sounds/default/{event}", get(serve_default_sound))
        .route("/update/check", get(update_check))
        .route("/logs/recent", get(logs_recent))
        .route("/logs/open", post(logs_open));

    let mut router = Router::new()
        .nest("/api", api)
        .route("/ws", get(ws_handler))
        .route("/overlay/shared.js", get(|| async { ([(header::CONTENT_TYPE, "application/javascript; charset=utf-8")], OVERLAY_SHARED_JS) }))
        .route("/overlay/likes", get(|| async { Html(OVERLAY_LIKES_HTML) }))
        .route("/overlay/goals", get(|| async { Html(OVERLAY_GOALS_HTML) }))
        .route("/overlay/goals/{kind}", get(|| async { Html(OVERLAY_GOALS_HTML) }))
        .route("/overlay/alerts", get(|| async { Html(OVERLAY_ALERTS_HTML) }))
        .route("/overlay/avatar", get(|| async { Html(OVERLAY_AVATAR_HTML) }))
        .route("/overlay/valorant", get(|| async { Html(OVERLAY_VALORANT_HTML) }))
        .route("/overlay/mlbb", get(|| async { Html(OVERLAY_MLBB_HTML) }))
        .route("/overlay/music", get(|| async { Html(OVERLAY_MUSIC_HTML) }))
        .route("/overlay/gifters", get(|| async { Html(OVERLAY_GIFTERS_HTML) }))
        .route("/overlay/all", get(|State(ctx): State<AppContext>| async move {
            let (w, h) = {
                let cfg = ctx.config.read().await;
                (cfg.canvas.width.clamp(320, 3840), cfg.canvas.height.clamp(320, 3840))
            };
            let html = OVERLAY_ALL_HTML
                .replace("__FM_CANVAS_W__", &w.to_string())
                .replace("__FM_CANVAS_H__", &h.to_string());
            Html(html)
        }))
        .route("/player", get(|| async { Html(OVERLAY_PLAYER_HTML) }))
        .route("/overlay/defaults/avatar-idle.png", get(|| async { ([(header::CONTENT_TYPE, "image/png"), (header::CACHE_CONTROL, "public, max-age=86400")], DEFAULT_AVATAR_IDLE) }))
        .route("/overlay/defaults/avatar-talking.png", get(|| async { ([(header::CONTENT_TYPE, "image/png"), (header::CACHE_CONTROL, "public, max-age=86400")], DEFAULT_AVATAR_TALKING) }))
        .layer(DefaultBodyLimit::max(MAX_UPLOAD_BYTES + 256 * 1024))
        .layer(cors)
        .with_state(ctx);

    if let Some(dist) = dashboard_dist {
        let index = dist.join("index.html");
        if index.is_file() {
            let service = ServeDir::new(dist).not_found_service(ServeFile::new(index));
            router = router.fallback_service(service);
        }
    }

    router
}

pub async fn run_server(ctx: AppContext, port: u16, dashboard_dist: Option<PathBuf>) -> std::io::Result<()> {
    let app = build_router(ctx, dashboard_dist);
    let addr = format!("127.0.0.1:{port}");
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!("Forminge Overlay server listening on http://{addr}");
    axum::serve(listener, app).await
}

async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "ok": true,
        "version": APP_VERSION,
        "name": "Forminge Overlay"
    }))
}

async fn get_state(State(ctx): State<AppContext>) -> Json<serde_json::Value> {
    let state = ctx.state.read().await;
    Json(serde_json::json!({
        "version": APP_VERSION,
        "state": *state
    }))
}

async fn get_config(State(ctx): State<AppContext>) -> Json<AppConfig> {
    let mut cfg = ctx.config.read().await.clone();
    cfg.mlbb.auth_jwt.clear();
    Json(cfg)
}

async fn update_config(
    State(ctx): State<AppContext>,
    Json(mut incoming): Json<AppConfig>,
) -> Result<Json<AppConfig>, (StatusCode, String)> {
    incoming.sanitized();
    let (prev_mic, prev_music_enabled, prev_music_url, prev_music_out, prev_mlbb_jwt) = {
        let cfg = ctx.config.read().await;
        (
            cfg.avatar.mic_device.clone(),
            cfg.music.enabled,
            cfg.music.aeri_ws_url.clone(),
            cfg.music.output_device.clone(),
            cfg.mlbb.auth_jwt.clone(),
        )
    };
    if incoming.mlbb.auth_jwt.trim().is_empty() && !prev_mlbb_jwt.is_empty() {
        incoming.mlbb.auth_jwt = prev_mlbb_jwt;
    }
    let mic_changed = prev_mic != incoming.avatar.mic_device;
    let music_changed =
        prev_music_enabled != incoming.music.enabled || prev_music_url != incoming.music.aeri_ws_url;
    let music_out_changed = prev_music_out.trim() != incoming.music.output_device.trim();
    let new_music_out = {
        let t = incoming.music.output_device.trim();
        if t.is_empty() { None } else { Some(t.to_string()) }
    };

    incoming
        .save_to_dir(&ctx.data_dir)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Save failed: {e}")))?;

    let public_json = incoming.to_public_overlay_json();
    let new_goal = incoming.likes.goal;
    {
        let mut cfg = ctx.config.write().await;
        *cfg = incoming.clone();
    }

    ctx.broadcast(WsMessage::ConfigUpdated(public_json));

    let (total, recent_liker, viewers, top_likers) = {
        let s = ctx.state.read().await;
        (s.like_count, s.recent_liker.clone(), s.viewer_count, s.top_likers.clone())
    };
    ctx.broadcast(WsMessage::Likes {
        total,
        delta: 0,
        goal: new_goal,
        recent_liker,
        top_likers,
        viewer_count: viewers,
    });

    if mic_changed {
        let v = *ctx.audio_reload_tx.borrow();
        let _ = ctx.audio_reload_tx.send(v.wrapping_add(1));
    }
    if music_changed {
        let v = *ctx.aeri_reload_tx.borrow();
        let _ = ctx.aeri_reload_tx.send(v.wrapping_add(1));
    }
    if music_out_changed {
        ctx.music_player.set_output_device(new_music_out);
    }

    incoming.mlbb.auth_jwt.clear();
    Ok(Json(incoming))
}

#[derive(Deserialize)]
struct ConnectBody {
    username: String,
}

async fn tiktok_connect(
    State(ctx): State<AppContext>,
    Json(body): Json<ConnectBody>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    tiktok::connect(ctx, body.username)
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

async fn tiktok_disconnect(State(ctx): State<AppContext>) -> Json<serde_json::Value> {
    tiktok::disconnect(&ctx).await;
    Json(serde_json::json!({ "ok": true }))
}

#[derive(Deserialize)]
struct AdjustLikesBody {
    delta: i64,
}

async fn likes_adjust(
    State(ctx): State<AppContext>,
    Json(body): Json<AdjustLikesBody>,
) -> Json<serde_json::Value> {
    let (total, goal, recent_liker, viewers, top_likers) = {
        let cfg = ctx.config.read().await;
        let mut s = ctx.state.write().await;
        let next = (s.like_count as i64).saturating_add(body.delta).max(0) as u64;
        s.like_count = next;
        (s.like_count, cfg.likes.goal, s.recent_liker.clone(), s.viewer_count, s.top_likers.clone())
    };
    ctx.broadcast(WsMessage::Likes {
        total,
        delta: if body.delta > 0 { body.delta as u64 } else { 0 },
        goal,
        recent_liker,
        top_likers,
        viewer_count: viewers,
    });
    ctx.persist_session().await;
    Json(serde_json::json!({ "like_count": total }))
}

async fn likes_reset(State(ctx): State<AppContext>) -> Json<serde_json::Value> {
    let (goal, viewers) = {
        let cfg = ctx.config.read().await;
        let mut s = ctx.state.write().await;
        s.like_count = 0;
        s.last_tiktok_total_likes = 0;
        s.clear_all_likers();
        (cfg.likes.goal, s.viewer_count)
    };
    ctx.broadcast(WsMessage::Likes {
        total: 0,
        delta: 0,
        goal,
        recent_liker: None,
        top_likers: Vec::new(),
        viewer_count: viewers,
    });
    ctx.persist_session().await;
    Json(serde_json::json!({ "like_count": 0 }))
}

async fn counters_reset(State(ctx): State<AppContext>) -> Json<serde_json::Value> {
    let counters = {
        let mut s = ctx.state.write().await;
        s.counters = Default::default();
        s.counters.clone()
    };
    ctx.broadcast(WsMessage::Counters(counters.clone()));
    ctx.persist_session().await;
    Json(serde_json::json!({ "counters": counters }))
}

async fn goals_adjust(
    State(ctx): State<AppContext>,
    Path(kind): Path<String>,
    Json(body): Json<AdjustLikesBody>,
) -> Json<serde_json::Value> {
    let k = kind.trim().to_ascii_lowercase();
    if k == "likes" || k == "like" {
        return likes_adjust(State(ctx), Json(body)).await;
    }
    let (current, counters, likes_msg) = {
        let cfg = ctx.config.read().await;
        let mut s = ctx.state.write().await;
        let mut likes_broadcast = None;
        let val = match k.as_str() {
            "followers" | "follow" => {
                let next = (s.counters.follows as i64).saturating_add(body.delta).max(0) as u64;
                s.counters.follows = next;
                next
            }
            "shares" | "share" => {
                let next = (s.counters.shares as i64).saturating_add(body.delta).max(0) as u64;
                s.counters.shares = next;
                next
            }
            "subscribers" | "subscribe" | "subscribes" => {
                let next = (s.counters.subscribes as i64).saturating_add(body.delta).max(0) as u64;
                s.counters.subscribes = next;
                next
            }
            "coins" | "coin" | "diamonds" => {
                let next = (s.counters.diamonds as i64).saturating_add(body.delta).max(0) as u64;
                s.counters.diamonds = next;
                next
            }
            "viewers" | "viewer" => {
                let next = (s.viewer_count as i64).saturating_add(body.delta).max(0) as u64;
                s.viewer_count = next;
                likes_broadcast = Some(WsMessage::Likes {
                    total: s.like_count,
                    delta: 0,
                    goal: cfg.likes.goal,
                    recent_liker: s.recent_liker.clone(),
                    top_likers: s.top_likers.clone(),
                    viewer_count: next,
                });
                next
            }
            _ => 0,
        };
        (val, s.counters.clone(), likes_broadcast)
    };
    if let Some(msg) = likes_msg {
        ctx.broadcast(msg);
    } else {
        ctx.broadcast(WsMessage::Counters(counters));
    }
    ctx.persist_session().await;
    Json(serde_json::json!({ "kind": k, "current": current }))
}

async fn goals_reset(
    State(ctx): State<AppContext>,
    Path(kind): Path<String>,
) -> Json<serde_json::Value> {
    let k = kind.trim().to_ascii_lowercase();
    if k == "likes" || k == "like" {
        return likes_reset(State(ctx)).await;
    }
    let (counters, likes_msg) = {
        let cfg = ctx.config.read().await;
        let mut s = ctx.state.write().await;
        let mut likes_broadcast = None;
        match k.as_str() {
            "followers" | "follow" => s.counters.follows = 0,
            "shares" | "share" => s.counters.shares = 0,
            "subscribers" | "subscribe" | "subscribes" => s.counters.subscribes = 0,
            "coins" | "coin" | "diamonds" => s.counters.diamonds = 0,
            "viewers" | "viewer" => {
                s.viewer_count = 0;
                likes_broadcast = Some(WsMessage::Likes {
                    total: s.like_count,
                    delta: 0,
                    goal: cfg.likes.goal,
                    recent_liker: s.recent_liker.clone(),
                    top_likers: s.top_likers.clone(),
                    viewer_count: 0,
                });
            }
            _ => {}
        }
        (s.counters.clone(), likes_broadcast)
    };
    if let Some(msg) = likes_msg {
        ctx.broadcast(msg);
    } else {
        ctx.broadcast(WsMessage::Counters(counters));
    }
    ctx.persist_session().await;
    Json(serde_json::json!({ "kind": k, "current": 0 }))
}

async fn alerts_skip(State(ctx): State<AppContext>) -> Json<serde_json::Value> {
    let _ = ctx.alert_tx.send(AlertQueueCommand::SkipCurrent).await;
    Json(serde_json::json!({ "ok": true }))
}

async fn alerts_clear(State(ctx): State<AppContext>) -> Json<serde_json::Value> {
    let _ = ctx.alert_tx.send(AlertQueueCommand::ClearAll).await;
    Json(serde_json::json!({ "ok": true }))
}

async fn audio_devices(State(ctx): State<AppContext>) -> Json<serde_json::Value> {
    let devices = crate::audio::list_input_devices();
    let audio = {
        let mut s = ctx.state.write().await;
        s.audio.devices = devices.clone();
        s.audio.clone()
    };
    Json(serde_json::json!({ "devices": devices, "audio": audio }))
}

async fn audio_reload(State(ctx): State<AppContext>) -> Json<serde_json::Value> {
    let v = *ctx.audio_reload_tx.borrow();
    let _ = ctx.audio_reload_tx.send(v.wrapping_add(1));
    Json(serde_json::json!({ "ok": true }))
}

#[derive(Deserialize)]
struct TestTalkBody {
    duration_ms: Option<u64>,
}

async fn avatar_test_talk(
    State(ctx): State<AppContext>,
    body: Option<Json<TestTalkBody>>,
) -> Json<serde_json::Value> {
    let dur = body.and_then(|b| b.duration_ms).unwrap_or(1800);
    crate::audio::trigger_test_talk(ctx, dur).await;
    Json(serde_json::json!({ "ok": true }))
}

async fn valorant_refresh(State(ctx): State<AppContext>) -> Json<serde_json::Value> {
    let val = fetch_and_update_valorant(&ctx).await;
    Json(serde_json::json!({ "valorant": val }))
}

#[derive(Deserialize)]
struct ValorantManualBody {
    action: String, // "win" | "loss" | "undo_win" | "undo_loss" | "set"
    rr_delta: Option<i32>,
    tier_id: Option<u32>,
    tier_name: Option<String>,
    rr: Option<i32>,
}

async fn valorant_manual(
    State(ctx): State<AppContext>,
    Json(body): Json<ValorantManualBody>,
) -> Json<serde_json::Value> {
    let out = {
        let mut s = ctx.state.write().await;
        match body.action.as_str() {
            "win" => {
                let d = body.rr_delta.unwrap_or(18);
                s.valorant.session_wins = s.valorant.session_wins.saturating_add(1);
                s.valorant.session_rr_delta = s.valorant.session_rr_delta.saturating_add(d);
                s.valorant.last_change = d;
                s.valorant.rr = (s.valorant.rr + d).clamp(0, 999);
                s.valorant.status = "ok".to_string();
            }
            "loss" => {
                let d = body.rr_delta.unwrap_or(-16);
                s.valorant.session_losses = s.valorant.session_losses.saturating_add(1);
                s.valorant.session_rr_delta = s.valorant.session_rr_delta.saturating_add(d);
                s.valorant.last_change = d;
                s.valorant.rr = (s.valorant.rr + d).max(0);
                s.valorant.status = "ok".to_string();
            }
            "undo_win" => {
                s.valorant.session_wins = s.valorant.session_wins.saturating_sub(1);
            }
            "undo_loss" => {
                s.valorant.session_losses = s.valorant.session_losses.saturating_sub(1);
            }
            "set" => {
                if let Some(id) = body.tier_id {
                    s.valorant.tier_id = id;
                    s.valorant.icon_url = format!("/api/valorant/badge/{id}");
                }
                if let Some(name) = body.tier_name {
                    s.valorant.tier_name = name;
                }
                if let Some(rr) = body.rr {
                    s.valorant.rr = rr.clamp(0, 1500);
                }
                s.valorant.status = "ok".to_string();
                s.valorant.last_error = None;
            }
            _ => {}
        }
        s.valorant.clone()
    };
    ctx.broadcast(WsMessage::Valorant(out.clone()));
    ctx.persist_session().await;
    Json(serde_json::json!({ "valorant": out }))
}

async fn valorant_reset_session(State(ctx): State<AppContext>) -> Json<serde_json::Value> {
    let out = {
        let mut s = ctx.state.write().await;
        s.valorant.session_wins = 0;
        s.valorant.session_losses = 0;
        s.valorant.session_rr_delta = 0;
        s.valorant.clone()
    };
    ctx.broadcast(WsMessage::Valorant(out.clone()));
    ctx.persist_session().await;
    Json(serde_json::json!({ "valorant": out }))
}

async fn valorant_badge_svg(Path(tier_id): Path<u32>) -> Response {
    if let Some(png) = crate::valorant::embedded_valorant_badge_png(tier_id) {
        return (
            [
                (header::CONTENT_TYPE, "image/png"),
                (header::CACHE_CONTROL, "public, max-age=86400"),
            ],
            png,
        )
            .into_response();
    }
    (
        [
            (header::CONTENT_TYPE, "image/svg+xml; charset=utf-8"),
            (header::CACHE_CONTROL, "public, max-age=86400"),
        ],
        render_rank_svg(tier_id),
    )
        .into_response()
}

async fn tiktok_gifts_get(State(ctx): State<AppContext>) -> Json<crate::gifts::GiftCatalog> {
    Json(crate::gifts::load_catalog(&ctx.data_dir))
}

async fn tiktok_gifts_refresh(
    State(ctx): State<AppContext>,
) -> Result<Json<crate::gifts::GiftCatalog>, (StatusCode, String)> {
    let room_id = ctx.state.read().await.tiktok_room_id.clone();
    let catalog = crate::gifts::refresh_catalog(&ctx.http_client, &ctx.data_dir, room_id.as_deref())
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, e))?;
    Ok(Json(catalog))
}

#[derive(Deserialize)]
struct MlbbManualBody {
    action: String, // "win" | "loss" | "undo_win" | "undo_loss" | "set"
    stars: Option<i32>,
    tier_id: Option<u32>,
    division: Option<String>,
    peak_tier_name: Option<String>,
    session_wins: Option<u32>,
    session_losses: Option<u32>,
    session_star_delta: Option<i32>,
}

async fn mlbb_manual(
    State(ctx): State<AppContext>,
    Json(body): Json<MlbbManualBody>,
) -> Json<serde_json::Value> {
    let out = {
        let mut s = ctx.state.write().await;
        match body.action.as_str() {
            "win" => crate::mlbb::apply_match_result(&mut s.mlbb, true, body.stars.unwrap_or(1)),
            "loss" => crate::mlbb::apply_match_result(&mut s.mlbb, false, body.stars.unwrap_or(1)),
            "undo_win" => s.mlbb.session_wins = s.mlbb.session_wins.saturating_sub(1),
            "undo_loss" => s.mlbb.session_losses = s.mlbb.session_losses.saturating_sub(1),
            "set" => {
                let tier = body.tier_id.unwrap_or(s.mlbb.tier_id);
                let stars = body.stars.unwrap_or(s.mlbb.stars);
                crate::mlbb::set_manual_rank(
                    &mut s.mlbb,
                    tier,
                    body.division,
                    stars,
                    body.peak_tier_name,
                );
                crate::mlbb::set_manual_wl(
                    &mut s.mlbb,
                    body.session_wins,
                    body.session_losses,
                    body.session_star_delta,
                );
            }
            _ => {}
        }
        s.mlbb.clone()
    };
    ctx.broadcast(WsMessage::Mlbb(out.clone()));
    ctx.persist_session().await;
    Json(serde_json::json!({ "mlbb": out }))
}

async fn mlbb_sync(State(ctx): State<AppContext>) -> Json<serde_json::Value> {
    let out = crate::mlbb::sync_mlbb(&ctx).await;
    Json(serde_json::json!({ "mlbb": out }))
}

#[derive(Deserialize)]
struct MlbbSendVcBody {
    role_id: String,
    server_id: String,
}

async fn mlbb_auth_send_vc(
    State(ctx): State<AppContext>,
    Json(body): Json<MlbbSendVcBody>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let msg = crate::mlbb::send_otp_code(&ctx, &body.role_id, &body.server_id)
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, e))?;
    Ok(Json(serde_json::json!({ "ok": true, "message": msg })))
}

#[derive(Deserialize)]
struct MlbbLoginBody {
    role_id: String,
    server_id: String,
    code: String,
}

async fn mlbb_auth_login(
    State(ctx): State<AppContext>,
    Json(body): Json<MlbbLoginBody>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let out = crate::mlbb::login_with_otp(&ctx, &body.role_id, &body.server_id, &body.code)
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    Ok(Json(serde_json::json!({ "ok": true, "mlbb": out })))
}

async fn mlbb_auth_logout(State(ctx): State<AppContext>) -> Json<serde_json::Value> {
    let out = crate::mlbb::logout_mlbb(&ctx).await;
    Json(serde_json::json!({ "ok": true, "mlbb": out }))
}

async fn mlbb_reset_session(State(ctx): State<AppContext>) -> Json<serde_json::Value> {
    let out = {
        let mut s = ctx.state.write().await;
        s.mlbb.session_wins = 0;
        s.mlbb.session_losses = 0;
        s.mlbb.session_star_delta = 0;
        s.mlbb.clone()
    };
    ctx.broadcast(WsMessage::Mlbb(out.clone()));
    ctx.persist_session().await;
    Json(serde_json::json!({ "mlbb": out }))
}

async fn mlbb_badge_svg(Path(tier_id): Path<u32>) -> Response {
    if let Some(png) = crate::mlbb::embedded_mlbb_badge_png(tier_id) {
        return (
            [
                (header::CONTENT_TYPE, "image/png"),
                (header::CACHE_CONTROL, "public, max-age=60, must-revalidate"),
            ],
            png,
        )
            .into_response();
    }
    (
        [
            (header::CONTENT_TYPE, "image/svg+xml; charset=utf-8"),
            (header::CACHE_CONTROL, "public, max-age=60, must-revalidate"),
        ],
        crate::mlbb::render_mlbb_badge_svg(tier_id),
    )
        .into_response()
}

#[derive(Deserialize)]
struct SimulatorFireBody {
    event: String,
    user: Option<String>,
    gift_name: Option<String>,
    count: Option<u64>,
    diamonds: Option<u64>,
    months: Option<u64>,
}

async fn simulator_fire(
    State(ctx): State<AppContext>,
    Json(body): Json<SimulatorFireBody>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    trigger_simulated_event(
        &ctx,
        &body.event,
        body.user,
        body.gift_name,
        body.count,
        body.diamonds,
        body.months,
    )
    .await
    .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

#[derive(Deserialize)]
struct SimulatorAutoBody {
    enabled: bool,
    interval_ms: Option<u64>,
}

async fn simulator_auto(
    State(ctx): State<AppContext>,
    Json(body): Json<SimulatorAutoBody>,
) -> Json<serde_json::Value> {
    if body.enabled {
        start_auto_sim(ctx, body.interval_ms.unwrap_or(2600)).await;
    } else {
        stop_auto_sim(&ctx).await;
    }
    Json(serde_json::json!({ "running": body.enabled }))
}

#[derive(Deserialize)]
struct SimulatorLikesMultiBody {
    users_count: Option<usize>,
    min_likes: Option<u64>,
    max_likes: Option<u64>,
}

async fn simulator_likes_multi(
    State(ctx): State<AppContext>,
    body: Option<Json<SimulatorLikesMultiBody>>,
) -> Json<serde_json::Value> {
    let default_n = {
        let cfg = ctx.config.read().await;
        cfg.likes.top_likers_count.max(5) as usize
    };
    let (users_count, min_likes, max_likes) = match body {
        Some(Json(b)) => (
            b.users_count.unwrap_or(default_n),
            b.min_likes.unwrap_or(25),
            b.max_likes.unwrap_or(320),
        ),
        None => (default_n, 25, 320),
    };
    let simulated_users = simulate_multi_likes(&ctx, users_count, min_likes, max_likes).await;
    Json(serde_json::json!({ "ok": true, "users": simulated_users }))
}

async fn upload_asset(
    State(ctx): State<AppContext>,
    Path(kind_str): Path<String>,
    mut multipart: Multipart,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let kind = match kind_str.as_str() {
        "image" => AssetKind::Image,
        "sound" => AssetKind::Sound,
        _ => return Err((StatusCode::BAD_REQUEST, "Invalid asset kind".to_string())),
    };

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, format!("Upload error: {e}")))?
    {
        if let Some(orig_name) = field.file_name().map(|s| s.to_string()) {
            let bytes = field
                .bytes()
                .await
                .map_err(|e| (StatusCode::BAD_REQUEST, format!("Read error: {e}")))?;
            let filename = validate_and_save_asset(&ctx.data_dir, kind, &orig_name, &bytes)
                .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
            return Ok(Json(serde_json::json!({
                "filename": filename,
                "url": format!("/api/assets/{filename}")
            })));
        }
    }

    Err((StatusCode::BAD_REQUEST, "No file field found in upload".to_string()))
}

async fn serve_asset(
    State(ctx): State<AppContext>,
    Path(filename): Path<String>,
) -> Response {
    if !is_safe_filename(&filename) {
        return (StatusCode::BAD_REQUEST, "Invalid filename").into_response();
    }
    let path = assets_dir(&ctx.data_dir).join(&filename);
    match tokio::fs::read(&path).await {
        Ok(bytes) => {
            let mime = mime_for_filename(&filename);
            (
                [
                    (header::CONTENT_TYPE, mime),
                    (header::CACHE_CONTROL, "public, max-age=3600"),
                ],
                bytes,
            )
                .into_response()
        }
        Err(_) => (StatusCode::NOT_FOUND, "Not found").into_response(),
    }
}

async fn serve_default_sound(Path(event): Path<String>) -> Response {
    let wav = synthesize_default_sound(&event);
    (
        [
            (header::CONTENT_TYPE, "audio/wav"),
            (header::CACHE_CONTROL, "public, max-age=86400"),
        ],
        wav,
    )
        .into_response()
}

#[derive(Deserialize)]
struct UpdateCheckQuery {
    edition: Option<String>,
}

async fn update_check(
    State(ctx): State<AppContext>,
    axum::extract::Query(q): axum::extract::Query<UpdateCheckQuery>,
) -> Json<crate::updater::UpdateCheckResult> {
    let edition = q.edition.as_deref().unwrap_or("slint");
    Json(crate::updater::check_github_release_for(&ctx, edition).await)
}

async fn logs_recent(State(ctx): State<AppContext>) -> Json<serde_json::Value> {
    Json(crate::logging::read_recent_logs(&ctx.data_dir, 200))
}

async fn logs_open(State(ctx): State<AppContext>) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let dir = crate::logging::active_logs_dir(&ctx.data_dir);
    crate::logging::open_folder_in_os(&dir).map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(serde_json::json!({ "logs_dir": dir.to_string_lossy().to_string() })))
}

async fn events_clear(State(ctx): State<AppContext>) -> Json<serde_json::Value> {
    {
        let mut s = ctx.state.write().await;
        s.recent_events.clear();
    }
    ctx.broadcast(WsMessage::EventsCleared);
    Json(serde_json::json!({ "ok": true }))
}

#[derive(Deserialize)]
struct TtsQuery {
    text: String,
    lang: Option<String>,
    voice: Option<String>,
}

async fn tts_speak(
    State(ctx): State<AppContext>,
    axum::extract::Query(q): axum::extract::Query<TtsQuery>,
) -> Response {
    let lang = q.lang.as_deref().unwrap_or("id");
    let voice = q.voice.as_deref().unwrap_or("default");
    match crate::tts::synthesize_tts_mp3_with_voice(&ctx.http_client, &q.text, lang, voice).await {
        Ok(bytes) => (
            [
                (header::CONTENT_TYPE, "audio/mpeg"),
                (header::CACHE_CONTROL, "public, max-age=300"),
            ],
            bytes,
        )
            .into_response(),
        Err(e) => {
            tracing::warn!("TTS synthesis failed: {e}");
            (StatusCode::SERVICE_UNAVAILABLE, e).into_response()
        }
    }
}

async fn audio_outputs() -> Json<serde_json::Value> {
    let (devices, default_device) = crate::audio::list_output_devices();
    Json(serde_json::json!({
        "devices": devices,
        "default_device": default_device,
    }))
}

async fn tts_status(State(ctx): State<AppContext>) -> Json<crate::tts_player::TtsPlayerStatus> {
    Json(ctx.tts_player.status())
}

#[derive(Deserialize)]
struct TtsPlayBody {
    text: String,
    lang: Option<String>,
    voice: Option<String>,
    volume: Option<f32>,
    rate: Option<f32>,
    output_device: Option<String>,
    bypass_pause: Option<bool>,
}

async fn tts_play(
    State(ctx): State<AppContext>,
    Json(body): Json<TtsPlayBody>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let cfg = ctx.config.read().await.tts.clone();
    let job = crate::tts_player::TtsSpeakJob {
        text: body.text,
        lang: body.lang.unwrap_or(cfg.comment_tts_lang),
        voice: body.voice.unwrap_or(cfg.comment_tts_voice),
        volume: body.volume.unwrap_or(cfg.comment_tts_volume),
        rate: body.rate.unwrap_or(cfg.comment_tts_rate),
        output_device: body.output_device.or(Some(cfg.comment_tts_output_device)),
        bypass_pause: body.bypass_pause.unwrap_or(true),
    };
    ctx.tts_player
        .enqueue(job, 0)
        .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    Ok(Json(serde_json::json!({ "ok": true, "status": ctx.tts_player.status() })))
}

#[derive(Deserialize)]
struct TtsPauseBody {
    paused: bool,
}

async fn tts_pause(
    State(ctx): State<AppContext>,
    Json(body): Json<TtsPauseBody>,
) -> Json<crate::tts_player::TtsPlayerStatus> {
    ctx.tts_player.set_paused(body.paused);
    Json(ctx.tts_player.status())
}

async fn tts_clear(State(ctx): State<AppContext>) -> Json<crate::tts_player::TtsPlayerStatus> {
    ctx.tts_player.clear();
    Json(ctx.tts_player.status())
}

async fn ws_handler(
    ws: WebSocketUpgrade,
    State(ctx): State<AppContext>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_ws(socket, ctx))
}

async fn handle_ws(socket: WebSocket, ctx: AppContext) {
    let (mut sender, mut receiver) = socket.split();
    let mut rx = ctx.ws_tx.subscribe();

    // Send initial snapshot immediately, followed by accumulated gifters snapshot
    let snap = ctx.snapshot_message().await;
    if let Ok(json) = serde_json::to_string(&snap) {
        if sender.send(Message::Text(json.into())).await.is_err() {
            return;
        }
    }
    let gifters_snap = WsMessage::Gifters(ctx.gifters.read().await.snapshot(50));
    if let Ok(json) = serde_json::to_string(&gifters_snap) {
        let _ = sender.send(Message::Text(json.into())).await;
    }

    let send_task = tokio::spawn(async move {
        loop {
            match rx.recv().await {
                Ok(msg) => {
                    if let Ok(json) = serde_json::to_string(&msg) {
                        if sender.send(Message::Text(json.into())).await.is_err() {
                            break;
                        }
                    }
                }
                Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                Err(_) => break,
            }
        }
    });

    while let Some(Ok(msg)) = receiver.next().await {
        if matches!(msg, Message::Close(_)) {
            break;
        }
    }

    send_task.abort();
}

async fn music_state(State(ctx): State<AppContext>) -> Json<crate::music::MusicState> {
    let s = ctx.state.read().await;
    Json(s.music.clone())
}

#[derive(Deserialize)]
struct MusicSearchQuery {
    q: String,
    limit: Option<usize>,
}

async fn music_search(
    State(ctx): State<AppContext>,
    axum::extract::Query(params): axum::extract::Query<MusicSearchQuery>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let query = params.q.trim();
    if query.is_empty() {
        return Ok(Json(serde_json::json!({ "results": [] })));
    }
    let max_dur = ctx.config.read().await.music.max_duration_secs;
    // Direct YouTube/Spotify URL resolves immediately as single result; plain text returns multi candidates!
    if crate::music_resolver::extract_youtube_video_id(query).is_some()
        || crate::music_resolver::extract_spotify_track_id(query).is_some()
    {
        let cache = crate::music_resolver::SearchCache::default();
        let track = crate::music_resolver::resolve_request_query(&ctx.http_client, &cache, query, max_dur)
            .await
            .map_err(|e| (StatusCode::BAD_GATEWAY, e))?;
        return Ok(Json(serde_json::json!({
            "results": [{
                "video_id": track.video_id,
                "title": track.title,
                "artist": track.artist,
                "duration_secs": track.duration_secs.unwrap_or(0),
                "cover_url": track.cover_url,
                "source": track.source,
            }]
        })));
    }
    let items = crate::music_resolver::search_youtube_candidates(
        &ctx.http_client,
        query,
        max_dur,
        params.limit.unwrap_or(8),
    )
    .await
    .map_err(|e| (StatusCode::BAD_GATEWAY, e))?;
    let json_items: Vec<serde_json::Value> = items
        .into_iter()
        .map(|t| {
            serde_json::json!({
                "video_id": t.video_id,
                "title": t.title,
                "artist": t.artist,
                "duration_secs": t.duration_secs.unwrap_or(0),
                "cover_url": t.cover_url,
                "source": t.source,
            })
        })
        .collect();
    Ok(Json(serde_json::json!({ "results": json_items })))
}

#[derive(Deserialize)]
struct MusicRequestBody {
    query: String,
    user: Option<String>,
    role: Option<String>,
    bypass: Option<bool>,
}

async fn music_request(
    State(ctx): State<AppContext>,
    Json(body): Json<MusicRequestBody>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let user = body
        .user
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Host");
    let mut roles = match body.role.as_deref() {
        Some(r) => crate::music::ViewerRoles::from_role_key(r),
        None => crate::music::ViewerRoles::from_role_key("host"),
    };
    let max_rank = ctx.config.read().await.music.top_gifter_max_rank.clamp(1, 20) as usize;
    if ctx.gifters.read().await.is_top_gifter_in_rank(user, max_rank) {
        roles.is_top_gifter = true;
    }
    let bypass = body.bypass.unwrap_or(body.role.is_none());
    let msg = crate::aeri::handle_song_request(&ctx, user, &roles, &body.query, bypass, bypass)
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    Ok(Json(serde_json::json!({ "ok": true, "message": msg })))
}

#[derive(Deserialize)]
struct MusicControlBody {
    action: String,
    value: Option<f64>,
    to: Option<usize>,
    id: Option<String>,
}

async fn music_control(
    State(ctx): State<AppContext>,
    Json(body): Json<MusicControlBody>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    use crate::aeri::AeriCommand;
    let action_low = body.action.trim().to_ascii_lowercase();
    let aeri_connected = ctx.state.read().await.music.aeri_connected;

    if !aeri_connected {
        match action_low.as_str() {
            "toggle" | "next" | "skip" | "prev" | "seek" | "volume" | "stop" => {
                crate::aeri::handle_builtin_control(&ctx, &action_low, body.value)
                    .await
                    .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
                return Ok(Json(serde_json::json!({ "ok": true, "mode": "builtin" })));
            }
            "remove" => {
                let idx = body.value.unwrap_or(0.0).max(0.0) as usize;
                let mut tracker = ctx.music_tracker.write().await;
                if let Some(removed) = tracker.remove_local_request(idx) {
                    tracker.remove_requester_for(&removed.id);
                }
                drop(tracker);
                crate::aeri::sync_local_queues_to_state(&ctx).await;
                return Ok(Json(serde_json::json!({ "ok": true, "mode": "builtin" })));
            }
            "move" => {
                let from = body.value.unwrap_or(0.0).max(0.0) as usize;
                let to = body.to.unwrap_or(0);
                crate::aeri::handle_reorder_queue(&ctx, from, to)
                    .await
                    .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
                return Ok(Json(serde_json::json!({ "ok": true, "mode": "builtin" })));
            }
            "jump" => {
                let idx = body.value.unwrap_or(0.0).max(0.0) as usize;
                let target = ctx.music_tracker.write().await.remove_local_request(idx);
                if let Some(t) = target {
                    let _ = crate::aeri::play_track_builtin(&ctx, t).await;
                }
                return Ok(Json(serde_json::json!({ "ok": true, "mode": "builtin" })));
            }
            _ => {}
        }
    }

    let cmd = match action_low.as_str() {
        "toggle" => AeriCommand::Toggle,
        "next" | "skip" => AeriCommand::Next,
        "prev" => AeriCommand::Prev,
        "like" => AeriCommand::Like,
        "dislike" => AeriCommand::Dislike,
        "shuffle" => AeriCommand::Shuffle,
        "repeat" => AeriCommand::Repeat,
        "seek" => AeriCommand::Seek(body.value.unwrap_or(0.0)),
        "volume" => AeriCommand::SetVolume(body.value.unwrap_or(1.0) as f32),
        "jump" => AeriCommand::Jump {
            index: body.value.unwrap_or(0.0).max(0.0) as usize,
            id: body.id.clone(),
        },
        "remove" => {
            if let Some(ref vid) = body.id {
                ctx.music_tracker.write().await.remove_requester_for(vid);
            }
            AeriCommand::Remove {
                index: body.value.unwrap_or(0.0).max(0.0) as usize,
                id: body.id,
            }
        }
        "move" => AeriCommand::Move {
            from: body.value.unwrap_or(0.0).max(0.0) as usize,
            to: body.to.unwrap_or(0),
            id: body.id,
        },
        other => return Err((StatusCode::BAD_REQUEST, format!("Unknown music action: {other}"))),
    };
    ctx.aeri_cmd_tx
        .send(cmd)
        .await
        .map_err(|_| (StatusCode::SERVICE_UNAVAILABLE, "Aeri worker unavailable".to_string()))?;
    Ok(Json(serde_json::json!({ "ok": true, "mode": "aeri" })))
}

#[derive(Deserialize)]
struct MusicReorderBody {
    from: usize,
    to: usize,
}

async fn music_reorder(
    State(ctx): State<AppContext>,
    Json(body): Json<MusicReorderBody>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    crate::aeri::handle_reorder_queue(&ctx, body.from, body.to)
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

#[derive(Deserialize)]
struct MusicUpBody {
    index: Option<usize>,
    user: Option<String>,
    role: Option<String>,
    bypass: Option<bool>,
}

async fn music_up(
    State(ctx): State<AppContext>,
    Json(body): Json<MusicUpBody>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let user = body
        .user
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Host");
    let mut roles = match body.role.as_deref() {
        Some(r) => crate::music::ViewerRoles::from_role_key(r),
        None => crate::music::ViewerRoles::from_role_key("host"),
    };
    let max_rank = ctx.config.read().await.music.top_gifter_max_rank.clamp(1, 20) as usize;
    if ctx.gifters.read().await.is_top_gifter_in_rank(user, max_rank) {
        roles.is_top_gifter = true;
    }
    let bypass = body.bypass.unwrap_or(body.role.is_none());
    let msg = crate::aeri::handle_up_command(&ctx, user, &roles, body.index, bypass, bypass)
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    Ok(Json(serde_json::json!({ "ok": true, "message": msg })))
}

#[derive(Deserialize)]
struct PlaylistAddBody {
    query: String,
    video_id: Option<String>,
    title: Option<String>,
    artist: Option<String>,
    duration_secs: Option<u64>,
    cover_url: Option<String>,
}

async fn music_playlist_add(
    State(ctx): State<AppContext>,
    Json(body): Json<PlaylistAddBody>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let track = if let (Some(vid), Some(title)) = (body.video_id.filter(|s| crate::music_resolver::is_valid_video_id(s)), body.title.filter(|s| !s.trim().is_empty())) {
        crate::music::MusicTrack {
            id: vid,
            index: None,
            title: title.trim().to_string(),
            artist: body.artist.unwrap_or_else(|| "YouTube".to_string()),
            album: None,
            cover_url: body.cover_url,
            duration_secs: body.duration_secs.unwrap_or(0),
            requested_by: None,
            requester_role: None,
            from_gift: false,
            is_request: false,
            boosted: false,
        }
    } else {
        let max_dur = ctx.config.read().await.music.max_duration_secs;
        let cache = crate::music_resolver::SearchCache::default();
        let resolved = crate::music_resolver::resolve_request_query(&ctx.http_client, &cache, &body.query, max_dur)
            .await
            .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
        crate::music::MusicTrack {
            id: resolved.video_id,
            index: None,
            title: resolved.title,
            artist: resolved.artist,
            album: None,
            cover_url: resolved.cover_url,
            duration_secs: resolved.duration_secs.unwrap_or(0),
            requested_by: None,
            requester_role: None,
            from_gift: false,
            is_request: false,
            boosted: false,
        }
    };

    let title = track.title.clone();
    ctx.music_tracker.write().await.push_local_playlist(track);
    let (aeri_conn, has_current) = {
        let s = ctx.state.read().await;
        (s.music.aeri_connected, s.music.current.is_some() && s.music.playing)
    };
    if !aeri_conn && !has_current && ctx.config.read().await.music.builtin_player_enabled {
        let _ = crate::aeri::advance_builtin_queue(&ctx).await;
    } else {
        crate::aeri::sync_local_queues_to_state(&ctx).await;
    }
    Ok(Json(serde_json::json!({ "ok": true, "title": title })))
}

#[derive(Deserialize)]
struct PlaylistRemoveBody {
    index: usize,
}

async fn music_playlist_remove(
    State(ctx): State<AppContext>,
    Json(body): Json<PlaylistRemoveBody>,
) -> Json<serde_json::Value> {
    ctx.music_tracker.write().await.remove_local_playlist(body.index);
    crate::aeri::sync_local_queues_to_state(&ctx).await;
    Json(serde_json::json!({ "ok": true }))
}

#[derive(Deserialize)]
struct PlayerEventBody {
    track_id: Option<String>,
    playing: Option<bool>,
    position_secs: Option<u64>,
    duration_secs: Option<u64>,
    ended: Option<bool>,
}

async fn music_player_event(
    State(ctx): State<AppContext>,
    Json(body): Json<PlayerEventBody>,
) -> Json<serde_json::Value> {
    let aeri_conn = ctx.state.read().await.music.aeri_connected;
    if !aeri_conn {
        ctx.music_player.apply_web_player_event(
            body.track_id,
            body.playing.unwrap_or(false),
            body.position_secs.unwrap_or(0),
            body.duration_secs.unwrap_or(0),
            body.ended.unwrap_or(false),
        );
        if body.ended.unwrap_or(false) {
            let _ = ctx.music_player.take_ended_track();
            let _ = crate::aeri::advance_builtin_queue(&ctx).await;
        } else {
            let snap = {
                let mut s = ctx.state.write().await;
                let ps = ctx.music_player.snapshot();
                s.music.playing = ps.playing;
                s.music.position_secs = ps.position_secs;
                if ps.duration_secs > 0 {
                    s.music.duration_secs = ps.duration_secs;
                }
                if !ps.ytdlp_available {
                    s.music.player_source = "web".to_string();
                }
                s.music.updated_at = Some(chrono::Utc::now());
                s.music.clone()
            };
            ctx.broadcast(WsMessage::Music(snap));
        }
    }
    Json(serde_json::json!({ "ok": true }))
}

async fn music_ytdlp_download(
    State(ctx): State<AppContext>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    ctx.music_player.set_ytdlp_status(false, "downloading", None);
    crate::aeri::set_music_feedback(&ctx, "Mengunduh yt-dlp resmi dari GitHub...", false).await;
    match crate::music_player::download_ytdlp(&ctx.http_client, &ctx.data_dir).await {
        Ok(path) => {
            ctx.music_player.set_ytdlp_status(true, "ready", None);
            crate::aeri::set_music_feedback(
                &ctx,
                format!("yt-dlp siap dipakai ({}). Built-in Player aktif!", path.file_name().unwrap_or_default().to_string_lossy()),
                false,
            )
            .await;
            Ok(Json(serde_json::json!({ "ok": true, "path": path.to_string_lossy() })))
        }
        Err(e) => {
            ctx.music_player.set_ytdlp_status(false, "error", Some(e.clone()));
            crate::aeri::set_music_feedback(&ctx, &e, true).await;
            Err((StatusCode::BAD_GATEWAY, e))
        }
    }
}

async fn music_reconnect(State(ctx): State<AppContext>) -> Json<serde_json::Value> {
    let v = *ctx.aeri_reload_tx.borrow();
    let _ = ctx.aeri_reload_tx.send(v.wrapping_add(1));
    Json(serde_json::json!({ "ok": true }))
}

async fn gifters_get(State(ctx): State<AppContext>) -> Json<crate::gifters::GiftersSnapshot> {
    let snap = ctx.gifters.read().await.snapshot(100);
    Json(snap)
}

#[derive(Deserialize)]
struct GiftersAdjustBody {
    user: String,
    coins: Option<u64>,
    count: Option<u64>,
    gift_name: Option<String>,
    remove: Option<bool>,
}

async fn gifters_adjust(
    State(ctx): State<AppContext>,
    Json(body): Json<GiftersAdjustBody>,
) -> Json<crate::gifters::GiftersSnapshot> {
    let (snap, top_name) = {
        let mut g = ctx.gifters.write().await;
        if body.remove.unwrap_or(false) {
            g.remove_user(&body.user);
        } else {
            g.record_gift(
                &body.user,
                body.gift_name.as_deref().or(Some("Gift")),
                body.coins.unwrap_or(10),
                body.count.unwrap_or(1),
                false,
            );
        }
        g.save_to_dir(&ctx.data_dir);
        let snap = g.snapshot(100);
        let top = snap.top_gifter_no1.as_ref().map(|r| r.user.clone());
        (snap, top)
    };
    ctx.broadcast(WsMessage::Gifters(snap.clone()));
    let music_snap = {
        let mut s = ctx.state.write().await;
        s.music.top_gifter_name = top_name;
        s.music.clone()
    };
    ctx.broadcast(WsMessage::Music(music_snap));
    Json(snap)
}

async fn gifters_simulate(State(ctx): State<AppContext>) -> Json<crate::gifters::GiftersSnapshot> {
    let (snap, top_name) = {
        let mut g = ctx.gifters.write().await;
        g.simulate_batch();
        let snap = g.snapshot(100);
        let top = snap.top_gifter_no1.as_ref().map(|r| r.user.clone());
        (snap, top)
    };
    ctx.broadcast(WsMessage::Gifters(snap.clone()));
    let music_snap = {
        let mut s = ctx.state.write().await;
        s.music.top_gifter_name = top_name;
        s.music.clone()
    };
    ctx.broadcast(WsMessage::Music(music_snap));
    Json(snap)
}

async fn gifters_clear_sim(State(ctx): State<AppContext>) -> Json<crate::gifters::GiftersSnapshot> {
    let (snap, top_name) = {
        let mut g = ctx.gifters.write().await;
        g.clear_simulated();
        let snap = g.snapshot(100);
        let top = snap.top_gifter_no1.as_ref().map(|r| r.user.clone());
        (snap, top)
    };
    ctx.broadcast(WsMessage::Gifters(snap.clone()));
    let music_snap = {
        let mut s = ctx.state.write().await;
        s.music.top_gifter_name = top_name;
        s.music.clone()
    };
    ctx.broadcast(WsMessage::Music(music_snap));
    Json(snap)
}

async fn gifters_reset(State(ctx): State<AppContext>) -> Json<crate::gifters::GiftersSnapshot> {
    let snap = {
        let mut g = ctx.gifters.write().await;
        g.clear_all();
        g.save_to_dir(&ctx.data_dir);
        g.snapshot(100)
    };
    ctx.broadcast(WsMessage::Gifters(snap.clone()));
    let music_snap = {
        let mut s = ctx.state.write().await;
        s.music.top_gifter_name = None;
        s.music.clone()
    };
    ctx.broadcast(WsMessage::Music(music_snap));
    Json(snap)
}

async fn reports_get(State(ctx): State<AppContext>) -> Json<crate::reports::ReportsSummary> {
    let summary = ctx.reports.read().await.summary();
    Json(summary)
}

async fn reports_reset_today(State(ctx): State<AppContext>) -> Json<crate::reports::ReportsSummary> {
    let summary = {
        let mut rep = ctx.reports.write().await;
        rep.reset_today();
        rep.save_to_dir(&ctx.data_dir);
        rep.summary()
    };
    ctx.broadcast(WsMessage::Reports(summary.clone()));
    Json(summary)
}

async fn pip_log_get(State(ctx): State<AppContext>) -> Json<crate::config::PipLogConfig> {
    let cfg = ctx.config.read().await;
    Json(cfg.pip_log.clone())
}

#[derive(Deserialize)]
struct PipLogPatch {
    open: Option<bool>,
    pinned: Option<bool>,
    x: Option<i32>,
    y: Option<i32>,
    width: Option<u32>,
    height: Option<u32>,
    opacity: Option<f32>,
    transparent_bg: Option<bool>,
    filter: Option<String>,
    filter_mode: Option<String>,
    filter_kinds: Option<Vec<String>>,
    font_size: Option<u32>,
}

async fn pip_log_update(
    State(ctx): State<AppContext>,
    Json(patch): Json<PipLogPatch>,
) -> Result<Json<crate::config::PipLogConfig>, (StatusCode, String)> {
    let updated = {
        let mut cfg = ctx.config.write().await;
        if let Some(v) = patch.open { cfg.pip_log.open = v; }
        if let Some(v) = patch.pinned { cfg.pip_log.pinned = v; }
        if let Some(v) = patch.x { cfg.pip_log.x = v; }
        if let Some(v) = patch.y { cfg.pip_log.y = v; }
        if let Some(v) = patch.width { cfg.pip_log.width = v; }
        if let Some(v) = patch.height { cfg.pip_log.height = v; }
        if let Some(v) = patch.opacity { cfg.pip_log.opacity = v; }
        if let Some(v) = patch.transparent_bg { cfg.pip_log.transparent_bg = v; }
        if let Some(v) = patch.filter { cfg.pip_log.filter = v; }
        if let Some(v) = patch.filter_mode { cfg.pip_log.filter_mode = v; }
        if let Some(v) = patch.filter_kinds { cfg.pip_log.filter_kinds = v; }
        if let Some(v) = patch.font_size { cfg.pip_log.font_size = v; }
        cfg.sanitized();
        cfg.save_to_dir(&ctx.data_dir)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Save failed: {e}")))?;
        cfg.pip_log.clone()
    };
    ctx.broadcast(WsMessage::PipLogUpdated(updated.clone()));
    Ok(Json(updated))
}


