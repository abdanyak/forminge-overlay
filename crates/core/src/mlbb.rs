use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct MlbbState {
    pub tier_id: u32,
    pub tier_name: String,
    pub division: String, // "I" | "II" | "III" | "IV" | "V" | "" (Mythic+)
    pub stars: i32,
    pub peak_tier_name: String,
    pub session_wins: u32,
    pub session_losses: u32,
    pub session_star_delta: i32,
    pub icon_url: String,
    pub sync_status: String, // "idle" | "ok" | "unavailable" | "error"
    pub sync_message: Option<String>,
    pub last_synced: Option<DateTime<Utc>>,
    pub auth_logged_in: bool,
}

impl Default for MlbbState {
    fn default() -> Self {
        Self {
            tier_id: 9,
            tier_name: "Mythical Immortal".to_string(),
            division: String::new(),
            stars: 0,
            peak_tier_name: "Mythical Immortal".to_string(),
            session_wins: 0,
            session_losses: 0,
            session_star_delta: 0,
            icon_url: "/api/mlbb/badge/9".to_string(),
            sync_status: "idle".to_string(),
            sync_message: None,
            last_synced: None,
            auth_logged_in: false,
        }
    }
}

pub fn tier_name_for_id(tier_id: u32) -> &'static str {
    match tier_id {
        0 => "Warrior",
        1 => "Elite",
        2 => "Master",
        3 => "Grandmaster",
        4 => "Epic",
        5 => "Legend",
        6 => "Mythic",
        7 => "Mythical Honor",
        8 => "Mythical Glory",
        9 => "Mythical Immortal",
        _ => "Epic",
    }
}

pub fn tier_id_from_name(name: &str) -> Option<u32> {
    let lower = name.trim().to_ascii_lowercase();
    if lower.contains("immortal") {
        Some(9)
    } else if lower.contains("glory") {
        Some(8)
    } else if lower.contains("honor") {
        Some(7)
    } else if lower.contains("mythic") {
        Some(6)
    } else if lower.contains("legend") {
        Some(5)
    } else if lower.contains("epic") {
        Some(4)
    } else if lower.contains("grandmaster") || lower == "gm" {
        Some(3)
    } else if lower.contains("master") {
        Some(2)
    } else if lower.contains("elite") {
        Some(1)
    } else if lower.contains("warrior") {
        Some(0)
    } else {
        None
    }
}

pub fn is_mythic_plus(tier_id: u32) -> bool {
    tier_id >= 6
}

/// Returns maximum stars per division for Warrior–Legend, or `None` for Mythic+ (unlimited stars).
pub fn max_stars_for_tier(tier_id: u32) -> Option<i32> {
    match tier_id {
        0 => Some(3),      // Warrior III–I
        1 | 2 => Some(4),  // Elite & Master IV–I
        3..=5 => Some(5),  // Grandmaster, Epic, Legend V–I
        _ => None,         // Mythic+ unlimited
    }
}

/// Valid Roman divisions ordered lowest -> highest for a given tier.
pub fn valid_divisions_for_tier(tier_id: u32) -> &'static [&'static str] {
    match tier_id {
        0 => &["III", "II", "I"],
        1 | 2 => &["IV", "III", "II", "I"],
        3..=5 => &["V", "IV", "III", "II", "I"],
        _ => &[],
    }
}

pub fn auto_mythic_tier_for_stars(stars: i32) -> u32 {
    if stars >= 100 {
        9
    } else if stars >= 50 {
        8
    } else if stars >= 25 {
        7
    } else {
        6
    }
}

pub fn display_rank_label(state: &MlbbState) -> String {
    if is_mythic_plus(state.tier_id) || state.division.trim().is_empty() {
        state.tier_name.clone()
    } else {
        format!("{} {}", state.tier_name, state.division.trim())
    }
}

pub fn apply_match_result(state: &mut MlbbState, win: bool, star_delta: i32) {
    let magnitude = star_delta.abs().max(1);
    if win {
        state.session_wins = state.session_wins.saturating_add(1);
        state.session_star_delta = state.session_star_delta.saturating_add(magnitude);
        for _ in 0..magnitude {
            if let Some(max_s) = max_stars_for_tier(state.tier_id) {
                if state.stars < max_s {
                    state.stars += 1;
                } else {
                    let divs = valid_divisions_for_tier(state.tier_id);
                    let pos = divs.iter().position(|&d| d == state.division.trim()).unwrap_or(0);
                    if pos + 1 < divs.len() {
                        state.division = divs[pos + 1].to_string();
                        state.stars = 1;
                    } else {
                        let next_tier = (state.tier_id + 1).min(9);
                        state.tier_id = next_tier;
                        state.tier_name = tier_name_for_id(next_tier).to_string();
                        let next_divs = valid_divisions_for_tier(next_tier);
                        state.division = next_divs.first().copied().unwrap_or("").to_string();
                        state.stars = 1;
                        state.icon_url = format!("/api/mlbb/badge/{next_tier}");
                    }
                }
            } else {
                state.stars = state.stars.saturating_add(1);
            }
        }
    } else {
        state.session_losses = state.session_losses.saturating_add(1);
        state.session_star_delta = state.session_star_delta.saturating_sub(magnitude);
        for _ in 0..magnitude {
            if let Some(_max_s) = max_stars_for_tier(state.tier_id) {
                if state.stars > 0 {
                    state.stars -= 1;
                } else {
                    let divs = valid_divisions_for_tier(state.tier_id);
                    let pos = divs.iter().position(|&d| d == state.division.trim()).unwrap_or(0);
                    if pos > 0 {
                        state.division = divs[pos - 1].to_string();
                        state.stars = max_stars_for_tier(state.tier_id).unwrap_or(3).saturating_sub(1);
                    } else if state.tier_id > 0 {
                        let prev_tier = state.tier_id - 1;
                        state.tier_id = prev_tier;
                        state.tier_name = tier_name_for_id(prev_tier).to_string();
                        let prev_divs = valid_divisions_for_tier(prev_tier);
                        state.division = prev_divs.last().copied().unwrap_or("").to_string();
                        state.stars = max_stars_for_tier(prev_tier).unwrap_or(3).saturating_sub(1);
                        state.icon_url = format!("/api/mlbb/badge/{prev_tier}");
                    }
                }
            } else {
                state.stars = (state.stars - 1).max(0);
            }
        }
    }
    if is_mythic_plus(state.tier_id) {
        let next_tier = auto_mythic_tier_for_stars(state.stars);
        state.tier_id = next_tier;
        state.tier_name = tier_name_for_id(next_tier).to_string();
        state.division = String::new();
        state.icon_url = format!("/api/mlbb/badge/{next_tier}");
    }
}

pub fn set_manual_rank(
    state: &mut MlbbState,
    tier_id: u32,
    division: Option<String>,
    stars: i32,
    peak_tier_name: Option<String>,
) {
    let clamped_tier = tier_id.min(9);
    state.tier_id = clamped_tier;
    state.tier_name = tier_name_for_id(clamped_tier).to_string();
    if let Some(max_s) = max_stars_for_tier(clamped_tier) {
        state.stars = stars.clamp(0, max_s);
        let divs = valid_divisions_for_tier(clamped_tier);
        let req = division
            .map(|d| d.trim().to_ascii_uppercase())
            .unwrap_or_else(|| state.division.trim().to_ascii_uppercase());
        state.division = if divs.contains(&req.as_str()) {
            req
        } else {
            divs.first().copied().unwrap_or("III").to_string()
        };
    } else {
        state.stars = stars.clamp(0, 9999);
        state.division = String::new();
    }
    if let Some(peak) = peak_tier_name {
        let p = peak.trim();
        if !p.is_empty() {
            state.peak_tier_name = p.to_string();
        }
    }
    state.icon_url = format!("/api/mlbb/badge/{clamped_tier}");
}

pub fn set_manual_wl(
    state: &mut MlbbState,
    session_wins: Option<u32>,
    session_losses: Option<u32>,
    session_star_delta: Option<i32>,
) {
    if let Some(w) = session_wins {
        state.session_wins = w;
    }
    if let Some(l) = session_losses {
        state.session_losses = l;
    }
    if let Some(d) = session_star_delta {
        state.session_star_delta = d;
    } else if session_wins.is_some() || session_losses.is_some() {
        state.session_star_delta = state.session_wins as i32 - state.session_losses as i32;
    }
}

pub fn apply_sync_json(state: &mut MlbbState, raw_json: &str) -> Result<Option<String>, String> {
    let val: serde_json::Value =
        serde_json::from_str(raw_json).map_err(|e| format!("Respons JSON tidak valid: {e}"))?;
    let root = val.get("data").unwrap_or(&val);

    let tier_id = root
        .get("tier_id")
        .and_then(|v| v.as_u64())
        .map(|v| v as u32)
        .or_else(|| {
            root.get("tier_name")
                .or_else(|| root.get("rank"))
                .and_then(|v| v.as_str())
                .and_then(tier_id_from_name)
        })
        .unwrap_or(state.tier_id);
    let division = root
        .get("division")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());
    let stars = root
        .get("stars")
        .or_else(|| root.get("star"))
        .and_then(|v| v.as_i64())
        .map(|v| v as i32)
        .unwrap_or(state.stars);
    let peak = root
        .get("peak_tier_name")
        .or_else(|| root.get("peak"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    set_manual_rank(state, tier_id, division, stars, peak);

    let wins = root
        .get("session_wins")
        .or_else(|| root.get("wins"))
        .and_then(|v| v.as_u64())
        .map(|v| v as u32);
    let losses = root
        .get("session_losses")
        .or_else(|| root.get("losses"))
        .and_then(|v| v.as_u64())
        .map(|v| v as u32);
    if wins.is_some() || losses.is_some() {
        set_manual_wl(state, wins, losses, None);
    }

    state.sync_status = "ok".to_string();
    state.sync_message = Some("Rank MLBB berhasil disinkronkan dari endpoint JSON.".to_string());
    state.last_synced = Some(Utc::now());

    Ok(root
        .get("nickname")
        .or_else(|| root.get("name"))
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty()))
}

const RONE_API_BASES: [&str; 2] = [
    "https://arena.rone.dev/api",
    "https://arena.fastapicloud.dev/api",
];

fn rone_user_agent() -> String {
    format!(
        "FormingeOverlay/{} (+https://github.com/abdanyak/forminge-overlay)",
        crate::state::APP_VERSION
    )
}

/// Decodes Moonton's numeric `rank_level` from `/api/user/info` into `(tier_id, division, stars)`.
/// Official table (`rankid` 1..=135 for Warrior–Legend; Mythic starts at 136 = 0 stars).
pub fn decode_rank_level(rank_level: i64) -> (u32, String, i32) {
    if rank_level >= 136 {
        let stars = (rank_level - 136).clamp(0, 9999) as i32;
        let tier = auto_mythic_tier_for_stars(stars);
        return (tier, String::new(), stars);
    }
    const TABLE: &[(i64, u32, &str)] = &[
        (1, 0, "III"),
        (5, 0, "II"),
        (8, 0, "I"),
        (11, 1, "III"),
        (16, 1, "II"),
        (21, 1, "I"),
        (26, 2, "IV"),
        (31, 2, "III"),
        (36, 2, "II"),
        (41, 2, "I"),
        (46, 3, "V"),
        (52, 3, "IV"),
        (58, 3, "III"),
        (64, 3, "II"),
        (70, 3, "I"),
        (76, 4, "V"),
        (82, 4, "IV"),
        (88, 4, "III"),
        (94, 4, "II"),
        (100, 4, "I"),
        (106, 5, "V"),
        (112, 5, "IV"),
        (118, 5, "III"),
        (124, 5, "II"),
        (130, 5, "I"),
    ];
    let safe = rank_level.max(1);
    let mut chosen = TABLE[0];
    for entry in TABLE {
        if safe >= entry.0 {
            chosen = *entry;
        }
    }
    let max_s = max_stars_for_tier(chosen.1).unwrap_or(5);
    let stars = ((safe - chosen.0 + 1) as i32).clamp(1, max_s);
    (chosen.1, chosen.2.to_string(), stars)
}

fn format_peak_from_rank_level(rank_level: i64) -> String {
    let (tier_id, div, stars) = decode_rank_level(rank_level);
    let name = tier_name_for_id(tier_id);
    if is_mythic_plus(tier_id) {
        format!("{name} ({stars}★)")
    } else {
        format!("{name} {div}")
    }
}

fn parse_numeric_id(raw: &str, label: &str) -> Result<u64, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || !trimmed.chars().all(|c| c.is_ascii_digit()) {
        return Err(format!("{label} harus berupa angka."));
    }
    trimmed
        .parse::<u64>()
        .map_err(|_| format!("{label} tidak valid."))
}

async fn post_rone_json(
    client: &reqwest::Client,
    path: &str,
    body: &serde_json::Value,
    bearer: Option<&str>,
) -> Result<(reqwest::StatusCode, serde_json::Value), String> {
    let ua = rone_user_agent();
    let mut last_err = String::from("Gagal menghubungi server login MLBB.");
    for base in RONE_API_BASES {
        let url = format!("{base}{path}");
        let mut req = client
            .post(&url)
            .header(reqwest::header::USER_AGENT, &ua)
            .header(reqwest::header::ACCEPT, "application/json")
            .json(body);
        if let Some(tok) = bearer {
            req = req.bearer_auth(tok);
        }
        match req.send().await {
            Ok(resp) => {
                let status = resp.status();
                if status.is_server_error() || status.as_u16() == 429 {
                    last_err = format!("Server MLBB sedang sibuk/gangguan (HTTP {status}).");
                    continue;
                }
                let text = resp.text().await.unwrap_or_default();
                let json = serde_json::from_str::<serde_json::Value>(&text)
                    .unwrap_or_else(|_| serde_json::json!({ "msg": text }));
                return Ok((status, json));
            }
            Err(e) => {
                last_err = format!("Gagal terhubung ke server login MLBB: {e}");
            }
        }
    }
    Err(last_err)
}

async fn get_rone_json(
    client: &reqwest::Client,
    path: &str,
    bearer: &str,
) -> Result<(reqwest::StatusCode, serde_json::Value), String> {
    let ua = rone_user_agent();
    let mut last_err = String::from("Gagal menghubungi server profil MLBB.");
    for base in RONE_API_BASES {
        let url = format!("{base}{path}");
        match client
            .get(&url)
            .header(reqwest::header::USER_AGENT, &ua)
            .header(reqwest::header::ACCEPT, "application/json")
            .bearer_auth(bearer)
            .send()
            .await
        {
            Ok(resp) => {
                let status = resp.status();
                if status.is_server_error() || status.as_u16() == 429 {
                    last_err = format!("Server MLBB sedang sibuk/gangguan (HTTP {status}).");
                    continue;
                }
                let text = resp.text().await.unwrap_or_default();
                let json = serde_json::from_str::<serde_json::Value>(&text)
                    .unwrap_or_else(|_| serde_json::json!({ "msg": text }));
                return Ok((status, json));
            }
            Err(e) => {
                last_err = format!("Gagal terhubung ke server profil MLBB: {e}");
            }
        }
    }
    Err(last_err)
}

pub async fn send_otp_code(
    ctx: &crate::state::AppContext,
    role_id: &str,
    zone_id: &str,
) -> Result<String, String> {
    let rid = parse_numeric_id(role_id, "Game ID / Role ID")?;
    let zid = parse_numeric_id(zone_id, "Server ID / Zone ID")?;
    {
        let mut cfg = ctx.config.write().await;
        cfg.mlbb.role_id = rid.to_string();
        cfg.mlbb.server_id = zid.to_string();
        let _ = cfg.save_to_dir(&ctx.data_dir);
    }
    let payload = serde_json::json!({ "role_id": rid, "zone_id": zid });
    let (status, json) = post_rone_json(&ctx.http_client, "/user/auth/send-vc", &payload, None).await?;
    let code = json.get("code").and_then(|v| v.as_i64()).unwrap_or(-1);
    if status.is_success() && code == 0 {
        Ok("Kode verifikasi 4 digit terkirim ke Mail in-game MLBB (berlaku 5 menit).".to_string())
    } else {
        let msg = json
            .get("msg")
            .or_else(|| json.get("message"))
            .or_else(|| json.get("details"))
            .and_then(|v| v.as_str())
            .unwrap_or("Gagal mengirim kode verifikasi.");
        Err(format!("Gagal kirim OTP ({status}, code {code}): {msg}"))
    }
}

pub async fn login_with_otp(
    ctx: &crate::state::AppContext,
    role_id: &str,
    zone_id: &str,
    vc_raw: &str,
) -> Result<MlbbState, String> {
    let rid = parse_numeric_id(role_id, "Game ID / Role ID")?;
    let zid = parse_numeric_id(zone_id, "Server ID / Zone ID")?;
    let vc_clean = vc_raw.trim();
    if vc_clean.len() != 4 || !vc_clean.chars().all(|c| c.is_ascii_digit()) {
        return Err("Kode verifikasi harus tepat 4 digit angka dari Mail in-game MLBB.".to_string());
    }
    let vc_num: u64 = vc_clean
        .parse()
        .map_err(|_| "Kode verifikasi tidak valid.".to_string())?;

    // Never log or persist the 4-digit OTP code.
    let payload = serde_json::json!({
        "role_id": rid,
        "zone_id": zid,
        "vc": vc_num,
    });
    let (status, json) = post_rone_json(&ctx.http_client, "/user/auth/login", &payload, None).await?;
    let code = json.get("code").and_then(|v| v.as_i64()).unwrap_or(-1);
    let jwt = json
        .get("data")
        .and_then(|d| d.get("jwt"))
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    if !status.is_success() || code != 0 {
        let msg = json
            .get("msg")
            .or_else(|| json.get("message"))
            .and_then(|v| v.as_str())
            .unwrap_or("Kode OTP salah atau sudah kedaluwarsa.");
        return Err(format!("Login MLBB gagal (code {code}): {msg}"));
    }
    let Some(jwt) = jwt else {
        return Err("Respons login MLBB tidak mengembalikan token JWT.".to_string());
    };

    {
        let mut cfg = ctx.config.write().await;
        cfg.mlbb.role_id = rid.to_string();
        cfg.mlbb.server_id = zid.to_string();
        cfg.mlbb.auth_jwt = jwt.clone();
        let _ = cfg.save_to_dir(&ctx.data_dir);
    }
    {
        let mut s = ctx.state.write().await;
        s.mlbb.auth_logged_in = true;
    }

    sync_mlbb_via_jwt(ctx, &jwt).await
}

pub async fn logout_mlbb(ctx: &crate::state::AppContext) -> MlbbState {
    let jwt = {
        let mut cfg = ctx.config.write().await;
        let prev = cfg.mlbb.auth_jwt.clone();
        cfg.mlbb.auth_jwt.clear();
        let _ = cfg.save_to_dir(&ctx.data_dir);
        prev
    };
    if !jwt.is_empty() {
        let _ = post_rone_json(&ctx.http_client, "/user/auth/logout", &serde_json::json!({}), Some(&jwt)).await;
    }
    let pub_cfg = ctx.config.read().await.to_public_overlay_json();
    let out = {
        let mut s = ctx.state.write().await;
        s.mlbb.auth_logged_in = false;
        s.mlbb.sync_status = "idle".to_string();
        s.mlbb.sync_message = Some("Sesi login MLBB dihapus.".to_string());
        s.mlbb.clone()
    };
    ctx.broadcast(crate::state::WsMessage::ConfigUpdated(pub_cfg));
    ctx.broadcast(crate::state::WsMessage::Mlbb(out.clone()));
    ctx.persist_session().await;
    out
}

pub async fn sync_mlbb_via_jwt(
    ctx: &crate::state::AppContext,
    jwt: &str,
) -> Result<MlbbState, String> {
    let (status, json) = get_rone_json(&ctx.http_client, "/user/info?lang=en", jwt).await?;
    if status.as_u16() == 401 {
        {
            let mut cfg = ctx.config.write().await;
            cfg.mlbb.auth_jwt.clear();
            let _ = cfg.save_to_dir(&ctx.data_dir);
        }
        let pub_cfg = ctx.config.read().await.to_public_overlay_json();
        let msg = "Sesi login MLBB kedaluwarsa. Silakan kirim OTP baru untuk login ulang.".to_string();
        let out = {
            let mut s = ctx.state.write().await;
            s.mlbb.auth_logged_in = false;
            s.mlbb.sync_status = "error".to_string();
            s.mlbb.sync_message = Some(msg.clone());
            s.mlbb.clone()
        };
        ctx.broadcast(crate::state::WsMessage::ConfigUpdated(pub_cfg));
        ctx.broadcast(crate::state::WsMessage::Mlbb(out));
        ctx.persist_session().await;
        return Err(msg);
    }

    let code = json.get("code").and_then(|v| v.as_i64()).unwrap_or(-1);
    if !status.is_success() || code != 0 {
        let msg = if code == 10407 {
            "Endpoint profil MLBB sementara ditutup Moonton (10407). Gunakan edit manual.".to_string()
        } else {
            let detail = json
                .get("msg")
                .or_else(|| json.get("message"))
                .and_then(|v| v.as_str())
                .unwrap_or("tidak diketahui");
            format!("Gagal sinkron profil MLBB (HTTP {status}, code {code}): {detail}")
        };
        let out = {
            let mut s = ctx.state.write().await;
            s.mlbb.sync_status = "error".to_string();
            s.mlbb.sync_message = Some(msg.clone());
            s.mlbb.clone()
        };
        ctx.broadcast(crate::state::WsMessage::Mlbb(out));
        return Err(msg);
    }

    let data = json.get("data").ok_or_else(|| "Data profil MLBB kosong.".to_string())?;
    let name = data
        .get("name")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let rank_level = data.get("rank_level").and_then(|v| v.as_i64());
    let peak_level = data.get("history_rank_level").and_then(|v| v.as_i64());

    let out = {
        let mut s = ctx.state.write().await;
        if let Some(rl) = rank_level {
            let (tier_id, div, stars) = decode_rank_level(rl);
            let peak = peak_level.map(format_peak_from_rank_level);
            set_manual_rank(&mut s.mlbb, tier_id, Some(div), stars, peak);
        } else if let Some(pl) = peak_level {
            s.mlbb.peak_tier_name = format_peak_from_rank_level(pl);
        }
        s.mlbb.auth_logged_in = true;
        s.mlbb.sync_status = "ok".to_string();
        s.mlbb.sync_message = Some(
            "Nickname, rank & bintang tersinkron via login OTP MLBB (Data from Rone Arena API. Game data © Moonton). Catatan: W/L & riwayat match otomatis masih ditutup Moonton (10407) — gunakan tombol +1 Win/+1 Lose.".to_string(),
        );
        s.mlbb.last_synced = Some(Utc::now());
        s.mlbb.clone()
    };

    if let Some(nick) = name {
        let pub_cfg = {
            let mut cfg = ctx.config.write().await;
            if cfg.mlbb.nickname != nick {
                cfg.mlbb.nickname = nick;
                let _ = cfg.save_to_dir(&ctx.data_dir);
            }
            cfg.to_public_overlay_json()
        };
        ctx.broadcast(crate::state::WsMessage::ConfigUpdated(pub_cfg));
    }

    ctx.broadcast(crate::state::WsMessage::Mlbb(out.clone()));
    ctx.persist_session().await;
    Ok(out)
}

pub async fn sync_mlbb(ctx: &crate::state::AppContext) -> MlbbState {
    let (role_id, server_id, sync_url, auth_jwt) = {
        let cfg = ctx.config.read().await;
        (
            cfg.mlbb.role_id.trim().to_string(),
            cfg.mlbb.server_id.trim().to_string(),
            cfg.mlbb.sync_url.trim().to_string(),
            cfg.mlbb.auth_jwt.trim().to_string(),
        )
    };

    if sync_url.is_empty() && !auth_jwt.is_empty() {
        return match sync_mlbb_via_jwt(ctx, &auth_jwt).await {
            Ok(st) => st,
            Err(_) => ctx.state.read().await.mlbb.clone(),
        };
    }

    if sync_url.is_empty() {
        let msg = "Login OTP MLBB (Game ID + Server ID → kode 4 digit di Mail in-game) untuk sinkron Nickname, Rank, Bintang & Peak otomatis. Catatan jujur: riwayat match & Win/Lose otomatis (battlereport/*) masih ditutup Moonton (error 10407) sejak 30 Juni 2026.".to_string();
        let out = {
            let mut s = ctx.state.write().await;
            s.mlbb.auth_logged_in = false;
            s.mlbb.sync_status = "unavailable".to_string();
            s.mlbb.sync_message = Some(msg);
            s.mlbb.clone()
        };
        ctx.broadcast(crate::state::WsMessage::Mlbb(out.clone()));
        ctx.persist_session().await;
        return out;
    }

    let url = sync_url
        .replace("{role_id}", &role_id)
        .replace("{server_id}", &server_id);
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        let out = {
            let mut s = ctx.state.write().await;
            s.mlbb.sync_status = "error".to_string();
            s.mlbb.sync_message = Some("URL Sync MLBB harus diawali http:// atau https://".to_string());
            s.mlbb.clone()
        };
        ctx.broadcast(crate::state::WsMessage::Mlbb(out.clone()));
        return out;
    }

    let fetch_res = ctx.http_client.get(&url).send().await;
    let out = match fetch_res {
        Ok(resp) if resp.status().is_success() => match resp.text().await {
            Ok(body) => {
                let mut nick_update = None;
                let next = {
                    let mut s = ctx.state.write().await;
                    match apply_sync_json(&mut s.mlbb, &body) {
                        Ok(n) => nick_update = n,
                        Err(e) => {
                            s.mlbb.sync_status = "error".to_string();
                            s.mlbb.sync_message = Some(e);
                        }
                    }
                    s.mlbb.clone()
                };
                if let Some(nick) = nick_update {
                    let mut cfg = ctx.config.write().await;
                    if cfg.mlbb.nickname != nick {
                        cfg.mlbb.nickname = nick;
                        let _ = cfg.save_to_dir(&ctx.data_dir);
                        let pub_cfg = cfg.to_public_overlay_json();
                        drop(cfg);
                        ctx.broadcast(crate::state::WsMessage::ConfigUpdated(pub_cfg));
                    }
                }
                next
            }
            Err(e) => {
                let mut s = ctx.state.write().await;
                s.mlbb.sync_status = "error".to_string();
                s.mlbb.sync_message = Some(format!("Gagal membaca respons sync: {e}"));
                s.mlbb.clone()
            }
        },
        Ok(resp) => {
            let mut s = ctx.state.write().await;
            s.mlbb.sync_status = "error".to_string();
            s.mlbb.sync_message = Some(format!("Endpoint sync mengembalikan HTTP {}", resp.status()));
            s.mlbb.clone()
        }
        Err(e) => {
            let mut s = ctx.state.write().await;
            s.mlbb.sync_status = "error".to_string();
            s.mlbb.sync_message = Some(format!("Gagal menghubungi endpoint sync: {e}"));
            s.mlbb.clone()
        }
    };
    ctx.broadcast(crate::state::WsMessage::Mlbb(out.clone()));
    ctx.persist_session().await;
    out
}

pub fn embedded_mlbb_badge_png(tier_id: u32) -> Option<&'static [u8]> {
    match tier_id {
        0 => Some(include_bytes!("../assets/mlbb/0_warrior.png")),
        1 => Some(include_bytes!("../assets/mlbb/1_elite.png")),
        2 => Some(include_bytes!("../assets/mlbb/2_master.png")),
        3 => Some(include_bytes!("../assets/mlbb/3_grandmaster.png")),
        4 => Some(include_bytes!("../assets/mlbb/4_epic.png")),
        5 => Some(include_bytes!("../assets/mlbb/5_legend.png")),
        6 => Some(include_bytes!("../assets/mlbb/6_mythic.png")),
        7 => Some(include_bytes!("../assets/mlbb/7_mythical_honor.png")),
        8 => Some(include_bytes!("../assets/mlbb/8_mythical_glory.png")),
        9 => Some(include_bytes!("../assets/mlbb/9_mythical_immortal.png")),
        _ => None,
    }
}

pub fn render_mlbb_badge_svg(tier_id: u32) -> String {
    let (primary, secondary, glow, label) = match tier_id {
        0 => ("#78350f", "#f59e0b", "#d97706", "W"),
        1 => ("#475569", "#e2e8f0", "#94a3b8", "E"),
        2 => ("#0f766e", "#5eead4", "#14b8a6", "M"),
        3 => ("#047857", "#6ee7b7", "#10b981", "GM"),
        4 => ("#15803d", "#bef264", "#84cc16", "EP"),
        5 => ("#b45309", "#fde047", "#f59e0b", "LG"),
        6 => ("#6d28d9", "#e9d5ff", "#a855f7", "MY"),
        7 => ("#1d4ed8", "#67e8f9", "#38bdf8", "MH"),
        8 => ("#9d174d", "#fde047", "#f472b6", "MG"),
        9 => ("#be123c", "#fef08a", "#fb7185", "MI"),
        _ => ("#334155", "#cbd5e1", "#64748b", "ML"),
    };
    let wings = if tier_id >= 4 {
        format!(
            r##"<path d="M12 42 L28 36 L26 58 L14 64 Z" fill="{primary}" stroke="{secondary}" stroke-width="2"/>
               <path d="M84 42 L68 36 L70 58 L82 64 Z" fill="{primary}" stroke="{secondary}" stroke-width="2"/>"##
        )
    } else {
        String::new()
    };
    let crown = if tier_id >= 6 {
        format!(
            r##"<path d="M30 22 L38 10 L48 18 L58 10 L66 22 Z" fill="{secondary}" stroke="{primary}" stroke-width="1.5"/>"##
        )
    } else {
        String::new()
    };

    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 96 96" width="96" height="96">
  <defs>
    <linearGradient id="mlg" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="{secondary}"/>
      <stop offset="55%" stop-color="{glow}"/>
      <stop offset="100%" stop-color="{primary}"/>
    </linearGradient>
  </defs>
  {wings}
  {crown}
  <path d="M48 14 L78 28 L72 68 L48 84 L24 68 L18 28 Z" fill="url(#mlg)" stroke="{primary}" stroke-width="3.5" stroke-linejoin="round"/>
  <path d="M48 24 L68 34 L63 63 L48 74 L33 63 L28 34 Z" fill="#0f172a" fill-opacity="0.28" stroke="{secondary}" stroke-width="1.5"/>
  <polygon points="48,30 52,39 62,39 54,45 57,54 48,48 39,54 42,45 34,39 44,39" fill="#ffffff" fill-opacity="0.92"/>
  <text x="48" y="69" text-anchor="middle" font-family="Segoe UI,Inter,Arial,sans-serif" font-weight="900" font-size="14" fill="#ffffff" letter-spacing="0.5">{label}</text>
</svg>"##
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn match_updates_stars_and_promotes_mythic_tiers() {
        let mut s = MlbbState::default();
        set_manual_rank(&mut s, 6, None, 24, Some("Mythical Honor".into()));
        assert_eq!(s.tier_id, 6);
        assert_eq!(s.division, "");

        apply_match_result(&mut s, true, 1);
        assert_eq!(s.stars, 25);
        assert_eq!(s.tier_id, 7);
        assert_eq!(s.tier_name, "Mythical Honor");
        assert_eq!(s.session_wins, 1);
        assert_eq!(s.session_star_delta, 1);

        apply_match_result(&mut s, false, 1);
        assert_eq!(s.stars, 24);
        assert_eq!(s.tier_id, 6);
        assert_eq!(s.session_losses, 1);
        assert_eq!(s.session_star_delta, 0);
    }

    #[test]
    fn warrior_to_legend_caps_stars_and_promotes() {
        let mut s = MlbbState::default();
        set_manual_rank(&mut s, 2, Some("III".into()), 500, None);
        assert_eq!(s.tier_id, 2);
        assert_eq!(s.division, "III");
        assert_eq!(s.stars, 4, "Master capped at 4 stars");

        apply_match_result(&mut s, true, 1);
        assert_eq!(s.tier_id, 2);
        assert_eq!(s.division, "II");
        assert_eq!(s.stars, 1);

        apply_match_result(&mut s, false, 1);
        assert_eq!(s.stars, 0);
        apply_match_result(&mut s, false, 1);
        assert_eq!(s.division, "III");
        assert_eq!(s.stars, 3);

        set_manual_rank(&mut s, 5, Some("I".into()), 5, None);
        apply_match_result(&mut s, true, 1);
        assert_eq!(s.tier_id, 6);
        assert_eq!(s.division, "");
        assert_eq!(s.stars, 1);
    }

    #[test]
    fn renders_mlbb_badge_svg() {
        let svg = render_mlbb_badge_svg(9);
        assert!(svg.contains("<svg"));
        assert!(svg.contains("MI"));
    }

    #[test]
    fn embedded_png_badges_valid() {
        for tier_id in 0u32..=9 {
            let bytes = embedded_mlbb_badge_png(tier_id).expect("embedded PNG expected");
            assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"), "invalid PNG for tier {tier_id}");
            assert!(bytes.len() > 20_000, "unexpectedly small PNG for tier {tier_id}");
        }
    }

    #[test]
    fn manual_wl_and_sync_json_work() {
        let mut s = MlbbState::default();
        set_manual_wl(&mut s, Some(128), Some(72), None);
        assert_eq!(s.session_wins, 128);
        assert_eq!(s.session_losses, 72);
        assert_eq!(s.session_star_delta, 56);

        let payload = r#"{"data":{"tier_name":"Mythical Glory","stars":65,"wins":140,"losses":75,"nickname":"FajarPro"}}"#;
        let nick = apply_sync_json(&mut s, payload).expect("sync parse ok");
        assert_eq!(nick.as_deref(), Some("FajarPro"));
        assert_eq!(s.tier_id, 8);
        assert_eq!(s.stars, 65);
        assert_eq!(s.session_wins, 140);
        assert_eq!(s.session_losses, 75);
        assert_eq!(s.sync_status, "ok");
    }

    #[test]
    fn decode_rank_level_matches_official_scale() {
        assert_eq!(decode_rank_level(1), (0, "III".to_string(), 1));
        assert_eq!(decode_rank_level(10), (0, "I".to_string(), 3));
        assert_eq!(decode_rank_level(76), (4, "V".to_string(), 1));
        assert_eq!(decode_rank_level(106), (5, "V".to_string(), 1));
        assert_eq!(decode_rank_level(135), (5, "I".to_string(), 5));
        assert_eq!(decode_rank_level(136), (6, String::new(), 0));
        assert_eq!(decode_rank_level(166), (7, String::new(), 30));
        assert_eq!(decode_rank_level(186), (8, String::new(), 50));
        assert_eq!(decode_rank_level(236), (9, String::new(), 100));
        assert_eq!(format_peak_from_rank_level(186), "Mythical Glory (50★)");
    }
}
