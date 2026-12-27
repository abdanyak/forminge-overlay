use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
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
}

impl Default for MlbbState {
    fn default() -> Self {
        Self {
            tier_id: 4,
            tier_name: "Epic".to_string(),
            division: "III".to_string(),
            stars: 3,
            peak_tier_name: "Mythic".to_string(),
            session_wins: 0,
            session_losses: 0,
            session_star_delta: 0,
            icon_url: "/api/mlbb/badge/4".to_string(),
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

pub fn is_mythic_plus(tier_id: u32) -> bool {
    tier_id >= 6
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
        state.stars = state.stars.saturating_add(magnitude);
    } else {
        state.session_losses = state.session_losses.saturating_add(1);
        state.session_star_delta = state.session_star_delta.saturating_sub(magnitude);
        state.stars = (state.stars - magnitude).max(0);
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
    state.stars = stars.clamp(0, 9999);
    if is_mythic_plus(clamped_tier) {
        state.division = String::new();
    } else if let Some(d) = division {
        state.division = match d.trim().to_ascii_uppercase().as_str() {
            "I" | "II" | "III" | "IV" | "V" => d.trim().to_ascii_uppercase(),
            _ => "III".to_string(),
        };
    }
    if let Some(peak) = peak_tier_name {
        let p = peak.trim();
        if !p.is_empty() {
            state.peak_tier_name = p.to_string();
        }
    }
    state.icon_url = format!("/api/mlbb/badge/{clamped_tier}");
}

pub fn embedded_mlbb_badge_png(tier_id: u32) -> Option<&'static [u8]> {
    match tier_id {
        0 => Some(include_bytes!("../assets/mlbb/0_warrior.png")),
        1 => Some(include_bytes!("../assets/mlbb/1_elite.png")),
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
    fn renders_mlbb_badge_svg() {
        let svg = render_mlbb_badge_svg(9);
        assert!(svg.contains("<svg"));
        assert!(svg.contains("MI"));
    }

    #[test]
    fn embedded_png_badges_valid() {
        for tier_id in [0u32, 1, 3, 4, 5, 6, 7, 8, 9] {
            let bytes = embedded_mlbb_badge_png(tier_id).expect("embedded PNG expected");
            assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"), "invalid PNG for tier {tier_id}");
            assert!(bytes.len() > 20_000, "unexpectedly small PNG for tier {tier_id}");
        }
        assert!(embedded_mlbb_badge_png(2).is_none(), "Master falls back to SVG");
    }
}
