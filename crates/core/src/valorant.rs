use crate::state::{AppContext, ValorantState, WsMessage};
use chrono::Utc;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};
use std::time::Duration;
use tokio::sync::{mpsc, RwLock};

static TIER_ICONS_CACHE: OnceLock<Arc<RwLock<HashMap<u32, String>>>> = OnceLock::new();

fn icons_cache() -> Arc<RwLock<HashMap<u32, String>>> {
    TIER_ICONS_CACHE
        .get_or_init(|| Arc::new(RwLock::new(HashMap::new())))
        .clone()
}

#[derive(Debug, Deserialize)]
struct MmrV3Response {
    data: Option<MmrV3Data>,
}

#[derive(Debug, Deserialize)]
struct MmrV3Data {
    current: Option<MmrV3Current>,
    peak: Option<MmrV3Peak>,
    seasonal: Option<Vec<MmrV3Season>>,
}

#[derive(Debug, Deserialize)]
struct MmrV3Current {
    tier: Option<MmrTier>,
    #[serde(default)]
    rr: i32,
    #[serde(default)]
    last_change: i32,
    #[serde(default)]
    elo: i64,
}

#[derive(Debug, Deserialize)]
struct MmrV3Peak {
    tier: Option<MmrTier>,
}

#[derive(Debug, Deserialize)]
struct MmrV3Season {
    #[serde(default)]
    wins: u32,
    #[serde(default)]
    games: u32,
}

#[derive(Debug, Deserialize)]
struct MmrTier {
    #[serde(default)]
    id: u32,
    #[serde(default)]
    name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedMmr {
    pub tier_id: u32,
    pub tier_name: String,
    pub rr: i32,
    pub last_change: i32,
    pub elo: i64,
    pub peak_tier_id: u32,
    pub peak_tier_name: String,
    pub act_wins: u32,
    pub act_games: u32,
}

pub fn parse_mmr_v3(raw_json: &str) -> Result<ParsedMmr, String> {
    let parsed: MmrV3Response =
        serde_json::from_str(raw_json).map_err(|e| format!("Invalid HenrikDev JSON: {e}"))?;
    let data = parsed
        .data
        .ok_or_else(|| "Missing `data` object in HenrikDev response".to_string())?;
    let current = data
        .current
        .ok_or_else(|| "Missing `current` MMR data".to_string())?;
    let cur_tier = current.tier.unwrap_or(MmrTier {
        id: 0,
        name: "Unranked".to_string(),
    });
    let peak_tier = data
        .peak
        .and_then(|p| p.tier)
        .unwrap_or(MmrTier {
            id: cur_tier.id,
            name: cur_tier.name.clone(),
        });

    let latest_season = data.seasonal.and_then(|mut list| list.pop());
    let (act_wins, act_games) = latest_season
        .map(|s| (s.wins, s.games))
        .unwrap_or((0, 0));

    Ok(ParsedMmr {
        tier_id: cur_tier.id,
        tier_name: if cur_tier.name.is_empty() {
            "Unranked".to_string()
        } else {
            cur_tier.name
        },
        rr: current.rr,
        last_change: current.last_change,
        elo: current.elo,
        peak_tier_id: peak_tier.id,
        peak_tier_name: if peak_tier.name.is_empty() {
            "Unranked".to_string()
        } else {
            peak_tier.name
        },
        act_wins,
        act_games,
    })
}

pub fn embedded_valorant_badge_png(tier_id: u32) -> Option<&'static [u8]> {
    match tier_id {
        0 => Some(include_bytes!("../assets/valorant/0.png")),
        3 => Some(include_bytes!("../assets/valorant/3.png")),
        4 => Some(include_bytes!("../assets/valorant/4.png")),
        5 => Some(include_bytes!("../assets/valorant/5.png")),
        6 => Some(include_bytes!("../assets/valorant/6.png")),
        7 => Some(include_bytes!("../assets/valorant/7.png")),
        8 => Some(include_bytes!("../assets/valorant/8.png")),
        9 => Some(include_bytes!("../assets/valorant/9.png")),
        10 => Some(include_bytes!("../assets/valorant/10.png")),
        11 => Some(include_bytes!("../assets/valorant/11.png")),
        12 => Some(include_bytes!("../assets/valorant/12.png")),
        13 => Some(include_bytes!("../assets/valorant/13.png")),
        14 => Some(include_bytes!("../assets/valorant/14.png")),
        15 => Some(include_bytes!("../assets/valorant/15.png")),
        16 => Some(include_bytes!("../assets/valorant/16.png")),
        17 => Some(include_bytes!("../assets/valorant/17.png")),
        18 => Some(include_bytes!("../assets/valorant/18.png")),
        19 => Some(include_bytes!("../assets/valorant/19.png")),
        20 => Some(include_bytes!("../assets/valorant/20.png")),
        21 => Some(include_bytes!("../assets/valorant/21.png")),
        22 => Some(include_bytes!("../assets/valorant/22.png")),
        23 => Some(include_bytes!("../assets/valorant/23.png")),
        24 => Some(include_bytes!("../assets/valorant/24.png")),
        25 => Some(include_bytes!("../assets/valorant/25.png")),
        26 => Some(include_bytes!("../assets/valorant/26.png")),
        27 => Some(include_bytes!("../assets/valorant/27.png")),
        _ => None,
    }
}

async fn resolve_tier_icon_url(client: &reqwest::Client, tier_id: u32) -> String {
    if embedded_valorant_badge_png(tier_id).is_some() {
        return format!("/api/valorant/badge/{tier_id}");
    }
    let cache = icons_cache();
    {
        let r = cache.read().await;
        if let Some(url) = r.get(&tier_id) {
            return url.clone();
        }
    }

    if let Ok(resp) = client
        .get("https://valorant-api.com/v1/competitivetiers")
        .send()
        .await
    {
        if let Ok(json) = resp.json::<serde_json::Value>().await {
            if let Some(sets) = json.get("data").and_then(|v| v.as_array()) {
                if let Some(latest) = sets.last() {
                    if let Some(tiers) = latest.get("tiers").and_then(|v| v.as_array()) {
                        let mut w = cache.write().await;
                        for t in tiers {
                            if let (Some(id), Some(icon)) = (
                                t.get("tier").and_then(|v| v.as_u64()),
                                t.get("largeIcon").and_then(|v| v.as_str()),
                            ) {
                                w.insert(id as u32, icon.to_string());
                            }
                        }
                        if let Some(url) = w.get(&tier_id) {
                            return url.clone();
                        }
                    }
                }
            }
        }
    }

    format!("/api/valorant/badge/{tier_id}")
}

pub fn render_rank_svg(tier_id: u32) -> String {
    let (primary, secondary, label) = match tier_id {
        3..=5 => ("#78716c", "#d6d3d1", "I"),
        6..=8 => ("#b45309", "#fcd34d", "B"),
        9..=11 => ("#94a3b8", "#f1f5f9", "S"),
        12..=14 => ("#ca8a04", "#fde047", "G"),
        15..=17 => ("#0d9488", "#5eead4", "P"),
        18..=20 => ("#7c3aed", "#c4b5fd", "D"),
        21..=23 => ("#059669", "#6ee7b7", "A"),
        24..=26 => ("#be123c", "#fda4af", "IM"),
        27 => ("#eab308", "#fef9c3", "R"),
        _ => ("#475569", "#94a3b8", "?"),
    };
    let div = match tier_id {
        3..=26 => format!("{}", ((tier_id - 3) % 3) + 1),
        _ => String::new(),
    };
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 96 96" width="96" height="96">
  <defs>
    <linearGradient id="g" x1="0%" y1="0%" x2="100%" y2="100%">
      <stop offset="0%" stop-color="{secondary}"/>
      <stop offset="100%" stop-color="{primary}"/>
    </linearGradient>
  </defs>
  <polygon points="48,6 84,26 84,70 48,90 12,70 12,26" fill="#111419" stroke="url(#g)" stroke-width="5"/>
  <polygon points="48,16 74,31 74,65 48,80 22,65 22,31" fill="url(#g)" opacity="0.22"/>
  <text x="48" y="54" text-anchor="middle" font-family="Inter,Segoe UI,Arial,sans-serif" font-weight="800" font-size="26" fill="{secondary}">{label}{div}</text>
</svg>"##
    )
}

pub async fn fetch_and_update_valorant(ctx: &AppContext) -> ValorantState {
    let cfg = {
        let guard = ctx.config.read().await;
        guard.valorant.clone()
    };

    if cfg.riot_name.trim().is_empty() || cfg.riot_tag.trim().is_empty() {
        let mut state = ctx.state.write().await;
        state.valorant.status = "idle".to_string();
        state.valorant.last_error = None;
        let out = state.valorant.clone();
        ctx.broadcast(WsMessage::Valorant(out.clone()));
        return out;
    }

    if cfg.api_key.trim().is_empty() {
        let mut state = ctx.state.write().await;
        state.valorant.status = "no_key".to_string();
        state.valorant.last_error =
            Some("HenrikDev API key not configured (manual W/L & rank still works)".to_string());
        let out = state.valorant.clone();
        ctx.broadcast(WsMessage::Valorant(out.clone()));
        return out;
    }

    let encoded_name = urlencoding_path(&cfg.riot_name.trim().replace(' ', "%20"));
    let encoded_tag = urlencoding_path(cfg.riot_tag.trim().trim_start_matches('#'));
    let url = format!(
        "https://api.henrikdev.xyz/valorant/v3/mmr/{}/{}/{}/{}",
        cfg.region, cfg.platform, encoded_name, encoded_tag
    );

    let resp = ctx
        .http_client
        .get(&url)
        .header("Authorization", cfg.api_key.trim())
        .send()
        .await;

    let response = match resp {
        Ok(r) => r,
        Err(e) => {
            return set_valorant_error(ctx, format!("Network error: {e}")).await;
        }
    };

    let status_code = response.status().as_u16();
    if status_code != 200 {
        let msg = match status_code {
            401 | 403 => "API key rejected (401/403). Check your HenrikDev key.".to_string(),
            404 => format!("Player {}#{} not found in region {}.", cfg.riot_name, cfg.riot_tag, cfg.region.to_uppercase()),
            429 => "Rate limited by HenrikDev API (429). Retrying later.".to_string(),
            code => format!("HenrikDev API error HTTP {code}"),
        };
        return set_valorant_error(ctx, msg).await;
    }

    let body = match response.text().await {
        Ok(b) => b,
        Err(e) => return set_valorant_error(ctx, format!("Failed reading response: {e}")).await,
    };

    let parsed = match parse_mmr_v3(&body) {
        Ok(p) => p,
        Err(e) => return set_valorant_error(ctx, e).await,
    };

    let icon_url = resolve_tier_icon_url(&ctx.http_client, parsed.tier_id).await;

    let out = {
        let mut state = ctx.state.write().await;
        let prev = &state.valorant;
        let had_prev = prev.status == "ok" && prev.elo > 0;

        if cfg.auto_track_session && had_prev {
            if parsed.act_games > prev.act_games && prev.act_games > 0 {
                let d_games = parsed.act_games - prev.act_games;
                let d_wins = parsed.act_wins.saturating_sub(prev.act_wins);
                let d_losses = d_games.saturating_sub(d_wins);
                state.valorant.session_wins = state.valorant.session_wins.saturating_add(d_wins);
                state.valorant.session_losses =
                    state.valorant.session_losses.saturating_add(d_losses);
                state.valorant.session_rr_delta =
                    state.valorant.session_rr_delta.saturating_add(parsed.last_change);
            } else if parsed.elo != prev.elo {
                let diff = (parsed.elo - prev.elo) as i32;
                if diff > 0 {
                    state.valorant.session_wins = state.valorant.session_wins.saturating_add(1);
                } else {
                    state.valorant.session_losses = state.valorant.session_losses.saturating_add(1);
                }
                state.valorant.session_rr_delta =
                    state.valorant.session_rr_delta.saturating_add(diff);
            }
        }

        state.valorant.status = "ok".to_string();
        state.valorant.tier_id = parsed.tier_id;
        state.valorant.tier_name = parsed.tier_name;
        state.valorant.rr = parsed.rr;
        state.valorant.last_change = parsed.last_change;
        state.valorant.elo = parsed.elo;
        state.valorant.peak_tier_id = parsed.peak_tier_id;
        state.valorant.peak_tier_name = parsed.peak_tier_name;
        state.valorant.act_wins = parsed.act_wins;
        state.valorant.act_games = parsed.act_games;
        state.valorant.icon_url = icon_url;
        state.valorant.last_updated = Some(Utc::now());
        state.valorant.last_error = None;
        state.valorant.clone()
    };

    ctx.broadcast(WsMessage::Valorant(out.clone()));
    ctx.persist_session().await;
    out
}

async fn set_valorant_error(ctx: &AppContext, msg: String) -> ValorantState {
    let mut state = ctx.state.write().await;
    state.valorant.status = "error".to_string();
    state.valorant.last_error = Some(msg);
    let out = state.valorant.clone();
    ctx.broadcast(WsMessage::Valorant(out.clone()));
    out
}

fn urlencoding_path(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            b'%' => out.push('%'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

pub fn spawn_valorant_poller(ctx: AppContext, mut refresh_rx: mpsc::Receiver<()>) {
    tokio::spawn(async move {
        loop {
            let (poll_secs, auto_poll) = {
                let cfg = ctx.config.read().await;
                (cfg.valorant.poll_interval_secs.clamp(30, 3600), cfg.valorant.auto_poll)
            };

            let sleep = tokio::time::sleep(Duration::from_secs(poll_secs));
            tokio::pin!(sleep);

            tokio::select! {
                Some(()) = refresh_rx.recv() => {
                    let _ = fetch_and_update_valorant(&ctx).await;
                }
                _ = &mut sleep => {
                    if auto_poll {
                        let _ = fetch_and_update_valorant(&ctx).await;
                    }
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_henrikdev_v3_mmr_fixture() {
        let fixture = r#"{
            "status": 200,
            "data": {
                "account": { "puuid": "abc", "name": "Henrik3", "tag": "VALO" },
                "peak": { "season": { "id": "s1", "short": "e6a3" }, "tier": { "id": 21, "name": "Ascendant 1" } },
                "current": { "tier": { "id": 18, "name": "Diamond 1" }, "rr": 38, "last_change": 15, "elo": 1538 },
                "seasonal": [
                    { "season": { "id": "s2", "short": "e9a1" }, "wins": 22, "games": 42 }
                ]
            }
        }"#;
        let parsed = parse_mmr_v3(fixture).unwrap();
        assert_eq!(parsed.tier_id, 18);
        assert_eq!(parsed.tier_name, "Diamond 1");
        assert_eq!(parsed.rr, 38);
        assert_eq!(parsed.last_change, 15);
        assert_eq!(parsed.elo, 1538);
        assert_eq!(parsed.peak_tier_id, 21);
        assert_eq!(parsed.peak_tier_name, "Ascendant 1");
        assert_eq!(parsed.act_wins, 22);
        assert_eq!(parsed.act_games, 42);
    }

    #[test]
    fn renders_rank_svg_fallback() {
        let svg = render_rank_svg(18);
        assert!(svg.contains("<svg"));
        assert!(svg.contains("D1"));
    }

    #[test]
    fn embedded_valorant_png_badges_valid() {
        for tier_id in [0u32].into_iter().chain(3..=27) {
            let bytes = embedded_valorant_badge_png(tier_id).expect("embedded PNG expected");
            assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"), "invalid PNG for tier {tier_id}");
            assert!(bytes.len() > 2_000, "unexpectedly small PNG for tier {tier_id}");
        }
    }
}
