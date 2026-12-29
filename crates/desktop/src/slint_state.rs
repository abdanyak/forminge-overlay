use forminge_core::assets::{assets_dir, is_safe_filename};
use forminge_core::config::AppConfig;
use forminge_core::mlbb::embedded_mlbb_badge_png;
use slint::{Color, Image, Rgba8Pixel, SharedPixelBuffer};
use std::path::Path;

pub const THEME_IDS: &[&str] = &[
    "flork-mono",
    "neon-cyber",
    "pastel-anime",
    "manga-shonen",
    "eva-mecha",
    "ghibli-botanical",
    "bc-asta",
    "bc-yuno",
    "bc-yami",
    "transparent-minimal",
];

pub const VOICE_KEYS: &[&str] = &[
    "default",
    "anime-cute",
    "anime-jp",
    "kawaii-soft",
    "energetic",
    "deep-narrator",
    "demon-boss",
    "robot-mecha",
    "en-brian",
];

pub const LANG_KEYS: &[&str] = &["id", "en", "ja"];
pub const REGIONS: &[&str] = &["ap", "na", "eu", "kr", "latam", "br"];
pub const FONTS: &[&str] = &["default", "sans", "mono", "serif", "display", "rounded"];
pub const LAYOUTS: &[&str] = &["card", "compact", "pill"];
pub const DIVISIONS: &[&str] = &["I", "II", "III", "IV", "V"];
pub const VAL_TIERS: &[(u32, &str)] = &[
    (0, "Unranked"),
    (3, "Iron 1"),
    (6, "Bronze 1"),
    (9, "Silver 1"),
    (12, "Gold 1"),
    (15, "Platinum 1"),
    (18, "Diamond 1"),
    (21, "Ascendant 1"),
    (24, "Immortal 1"),
    (27, "Radiant"),
];

pub struct ThemeMeta {
    pub id: &'static str,
    pub name_id: &'static str,
    pub name_en: &'static str,
    pub tag_id: &'static str,
    pub tag_en: &'static str,
    pub desc_id: &'static str,
    pub desc_en: &'static str,
    pub bg: &'static str,
    pub text: &'static str,
    pub accent: &'static str,
    pub accent2: &'static str,
    pub border: &'static str,
    pub radius: u32,
    pub transparent: bool,
    pub style_kind: i32,
}

pub const THEMES_META: &[ThemeMeta] = &[
    ThemeMeta {
        id: "flork-mono", name_id: "Flork Mono", name_en: "Flork Mono",
        tag_id: "Hitam Putih", tag_en: "Monochrome",
        desc_id: "Kartu komik hitam-putih tegas dengan shadow keras & badge miring.",
        desc_en: "Crisp monochrome comic card with hard shadow & tilted badge.",
        bg: "#ffffff", text: "#111111", accent: "#111111", accent2: "#3f3f46", border: "#111111",
        radius: 10, transparent: false, style_kind: 0,
    },
    ThemeMeta {
        id: "neon-cyber", name_id: "Neon Cyber", name_en: "Neon Cyber",
        tag_id: "HUD Futuristik", tag_en: "Cyber HUD",
        desc_id: "Sudut chamfer taktis, rail laser kiri, dan aksen cyan-magenta.",
        desc_en: "Tactical HUD frame, laser left rail, and cyan-magenta glow.",
        bg: "#070b18", text: "#e0f2fe", accent: "#22d3ee", accent2: "#e879f9", border: "#22d3ee",
        radius: 2, transparent: false, style_kind: 1,
    },
    ThemeMeta {
        id: "pastel-anime", name_id: "Pastel Anime", name_en: "Pastel Anime",
        tag_id: "Awan Manis", tag_en: "Soft Cloud",
        desc_id: "Kartu membulat pink-lilac dengan bingkai ganda lembut & kilau.",
        desc_en: "Rounded pink-lilac frame with delicate inner border & sparkle.",
        bg: "#fff4f8", text: "#581c59", accent: "#ec4899", accent2: "#a855f7", border: "#f9a8d4",
        radius: 18, transparent: false, style_kind: 2,
    },
    ThemeMeta {
        id: "manga-shonen", name_id: "Manga Shonen", name_en: "Manga Shonen",
        tag_id: "Anime Aksi", tag_en: "Action Anime",
        desc_id: "Panel manga kontras berbingkai tebal & bayangan merah aksi.",
        desc_en: "Bold thick-framed manga panel with crimson action drop shadow.",
        bg: "#fafafa", text: "#0a0a0a", accent: "#dc2626", accent2: "#facc15", border: "#0a0a0a",
        radius: 0, transparent: false, style_kind: 3,
    },
    ThemeMeta {
        id: "eva-mecha", name_id: "EVA Mecha", name_en: "EVA Mecha",
        tag_id: "Unit-01", tag_en: "Unit-01",
        desc_id: "Kokpit ungu-obsidian dengan strip hazard oranye & bingkai hijau.",
        desc_en: "Dark violet cockpit HUD with orange hazard strip & lime frame.",
        bg: "#110a1f", text: "#f5f3ff", accent: "#f97316", accent2: "#84cc16", border: "#84cc16",
        radius: 0, transparent: false, style_kind: 4,
    },
    ThemeMeta {
        id: "ghibli-botanical", name_id: "Ghibli Botanical", name_en: "Ghibli Botanical",
        tag_id: "Klasik Hangat", tag_en: "Warm Serif",
        desc_id: "Plakat perkamen krem berbingkai daun sage & trim emas klasik.",
        desc_en: "Warm parchment plaque framed with botanical sage & antique gold.",
        bg: "#fbf6ec", text: "#2f2419", accent: "#3f6a4f", accent2: "#b08946", border: "#5f7f67",
        radius: 14, transparent: false, style_kind: 5,
    },
    ThemeMeta {
        id: "bc-asta", name_id: "Asta", name_en: "Asta",
        tag_id: "Black Clover", tag_en: "Black Clover",
        desc_id: "Grimoire hitam beraksen tebasan merah anti-sihir & sudut tegas.",
        desc_en: "Obsidian anti-magic grimoire with crimson slashes & sharp edges.",
        bg: "#141114", text: "#f5f5f4", accent: "#dc2626", accent2: "#7f1d1d", border: "#dc2626",
        radius: 0, transparent: false, style_kind: 6,
    },
    ThemeMeta {
        id: "bc-yuno", name_id: "Yuno", name_en: "Yuno",
        tag_id: "Black Clover", tag_en: "Black Clover",
        desc_id: "Aura angin zamrud Golden Dawn dengan bingkai emas kerajaan.",
        desc_en: "Golden Dawn emerald wind crest framed with refined gold trim.",
        bg: "#f2fbf7", text: "#0f3d32", accent: "#10b981", accent2: "#d4af37", border: "#10b981",
        radius: 12, transparent: false, style_kind: 7,
    },
    ThemeMeta {
        id: "bc-yami", name_id: "Capt. Yami", name_en: "Capt. Yami",
        tag_id: "Black Clover", tag_en: "Black Clover",
        desc_id: "Retakan sihir dimensi gelap ungu-hitam dengan pilar pinggir emas.",
        desc_en: "Void dimension slash aura in obsidian violet with gold pillars.",
        bg: "#08050f", text: "#f8f5ff", accent: "#eab308", accent2: "#9333ea", border: "#eab308",
        radius: 2, transparent: false, style_kind: 8,
    },
    ThemeMeta {
        id: "transparent-minimal", name_id: "Transparan", name_en: "Transparent",
        tag_id: "Tanpa Kotak", tag_en: "Boxless",
        desc_id: "100% transparan tanpa kotak — teks mengambang tegas di atas game.",
        desc_en: "100% boxless transparent overlay — crisp text over gameplay.",
        bg: "#0c1426", text: "#ffffff", accent: "#f5c84b", accent2: "#fde047", border: "#94a3b8",
        radius: 0, transparent: true, style_kind: 9,
    },
];

pub fn parse_hex_color(hex: &str, fallback: Color) -> Color {
    let clean = hex.trim().trim_start_matches('#');
    if clean.len() == 3 {
        let r = u8::from_str_radix(&clean[0..1], 16).ok().map(|v| v * 17);
        let g = u8::from_str_radix(&clean[1..2], 16).ok().map(|v| v * 17);
        let b = u8::from_str_radix(&clean[2..3], 16).ok().map(|v| v * 17);
        if let (Some(r), Some(g), Some(b)) = (r, g, b) {
            return Color::from_rgb_u8(r, g, b);
        }
    } else if clean.len() >= 6 {
        let r = u8::from_str_radix(&clean[0..2], 16).ok();
        let g = u8::from_str_radix(&clean[2..4], 16).ok();
        let b = u8::from_str_radix(&clean[4..6], 16).ok();
        if let (Some(r), Some(g), Some(b)) = (r, g, b) {
            return Color::from_rgb_u8(r, g, b);
        }
    }
    fallback
}

pub fn with_opacity(c: Color, op: f32) -> Color {
    Color::from_argb_u8((op.clamp(0.0, 1.0) * 255.0).round() as u8, c.red(), c.green(), c.blue())
}

pub fn find_theme_meta(id: &str) -> &'static ThemeMeta {
    THEMES_META.iter().find(|t| t.id == id).unwrap_or(&THEMES_META[0])
}

pub fn apply_palette_to_config(cfg: &mut AppConfig, t: &ThemeMeta) {
    cfg.likes.bg_color = t.bg.to_string();
    cfg.likes.text_color = t.text.to_string();
    cfg.likes.accent_color = t.accent.to_string();
    cfg.likes.border_radius = t.radius;
    cfg.likes.bg_opacity = if t.transparent { 0.0 } else { 0.96 };

    cfg.alerts.bg_color = t.bg.to_string();
    cfg.alerts.text_color = t.text.to_string();
    cfg.alerts.border_radius = t.radius;
    cfg.alerts.bg_opacity = if t.transparent { 0.0 } else { 0.96 };

    cfg.valorant.bg_color = t.bg.to_string();
    cfg.valorant.text_color = t.text.to_string();
    cfg.valorant.accent_color = t.accent.to_string();
    cfg.valorant.border_radius = t.radius;
    cfg.valorant.bg_opacity = if t.transparent { 0.0 } else { 0.96 };

    cfg.mlbb.bg_color = t.bg.to_string();
    cfg.mlbb.text_color = t.text.to_string();
    cfg.mlbb.accent_color = t.accent.to_string();
    cfg.mlbb.border_radius = t.radius;
    cfg.mlbb.bg_opacity = if t.transparent { 0.0 } else { 0.96 };

    cfg.music.bg_color = t.bg.to_string();
    cfg.music.text_color = t.text.to_string();
    cfg.music.accent_color = t.accent.to_string();
    cfg.music.border_radius = t.radius;
    cfg.music.bg_opacity = if t.transparent { 0.0 } else { 0.96 };

    cfg.gifters.bg_color = t.bg.to_string();
    cfg.gifters.text_color = t.text.to_string();
    cfg.gifters.accent_color = t.accent.to_string();
    cfg.gifters.border_radius = t.radius;
    cfg.gifters.bg_opacity = if t.transparent { 0.0 } else { 0.96 };
}

pub fn load_mlbb_slint_image(tier_id: u32) -> Image {
    let bytes = embedded_mlbb_badge_png(tier_id)
        .or_else(|| embedded_mlbb_badge_png(0))
        .unwrap_or(&[]);
    decode_slint_image(bytes)
}

pub fn load_valorant_slint_image(tier_id: u32) -> Image {
    let bytes = forminge_core::valorant::embedded_valorant_badge_png(tier_id)
        .or_else(|| forminge_core::valorant::embedded_valorant_badge_png(0))
        .unwrap_or(&[]);
    decode_slint_image(bytes)
}

pub fn load_asset_slint_image(data_dir: &Path, filename: &str) -> Option<Image> {
    if !is_safe_filename(filename) {
        return None;
    }
    let path = assets_dir(data_dir).join(filename);
    let bytes = std::fs::read(path).ok()?;
    let img = image::load_from_memory(&bytes).ok()?.to_rgba8();
    let buf = SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(img.as_raw(), img.width(), img.height());
    Some(Image::from_rgba8(buf))
}

pub fn decode_slint_image(bytes: &[u8]) -> Image {
    if let Ok(img) = image::load_from_memory(bytes) {
        let rgba = img.to_rgba8();
        let buf = SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(rgba.as_raw(), rgba.width(), rgba.height());
        return Image::from_rgba8(buf);
    }
    Image::default()
}

pub fn load_app_icon_rgba() -> Option<(Vec<u8>, u32, u32)> {
    const LOGO: &[u8] = include_bytes!("../ui/images/logo.png");
    let img = image::load_from_memory(LOGO).ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    Some((img.into_raw(), w, h))
}
