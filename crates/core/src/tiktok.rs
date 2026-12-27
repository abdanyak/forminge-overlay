use crate::state::{AlertKind, AppContext, TikTokStatus, WsMessage};
use piratetok_live_rs::structs::proto::UserIdentity;
use piratetok_live_rs::structs::TikTokLiveEvent;
use piratetok_live_rs::TikTokLive;
use std::time::Duration;
use tokio::sync::watch;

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

async fn set_status(
    ctx: &AppContext,
    status: TikTokStatus,
    username: Option<String>,
    error: Option<String>,
) {
    let room_id = {
        let mut state = ctx.state.write().await;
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
        state.tiktok_error = error.clone();
        state.tiktok_room_id.clone()
    };
    ctx.broadcast(WsMessage::TikTokStatus {
        status,
        username,
        room_id,
        error,
    });
}

pub async fn disconnect(ctx: &AppContext) {
    let tx = {
        let mut guard = ctx.tiktok_stop_tx.write().await;
        guard.take()
    };
    if let Some(tx) = tx {
        let _ = tx.send(true);
    }
    set_status(ctx, TikTokStatus::Disconnected, None, None).await;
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
    let clean = raw_username
        .trim()
        .trim_start_matches('@')
        .to_string();
    if clean.is_empty() {
        return Err("TikTok username cannot be empty".to_string());
    }
    if clean.len() > 64 || clean.contains(char::is_whitespace) || clean.contains('/') {
        return Err("Invalid TikTok username format".to_string());
    }

    // Stop any previous connection
    disconnect(&ctx).await;

    let (stop_tx, mut stop_rx) = watch::channel(false);
    {
        let mut guard = ctx.tiktok_stop_tx.write().await;
        *guard = Some(stop_tx);
    }

    let proxy = {
        let mut cfg = ctx.config.write().await;
        cfg.tiktok.username = clean.clone();
        let _ = cfg.save_to_dir(&ctx.data_dir);
        cfg.tiktok.proxy.clone().filter(|p| !p.trim().is_empty())
    };

    set_status(&ctx, TikTokStatus::Connecting, Some(clean.clone()), None).await;

    tokio::spawn(async move {
        let mut builder = TikTokLive::builder(&clean)
            .timeout(Duration::from_secs(15))
            .heartbeat_interval(Duration::from_secs(10))
            .max_retries(10);

        if let Some(ref p) = proxy {
            builder = builder.proxy(p);
        }

        let stream_res = tokio::select! {
            _ = stop_rx.changed() => {
                set_status(&ctx, TikTokStatus::Disconnected, None, None).await;
                return;
            }
            res = builder.connect() => res,
        };

        let mut stream = match stream_res {
            Ok(s) => s,
            Err(e) => {
                tracing::warn!("TikTok Live connect failed for @{clean}: {e}");
                set_status(
                    &ctx,
                    TikTokStatus::Error,
                    Some(clean.clone()),
                    Some(format!("{e}")),
                )
                .await;
                return;
            }
        };

        set_status(&ctx, TikTokStatus::Connected, Some(clean.clone()), None).await;
        let (total, goal, viewers, top_likers) = {
            let cfg = ctx.config.read().await;
            let mut state = ctx.state.write().await;
            state.clear_simulated_likers();
            let entry = state.push_log("system", format!("@{clean}"), "Connected to TikTok LIVE", false);
            ctx.broadcast(WsMessage::EventLog(entry));
            (state.like_count, cfg.likes.goal, state.viewer_count, state.top_likers.clone())
        };
        ctx.broadcast(WsMessage::Likes {
            total,
            delta: 0,
            goal,
            recent_liker: None,
            top_likers,
            viewer_count: viewers,
        });

        loop {
            let next = tokio::select! {
                _ = stop_rx.changed() => {
                    set_status(&ctx, TikTokStatus::Disconnected, None, None).await;
                    break;
                }
                ev = stream.next_event() => ev,
            };

            match next {
                Ok(event) => handle_tiktok_event(&ctx, &clean, event).await,
                Err(e) => {
                    tracing::info!("TikTok Live stream ended/closed for @{clean}: {e}");
                    if *stop_rx.borrow() {
                        set_status(&ctx, TikTokStatus::Disconnected, None, None).await;
                    } else {
                        set_status(
                            &ctx,
                            TikTokStatus::Error,
                            Some(clean.clone()),
                            Some(format!("Connection closed: {e}")),
                        )
                        .await;
                    }
                    break;
                }
            }
        }
    });

    Ok(())
}

async fn handle_tiktok_event(ctx: &AppContext, clean: &str, event: TikTokLiveEvent) {
    match event {
        TikTokLiveEvent::Like(msg) => {
            let (user, _) = extract_user(&msg.user);
            let delta = (msg.like_count.max(1)) as u64;
            let auth_total = if msg.total_like_count > 0 {
                Some(msg.total_like_count as u64)
            } else {
                None
            };
            ctx.handle_like(delta, auth_total, Some(user), false).await;
        }
        TikTokLiveEvent::Join(msg) => {
            let (user, avatar) = extract_user(&msg.user);
            ctx.handle_social_event(AlertKind::Join, user, None, 1, 0, 0, avatar, false)
                .await;
        }
        TikTokLiveEvent::Follow(msg) => {
            let (user, avatar) = extract_user(&msg.user);
            ctx.handle_social_event(AlertKind::Follow, user, None, 1, 0, 0, avatar, false)
                .await;
        }
        TikTokLiveEvent::Share(msg) => {
            let (user, avatar) = extract_user(&msg.user);
            ctx.handle_social_event(AlertKind::Share, user, None, 1, 0, 0, avatar, false)
                .await;
        }
        TikTokLiveEvent::Gift(msg) => {
            // For streakable gifts, wait until streak ends (`repeat_end == 1`) so we don't spam alerts.
            let is_combo = msg.gift_details.as_ref().is_some_and(|g| g.combo);
            if is_combo && msg.repeat_end == 0 {
                return;
            }
            let (user, avatar) = extract_user(&msg.user);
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
            ctx.handle_social_event(
                AlertKind::Gift,
                user,
                Some(gift_name),
                count,
                total_diamonds,
                0,
                avatar,
                false,
            )
            .await;
        }
        TikTokLiveEvent::Chat(msg) => {
            let (user, avatar) = extract_user(&msg.user);
            ctx.handle_chat(user, msg.comment, avatar, false).await;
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
                (state.like_count, cfg.likes.goal, state.recent_liker.clone(), state.top_likers.clone())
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
        TikTokLiveEvent::Reconnecting {
            attempt,
            max_retries,
            delay_secs,
        } => {
            tracing::warn!(
                "TikTok Live reconnecting for @{clean} ({attempt}/{max_retries}) in {delay_secs}s"
            );
            set_status(
                ctx,
                TikTokStatus::Reconnecting,
                Some(clean.to_string()),
                Some(format!("Reconnecting ({attempt}/{max_retries}) in {delay_secs}s")),
            )
            .await;
        }
        TikTokLiveEvent::LiveEnded(_) => {
            tracing::info!("TikTok Live stream ended for @{clean}");
            set_status(
                ctx,
                TikTokStatus::Disconnected,
                Some(clean.to_string()),
                Some("Live stream ended".to_string()),
            )
            .await;
        }
        TikTokLiveEvent::Disconnected => {
            tracing::warn!("TikTok Live disconnected (max retries reached or closed) for @{clean}");
            set_status(
                ctx,
                TikTokStatus::Error,
                Some(clean.to_string()),
                Some("Connection closed / max retries reached".to_string()),
            )
            .await;
        }
        _ => {}
    }
}
