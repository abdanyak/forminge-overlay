use super::{card_title, draw_checkerboard, flork_card, page_header, primary_btn, secondary_btn};
use crate::app::FormingeApp;
use crate::theme_defs::{apply_palette_to_config, find_theme, hex_to_color32, ThemeDef, THEMES};
use egui::{Color32, FontId, Rect, RichText, Rounding, Stroke, Vec2};

pub fn render(app: &mut FormingeApp, ui: &mut egui::Ui) {
    let en = app.is_en();
    page_header(
        ui,
        if en { "Overlay Themes (10 Styles)" } else { "Tema Overlay (10 Model)" },
        if en {
            "Pick one theme for all overlays or customize each overlay individually — includes Boxless Transparent mode."
        } else {
            "Pilih 1 tema untuk seluruh overlay atau atur satuan per overlay — sudah termasuk tema Transparan (Tanpa Kotak)."
        },
    );

    // Per-overlay selector card
    flork_card(ui, |ui| {
        card_title(ui, if en { "Individual Overlay Theme Override" } else { "Atur Tema Satuan per Overlay" });
        let mut changed = false;
        ui.horizontal_wrapped(|ui| {
            let fields: &mut [(&str, &mut String)] = &mut [
                ("Likes", &mut app.config.themes.likes),
                ("Alerts", &mut app.config.themes.alerts),
                ("Avatar", &mut app.config.themes.avatar),
                ("Valorant", &mut app.config.themes.valorant),
                ("MLBB", &mut app.config.themes.mlbb),
            ];
            for (label, target) in fields {
                ui.vertical(|ui| {
                    ui.label(RichText::new(*label).size(11.5).strong());
                    let cur_text = if target.as_str() == "inherit" {
                        if en { "Follow Global" } else { "Ikut Global" }.to_string()
                    } else {
                        let t = find_theme(target);
                        if en { t.name_en } else { t.name_id }.to_string()
                    };
                    egui::ComboBox::from_id_salt(format!("theme_ov_{label}"))
                        .selected_text(cur_text)
                        .width(148.0)
                        .show_ui(ui, |ui| {
                            if ui
                                .selectable_label(target.as_str() == "inherit", if en { "Follow Global" } else { "Ikut Global" })
                                .clicked()
                            {
                                **target = "inherit".to_string();
                                changed = true;
                            }
                            for t in THEMES {
                                let nm = if en { t.name_en } else { t.name_id };
                                if ui.selectable_label(target.as_str() == t.id, nm).clicked() {
                                    **target = t.id.to_string();
                                    changed = true;
                                }
                            }
                        });
                });
            }
        });
        if changed {
            app.save_config();
        }
    });

    // 10 Theme Gallery Grid (native egui::Painter cards — zero iframes/WebView!)
    let mut apply_global: Option<&'static ThemeDef> = None;
    let mut apply_mlbb_only: Option<&'static ThemeDef> = None;

    let cols = 3usize;
    let gap = 12.0_f32;
    let card_w = ((ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32).clamp(240.0, 340.0);
    for chunk in THEMES.chunks(cols) {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for theme in chunk {
                let is_active = app.config.themes.global == theme.id;
                egui::Frame::NONE
                    .fill(Color32::WHITE)
                    .stroke(Stroke::new(if is_active { 2.5_f32 } else { 1.3_f32 }, Color32::BLACK))
                    .corner_radius(Rounding::same(10))
                    .inner_margin(egui::Margin::same(10))
                    .show(ui, |ui| {
                        let inner_w = card_w - 20.0;
                        ui.set_width(inner_w);
                        ui.set_max_width(inner_w);
                        ui.vertical(|ui| {
                            // Native visual preview banner
                            let (prev_rect, _) = ui.allocate_exact_size(Vec2::new(inner_w, 92.0), egui::Sense::hover());
                            paint_theme_preview(ui.painter(), prev_rect, theme);

                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(if en { theme.name_en } else { theme.name_id })
                                        .strong()
                                        .size(14.0)
                                        .color(Color32::BLACK),
                                );
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    egui::Frame::NONE
                                        .fill(if is_active { Color32::BLACK } else { Color32::from_gray(236) })
                                        .corner_radius(Rounding::same(4))
                                        .inner_margin(egui::Margin::symmetric(6, 2))
                                        .show(ui, |ui| {
                                            let lbl = if is_active {
                                                if en { "ACTIVE" } else { "AKTIF" }
                                            } else if en {
                                                theme.tag_en
                                            } else {
                                                theme.tag_id
                                            };
                                            ui.label(
                                                RichText::new(lbl)
                                                    .size(10.0)
                                                    .strong()
                                                    .color(if is_active { Color32::WHITE } else { Color32::BLACK }),
                                            );
                                        });
                                });
                            });
                            ui.add(
                                egui::Label::new(
                                    RichText::new(if en { theme.desc_en } else { theme.desc_id })
                                        .size(11.0)
                                        .color(Color32::from_gray(85)),
                                )
                                .wrap(),
                            );
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                if primary_btn(ui, if en { "Apply All" } else { "Pakai Semua" }).clicked() {
                                    apply_global = Some(theme);
                                }
                                if secondary_btn(ui, "MLBB").clicked() {
                                    apply_mlbb_only = Some(theme);
                                }
                            });
                        });
                    });
            }
        });
        ui.add_space(10.0);
    }

    if let Some(theme) = apply_global {
        app.config.themes.global = theme.id.to_string();
        app.config.themes.likes = "inherit".to_string();
        app.config.themes.alerts = "inherit".to_string();
        app.config.themes.avatar = "inherit".to_string();
        app.config.themes.valorant = "inherit".to_string();
        app.config.themes.mlbb = "inherit".to_string();
        apply_palette_to_config(&mut app.config, theme);
        app.save_config();
    }
    if let Some(theme) = apply_mlbb_only {
        app.config.themes.mlbb = theme.id.to_string();
        if theme.transparent {
            app.config.mlbb.bg_opacity = 0.0;
        } else {
            app.config.mlbb.bg_color = theme.bg_hex.to_string();
            app.config.mlbb.text_color = theme.text_hex.to_string();
            app.config.mlbb.accent_color = theme.accent_hex.to_string();
            app.config.mlbb.border_radius = theme.radius;
            app.config.mlbb.bg_opacity = 0.96;
        }
        app.save_config();
    }
}

fn paint_theme_preview(painter: &egui::Painter, rect: Rect, t: &ThemeDef) {
    draw_checkerboard(painter, rect, 10.0);
    let inner = rect.shrink(10.0);
    let bg = hex_to_color32(t.bg_hex, Color32::WHITE);
    let tx = hex_to_color32(t.text_hex, Color32::BLACK);
    let ac = hex_to_color32(t.accent_hex, Color32::BLACK);
    let ac2 = hex_to_color32(t.accent2_hex, ac);
    let brd = hex_to_color32(t.border_hex, Color32::BLACK);
    let rad = (t.radius.min(18)) as f32;

    if t.transparent {
        // Boxless transparent floating preview over dark backdrop strip
        painter.rect_filled(rect, 6.0, Color32::from_rgba_unmultiplied(15, 23, 42, 165));
        painter.text(
            egui::pos2(inner.left() + 8.0, inner.top() + 18.0),
            egui::Align2::LEFT_CENTER,
            "Mythical Immortal",
            FontId::proportional(13.5),
            ac,
        );
        painter.text(
            egui::pos2(inner.left() + 8.0, inner.top() + 40.0),
            egui::Align2::LEFT_CENTER,
            "★ 500 / 1000",
            FontId::proportional(16.0),
            Color32::WHITE,
        );
        let bar = Rect::from_min_size(egui::pos2(inner.left() + 8.0, inner.top() + 56.0), Vec2::new(inner.width() - 16.0, 6.0));
        painter.rect_filled(bar, 3.0, Color32::from_rgba_unmultiplied(0, 0, 0, 140));
        let fill = Rect::from_min_size(bar.min, Vec2::new(bar.width() * 0.55, bar.height()));
        painter.rect_filled(fill, 3.0, ac);
        return;
    }

    if t.id == "flork-mono" || t.id == "manga-shonen" {
        let shadow_c = if t.id == "manga-shonen" { ac } else { Color32::BLACK };
        painter.rect_filled(inner.translate(Vec2::new(4.0, 4.0)), rad, shadow_c);
    }

    painter.rect_filled(inner, rad, bg);
    painter.rect_stroke(inner, rad, Stroke::new(2.0, brd), egui::StrokeKind::Inside);

    // Distinct structural accents per theme
    match t.id {
        "neon-cyber" | "bc-asta" => {
            let rail = Rect::from_min_size(inner.min, Vec2::new(5.0, inner.height()));
            painter.rect_filled(rail, 0.0, ac);
        }
        "eva-mecha" => {
            let strip = Rect::from_min_size(inner.min, Vec2::new(inner.width(), 6.0));
            painter.rect_filled(strip, 0.0, ac);
        }
        "bc-yami" => {
            let rift = Rect::from_min_size(inner.min, Vec2::new(inner.width(), 4.0));
            painter.rect_filled(rift, 0.0, ac2);
        }
        "pastel-anime" | "ghibli-botanical" | "bc-yuno" => {
            painter.rect_stroke(inner.shrink(4.0), (rad - 3.0).max(0.0), Stroke::new(1.0, ac2), egui::StrokeKind::Inside);
        }
        _ => {}
    }

    painter.text(
        egui::pos2(inner.left() + 14.0, inner.top() + 18.0),
        egui::Align2::LEFT_CENTER,
        if t.id == "bc-asta" { "♣ ANTI-MAGIC" } else if t.id == "bc-yami" { "DARK MAGIC" } else if t.id == "neon-cyber" { "SYS // LIVE" } else { "LIKE GOAL" },
        FontId::proportional(10.5),
        ac,
    );
    painter.text(
        egui::pos2(inner.left() + 14.0, inner.top() + 38.0),
        egui::Align2::LEFT_CENTER,
        "12,450 / 20,000",
        FontId::proportional(13.5),
        tx,
    );
    let bar = Rect::from_min_size(egui::pos2(inner.left() + 14.0, inner.top() + 55.0), Vec2::new(inner.width() - 28.0, 9.0));
    painter.rect_filled(bar, (rad * 0.5).min(5.0), Color32::from_rgba_unmultiplied(120, 120, 120, 50));
    painter.rect_filled(
        Rect::from_min_size(bar.min, Vec2::new(bar.width() * 0.62, bar.height())),
        (rad * 0.5).min(5.0),
        ac,
    );
}
