use egui::Color32;
use forminge_core::AppConfig;

#[derive(Clone, Copy)]
pub struct ThemeDef {
    pub id: &'static str,
    pub name_id: &'static str,
    pub name_en: &'static str,
    pub tag_id: &'static str,
    pub tag_en: &'static str,
    pub desc_id: &'static str,
    pub desc_en: &'static str,
    pub bg_hex: &'static str,
    pub text_hex: &'static str,
    pub accent_hex: &'static str,
    pub accent2_hex: &'static str,
    pub border_hex: &'static str,
    pub radius: u32,
    pub transparent: bool,
}

pub const THEMES: &[ThemeDef] = &[
    ThemeDef {
        id: "flork-mono",
        name_id: "Flork Mono",
        name_en: "Flork Mono",
        tag_id: "Hitam Putih",
        tag_en: "Monochrome",
        desc_id: "Kartu komik hitam-putih tegas dengan shadow keras & badge miring.",
        desc_en: "Crisp monochrome comic card with hard offset shadow & tilted badge.",
        bg_hex: "#ffffff",
        text_hex: "#111111",
        accent_hex: "#111111",
        accent2_hex: "#3f3f46",
        border_hex: "#111111",
        radius: 10,
        transparent: false,
    },
    ThemeDef {
        id: "neon-cyber",
        name_id: "Neon Cyber",
        name_en: "Neon Cyber",
        tag_id: "HUD Futuristik",
        tag_en: "Futuristic HUD",
        desc_id: "Potongan chamfer sudut, garis scanline, dan gradien cyan-magenta.",
        desc_en: "Chamfered HUD frame, scanlines, and glowing cyan-magenta accents.",
        bg_hex: "#070b18",
        text_hex: "#e0f2fe",
        accent_hex: "#22d3ee",
        accent2_hex: "#e879f9",
        border_hex: "#22d3ee",
        radius: 0,
        transparent: false,
    },
    ThemeDef {
        id: "pastel-anime",
        name_id: "Pastel Anime",
        name_en: "Pastel Anime",
        tag_id: "Awan Manis",
        tag_en: "Soft Cloud",
        desc_id: "Kartu membulat pink-lilac dengan aksen jahitan putus-putus & kilau.",
        desc_en: "Rounded pink-lilac cloud frame with dashed inner stitching & sparkles.",
        bg_hex: "#fff4f8",
        text_hex: "#581c59",
        accent_hex: "#ec4899",
        accent2_hex: "#a855f7",
        border_hex: "#f9a8d4",
        radius: 28,
        transparent: false,
    },
    ThemeDef {
        id: "manga-shonen",
        name_id: "Manga Shonen",
        name_en: "Manga Shonen",
        tag_id: "Anime Aksi",
        tag_en: "Action Anime",
        desc_id: "Panel manga miring berbingkai tebal, speedlines, dan shadow merah.",
        desc_en: "Skewed thick-bordered manga panel with speedlines & crimson shadow.",
        bg_hex: "#fafafa",
        text_hex: "#0a0a0a",
        accent_hex: "#dc2626",
        accent2_hex: "#facc15",
        border_hex: "#0a0a0a",
        radius: 0,
        transparent: false,
    },
    ThemeDef {
        id: "eva-mecha",
        name_id: "EVA Mecha",
        name_en: "EVA Mecha",
        tag_id: "Unit-01",
        tag_en: "Unit-01",
        desc_id: "Console kokpit ungu gelap dengan strip bahaya oranye & bingkai hijau.",
        desc_en: "Dark violet cockpit HUD with hazard tape stripes & neon lime frame.",
        bg_hex: "#110a1f",
        text_hex: "#f5f3ff",
        accent_hex: "#f97316",
        accent2_hex: "#84cc16",
        border_hex: "#84cc16",
        radius: 0,
        transparent: false,
    },
    ThemeDef {
        id: "ghibli-botanical",
        name_id: "Ghibli Botanical",
        name_en: "Ghibli Botanical",
        tag_id: "Klasik Hangat",
        tag_en: "Warm Serif",
        desc_id: "Plakat perkamen krem berbingkai daun sage & garis emas klasik.",
        desc_en: "Warm parchment plaque framed with botanical sage & antique gold lines.",
        bg_hex: "#fbf6ec",
        text_hex: "#2f2419",
        accent_hex: "#3f6a4f",
        accent2_hex: "#b08946",
        border_hex: "#5f7f67",
        radius: 14,
        transparent: false,
    },
    ThemeDef {
        id: "bc-asta",
        name_id: "Asta",
        name_en: "Asta",
        tag_id: "Black Clover",
        tag_en: "Black Clover",
        desc_id: "Grimoire hitam beraksen tebasan merah anti-sihir & tepi sudut tajam.",
        desc_en: "Obsidian anti-magic grimoire with crimson slashes & beveled edges.",
        bg_hex: "#141114",
        text_hex: "#f5f5f4",
        accent_hex: "#dc2626",
        accent2_hex: "#7f1d1d",
        border_hex: "#dc2626",
        radius: 0,
        transparent: false,
    },
    ThemeDef {
        id: "bc-yuno",
        name_id: "Yuno",
        name_en: "Yuno",
        tag_id: "Black Clover",
        tag_en: "Black Clover",
        desc_id: "Aura angin zamrud Golden Dawn dengan list emas kerajaan yang bersih.",
        desc_en: "Golden Dawn emerald wind crest framed with refined royal gold trim.",
        bg_hex: "#f2fbf7",
        text_hex: "#0f3d32",
        accent_hex: "#10b981",
        accent2_hex: "#d4af37",
        border_hex: "#10b981",
        radius: 10,
        transparent: false,
    },
    ThemeDef {
        id: "bc-yami",
        name_id: "Capt. Yami",
        name_en: "Capt. Yami",
        tag_id: "Black Clover",
        tag_en: "Black Clover",
        desc_id: "Retakan sihir dimensi gelap ungu-hitam dengan pilar pinggir emas.",
        desc_en: "Void dimension slash aura in obsidian violet with gilded side pillars.",
        bg_hex: "#08050f",
        text_hex: "#f8f5ff",
        accent_hex: "#eab308",
        accent2_hex: "#9333ea",
        border_hex: "#eab308",
        radius: 2,
        transparent: false,
    },
    ThemeDef {
        id: "transparent-minimal",
        name_id: "Transparan",
        name_en: "Transparent",
        tag_id: "Tanpa Kotak",
        tag_en: "Boxless",
        desc_id: "100% transparan tanpa kotak/background — teks mengambang tegas di game.",
        desc_en: "100% boxless transparent overlay — crisp floating text over gameplay.",
        bg_hex: "#111827",
        text_hex: "#ffffff",
        accent_hex: "#f5c84b",
        accent2_hex: "#fde047",
        border_hex: "#9ca3af",
        radius: 0,
        transparent: true,
    },
];

pub fn find_theme(id: &str) -> &'static ThemeDef {
    THEMES
        .iter()
        .find(|t| t.id == id)
        .unwrap_or(&THEMES[0])
}

pub fn resolve_widget_theme(cfg: &AppConfig, widget: &str) -> &'static ThemeDef {
    let ov = match widget {
        "likes" => cfg.themes.likes.as_str(),
        "alerts" => cfg.themes.alerts.as_str(),
        "avatar" => cfg.themes.avatar.as_str(),
        "valorant" => cfg.themes.valorant.as_str(),
        "mlbb" => cfg.themes.mlbb.as_str(),
        _ => "inherit",
    };
    let chosen = if ov != "inherit" && !ov.is_empty() {
        ov
    } else {
        cfg.themes.global.as_str()
    };
    find_theme(chosen)
}

pub fn hex_to_color32(hex: &str, fallback: Color32) -> Color32 {
    let clean = hex.trim().trim_start_matches('#');
    if clean.len() == 3 {
        let r = u8::from_str_radix(&clean[0..1], 16).ok().map(|v| v * 17);
        let g = u8::from_str_radix(&clean[1..2], 16).ok().map(|v| v * 17);
        let b = u8::from_str_radix(&clean[2..3], 16).ok().map(|v| v * 17);
        if let (Some(r), Some(g), Some(b)) = (r, g, b) {
            return Color32::from_rgb(r, g, b);
        }
    } else if clean.len() >= 6 {
        let r = u8::from_str_radix(&clean[0..2], 16).ok();
        let g = u8::from_str_radix(&clean[2..4], 16).ok();
        let b = u8::from_str_radix(&clean[4..6], 16).ok();
        if let (Some(r), Some(g), Some(b)) = (r, g, b) {
            return Color32::from_rgb(r, g, b);
        }
    }
    fallback
}

pub fn color32_to_hex(c: Color32) -> String {
    format!("#{:02x}{:02x}{:02x}", c.r(), c.g(), c.b())
}

pub fn apply_opacity(c: Color32, opacity: f32) -> Color32 {
    let a = (opacity.clamp(0.0, 1.0) * 255.0).round() as u8;
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

pub fn apply_palette_to_config(cfg: &mut AppConfig, theme: &ThemeDef) {
    let bg = theme.bg_hex.to_string();
    let tx = theme.text_hex.to_string();
    let ac = theme.accent_hex.to_string();
    let r = theme.radius;

    cfg.likes.bg_color = bg.clone();
    cfg.likes.text_color = tx.clone();
    cfg.likes.accent_color = ac.clone();
    cfg.likes.border_radius = r;
    cfg.likes.bg_opacity = if theme.transparent { 0.0 } else { 0.96 };

    cfg.alerts.bg_color = bg.clone();
    cfg.alerts.text_color = tx.clone();
    cfg.alerts.border_radius = r;
    cfg.alerts.bg_opacity = if theme.transparent { 0.0 } else { 0.96 };

    cfg.valorant.bg_color = bg.clone();
    cfg.valorant.text_color = tx.clone();
    cfg.valorant.accent_color = ac.clone();
    cfg.valorant.border_radius = r;
    cfg.valorant.bg_opacity = if theme.transparent { 0.0 } else { 0.96 };

    cfg.mlbb.bg_color = if theme.id == "flork-mono" {
        "#0e1526".to_string()
    } else {
        bg
    };
    cfg.mlbb.text_color = if theme.id == "flork-mono" {
        "#ffffff".to_string()
    } else {
        tx
    };
    cfg.mlbb.accent_color = if theme.id == "flork-mono" {
        "#f5c84b".to_string()
    } else {
        ac
    };
    cfg.mlbb.border_radius = r;
    cfg.mlbb.bg_opacity = if theme.transparent { 0.0 } else { 0.96 };
}

pub fn theme_color_edit_hex(ui: &mut egui::Ui, label: &str, hex: &mut String) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(label);
        let mut c = hex_to_color32(hex, Color32::BLACK);
        if ui.color_edit_button_srgba(&mut c).changed() {
            *hex = color32_to_hex(c);
            changed = true;
        }
        let resp = ui.add(egui::TextEdit::singleline(hex).desired_width(78.0));
        if resp.changed() {
            changed = true;
        }
    });
    changed
}
