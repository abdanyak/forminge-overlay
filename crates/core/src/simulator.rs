use crate::state::{AlertKind, AppContext, WsMessage};
use rand::Rng;
use std::time::Duration;
use tokio::sync::watch;

const SAMPLE_USERS: &[&str] = &[
    "RizkyGaming",
    "NadiaChan",
    "BudiSantoso",
    "SoraLive",
    "DimasValo",
    "Tasha_ID",
    "KevinGG",
    "AlyaStreams",
    "FajarClutch",
    "MikaVibes",
    "RakaFPS",
    "CitraPlayz",
];

const SAMPLE_GIFTS: &[(&str, u64)] = &[
    ("Rose", 1),
    ("TikTok", 1),
    ("Finger Heart", 5),
    ("Doughnut", 30),
    ("Paper Crane", 99),
    ("Hand Heart", 100),
    ("Galaxy", 1000),
    ("Lion", 29999),
];

fn random_user() -> String {
    let mut rng = rand::rng();
    let idx = rng.random_range(0..SAMPLE_USERS.len());
    SAMPLE_USERS[idx].to_string()
}

pub fn random_gift() -> (&'static str, u64) {
    let mut rng = rand::rng();
    let roll: u8 = rng.random_range(0..100);
    if roll < 45 {
        SAMPLE_GIFTS[rng.random_range(0..3)]
    } else if roll < 80 {
        SAMPLE_GIFTS[rng.random_range(3..6)]
    } else {
        SAMPLE_GIFTS[rng.random_range(6..SAMPLE_GIFTS.len())]
    }
}

pub async fn simulate_multi_likes(
    ctx: &AppContext,
    users_count: usize,
    min_likes: u64,
    max_likes: u64,
) -> usize {
    let total_users = users_count.clamp(1, SAMPLE_USERS.len());
    let lo = min_likes.clamp(1, 50_000);
    let hi = max_likes.max(lo).clamp(1, 50_000);

    // Shuffle indices before any await so rand::rng() isn't held across await points.
    let picks: Vec<(String, u64)> = {
        let mut rng = rand::rng();
        let mut names: Vec<&str> = SAMPLE_USERS.to_vec();
        for i in (1..names.len()).rev() {
            let j = rng.random_range(0..=i);
            names.swap(i, j);
        }
        names
            .into_iter()
            .take(total_users)
            .map(|name| (name.to_string(), rng.random_range(lo..=hi)))
            .collect()
    };

    let fired = picks.len();
    for (name, delta) in picks {
        ctx.handle_like(delta, None, Some(name), true).await;
    }
    fired
}

pub async fn trigger_simulated_event(
    ctx: &AppContext,
    event: &str,
    user: Option<String>,
    gift_name: Option<String>,
    count: Option<u64>,
    diamonds: Option<u64>,
    months: Option<u64>,
) -> Result<(), String> {
    let explicit_user = user
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let u = explicit_user.clone().unwrap_or_else(random_user);

    match event {
        "like" | "like_burst" => {
            let delta = count.unwrap_or(25).clamp(1, 50_000);
            ctx.handle_like(delta, None, Some(u), true).await;
        }
        "like_multi" => {
            let n = count.unwrap_or(6).clamp(1, 12) as usize;
            simulate_multi_likes(ctx, n, 25, 320).await;
        }
        "join" => {
            ctx.handle_social_event(AlertKind::Join, u, None, 1, 0, 0, None, true)
                .await;
        }
        "follow" => {
            ctx.handle_social_event(AlertKind::Follow, u, None, 1, 0, 0, None, true)
                .await;
        }
        "subscribe" | "sub" => {
            let m = months.unwrap_or(1).clamp(1, 120);
            ctx.handle_social_event(AlertKind::Subscribe, u, None, 1, 0, m, None, true)
                .await;
        }
        "share" => {
            ctx.handle_social_event(AlertKind::Share, u, None, 1, 0, 0, None, true)
                .await;
        }
        "gift" => {
            let (default_name, unit_diamonds) = random_gift();
            let gname = gift_name
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| default_name.to_string());
            let cnt = count.unwrap_or(1).clamp(1, 999);
            let total_d = diamonds.unwrap_or(unit_diamonds.saturating_mul(cnt));
            ctx.handle_social_event(
                AlertKind::Gift,
                u,
                Some(gname),
                cnt,
                total_d,
                0,
                None,
                true,
            )
            .await;
        }
        "chat" | "comment" => {
            let text = gift_name
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| "Halo bang, semangat live nya!".to_string());
            ctx.handle_chat(u, text, None, true).await;
        }
        other => return Err(format!("Unknown simulator event: {other}")),
    }

    Ok(())
}

pub async fn start_auto_sim(ctx: AppContext, interval_ms: u64) {
    stop_auto_sim(&ctx).await;
    let (stop_tx, mut stop_rx) = watch::channel(false);
    {
        let mut guard = ctx.sim_stop_tx.write().await;
        *guard = Some(stop_tx);
    }
    {
        let mut state = ctx.state.write().await;
        state.auto_sim_running = true;
    }
    ctx.broadcast(WsMessage::SimStatus { running: true });

    let cadence = Duration::from_millis(interval_ms.clamp(800, 15_000));
    tokio::spawn(async move {
        loop {
            tokio::select! {
                _ = stop_rx.changed() => {
                    if *stop_rx.borrow() {
                        break;
                    }
                }
                _ = tokio::time::sleep(cadence) => {
                    let (pick, rand_likes, rand_gifts) = {
                        let mut rng = rand::rng();
                        (
                            rng.random_range(0..100u8),
                            rng.random_range(12..120u64),
                            rng.random_range(1..5u64),
                        )
                    };
                    let res = match pick {
                        0..=28 => trigger_simulated_event(&ctx, "like", None, None, Some(rand_likes), None, None).await,
                        29..=46 => trigger_simulated_event(&ctx, "join", None, None, None, None, None).await,
                        47..=64 => trigger_simulated_event(&ctx, "follow", None, None, None, None, None).await,
                        65..=76 => trigger_simulated_event(&ctx, "share", None, None, None, None, None).await,
                        77..=88 => trigger_simulated_event(&ctx, "gift", None, None, Some(rand_gifts), None, None).await,
                        _ => trigger_simulated_event(&ctx, "chat", None, None, None, None, None).await,
                    };
                    if let Err(e) = res {
                        tracing::warn!("Auto simulator error: {e}");
                    }
                }
            }
        }
        let mut state = ctx.state.write().await;
        state.auto_sim_running = false;
        ctx.broadcast(WsMessage::SimStatus { running: false });
    });
}

pub async fn stop_auto_sim(ctx: &AppContext) {
    let tx = {
        let mut guard = ctx.sim_stop_tx.write().await;
        guard.take()
    };
    if let Some(tx) = tx {
        let _ = tx.send(true);
    }
    let mut state = ctx.state.write().await;
    state.auto_sim_running = false;
    ctx.broadcast(WsMessage::SimStatus { running: false });
}
