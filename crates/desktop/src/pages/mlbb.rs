use super::{card_title, danger_btn, draw_checkerboard, flork_card, page_header, primary_btn, secondary_btn};
use crate::app::{FormingeApp, Page};
use crate::theme_defs::{apply_opacity, hex_to_color32, resolve_widget_theme, theme_color_edit_hex};
use egui::{Color32, FontId, Rect, RichText, Rounding, Stroke, Vec2};
use forminge_core::mlbb::{apply_match_result, display_rank_label, set_manual_rank, set_manual_wl, tier_name_for_id};
use forminge_core::state::WsMessage;

const DIVISIONS: &[&str] = &["I", "II", "III", "IV", "V"];
const FONTS: &[(&str, &str)] = &[
    ("default", "Default Tema"),
    ("sans", "Modern Sans"),
    ("mono", "Tech Mono"),
    ("serif", "Classic Serif"),
    ("display", "Bold Display"),
    ("rounded", "Rounded"),
];

pub fn render(app: &mut FormingeApp, ui: &mut egui::Ui) {
    let en = app.is_en();
    page_header(
        ui,
        "Mobile Legends Rank",
        if en {
            "Star progress bar, direct WIN/LOSE editing, 10 themes (including transparent boxless), font/color/scale, and free Canvas positioning."
        } else {
            "Progress bar bintang 1000+, edit manual Tier/Bintang/WIN/LOSE, 10 tema (termasuk transparan tanpa kotak), font/warna/skala, dan posisi bebas."
        },
    );

    // 1. Live Native Preview (matches image.png!)
    flork_card(ui, |ui| {
        ui.horizontal(|ui| {
            card_title(ui, if en { "Live MLBB Card Preview" } else { "Preview Kartu MLBB" });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if secondary_btn(ui, if en { "Move in Canvas" } else { "Tarik di Canvas" }).clicked() {
                    app.config.canvas.mlbb.visible = true;
                    app.canvas_selected = Some("mlbb".to_string());
                    app.save_config();
                    app.active_page = Page::Canvas;
                }
                if secondary_btn(ui, if en { "Copy URL" } else { "Salin URL" }).clicked() {
                    let u = app.overlay_url("/overlay/mlbb");
                    app.copy_text(&u, "MLBB Overlay");
                }
            });
        });

        let preview_w = (ui.available_width().min(500.0) * app.config.mlbb.scale.clamp(0.7, 1.3)).min(ui.available_width());
        let preview_h = 158.0;
        let (rect, _) = ui.allocate_exact_size(Vec2::new(preview_w, preview_h), egui::Sense::hover());
        paint_mlbb_card(ui.painter(), rect, app);
    });

    // 2. Quick WIN / LOSE Counter
    flork_card(ui, |ui| {
        card_title(ui, if en { "WIN / LOSE Session Counter" } else { "Counter WIN / LOSE Sesi" });
        ui.horizontal_wrapped(|ui| {
            if primary_btn(ui, "+1 WIN (★ +1)").clicked() {
                mutate_mlbb(app, |m| apply_match_result(m, true, 1));
            }
            if secondary_btn(ui, "+2 WIN (★ +2)").clicked() {
                mutate_mlbb(app, |m| apply_match_result(m, true, 2));
            }
            if danger_btn(ui, "+1 LOSE (★ -1)").clicked() {
                mutate_mlbb(app, |m| apply_match_result(m, false, 1));
            }
            if secondary_btn(ui, "-1 Win").clicked() {
                mutate_mlbb(app, |m| m.session_wins = m.session_wins.saturating_sub(1));
            }
            if secondary_btn(ui, "-1 Lose").clicked() {
                mutate_mlbb(app, |m| m.session_losses = m.session_losses.saturating_sub(1));
            }
            if secondary_btn(ui, if en { "Reset W/L" } else { "Reset W/L" }).clicked() {
                mutate_mlbb(app, |m| {
                    m.session_wins = 0;
                    m.session_losses = 0;
                    m.session_star_delta = 0;
                });
            }
        });
        ui.add_space(4.0);
        ui.label(
            RichText::new(format!(
                "Saat ini: {}  |  ★ {} / {}  |  WIN {} | LOSE {}  (Net {:+}★)",
                display_rank_label(&app.state.mlbb),
                app.state.mlbb.stars,
                app.config.mlbb.target_stars,
                app.state.mlbb.session_wins,
                app.state.mlbb.session_losses,
                app.state.mlbb.session_star_delta
            ))
            .size(12.0)
            .color(Color32::from_gray(70)),
        );
    });

    // 3. Edit Manual (Tier, Stars, Target, WIN/LOSE directly)
    flork_card(ui, |ui| {
        card_title(ui, if en { "Manual Edit (Tier, Stars, WIN/LOSE)" } else { "Edit Manual (Tier, Bintang, WIN/LOSE)" });
        ui.horizontal_wrapped(|ui| {
            ui.label("Tier:");
            egui::ComboBox::from_id_salt("mlbb_tier_cb")
                .selected_text(tier_name_for_id(app.mlbb_edit_tier))
                .width(170.0)
                .show_ui(ui, |ui| {
                    for id in 0..=9u32 {
                        ui.selectable_value(&mut app.mlbb_edit_tier, id, tier_name_for_id(id));
                    }
                });

            if app.mlbb_edit_tier < 6 {
                ui.label(if en { "Division:" } else { "Divisi:" });
                egui::ComboBox::from_id_salt("mlbb_div_cb")
                    .selected_text(&app.mlbb_edit_div)
                    .width(70.0)
                    .show_ui(ui, |ui| {
                        for d in DIVISIONS {
                            ui.selectable_value(&mut app.mlbb_edit_div, (*d).to_string(), *d);
                        }
                    });
            }

            ui.label(if en { "Stars:" } else { "Bintang:" });
            ui.add(egui::DragValue::new(&mut app.mlbb_edit_stars).range(0..=9999));

            ui.label("WIN:");
            ui.add(egui::DragValue::new(&mut app.mlbb_edit_wins).range(0..=99999));

            ui.label("LOSE:");
            ui.add(egui::DragValue::new(&mut app.mlbb_edit_losses).range(0..=99999));
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(if en { "Star Target (Progress Bar):" } else { "Target Bintang (Progress Bar):" });
            ui.add(egui::DragValue::new(&mut app.config.mlbb.target_stars).range(1..=100_000).speed(10));
            ui.label("Peak:");
            ui.add(egui::TextEdit::singleline(&mut app.mlbb_edit_peak).desired_width(150.0));
            if primary_btn(ui, if en { "Apply Manual Rank" } else { "Terapkan Rank & W/L" }).clicked() {
                let tier = app.mlbb_edit_tier;
                let div = if tier >= 6 { None } else { Some(app.mlbb_edit_div.clone()) };
                let stars = app.mlbb_edit_stars;
                let wins = app.mlbb_edit_wins;
                let losses = app.mlbb_edit_losses;
                let peak = Some(app.mlbb_edit_peak.clone());
                mutate_mlbb(app, move |m| {
                    set_manual_rank(m, tier, div, stars, peak);
                    set_manual_wl(m, Some(wins), Some(losses), None);
                });
                app.save_config();
            }
            if secondary_btn(ui, if en { "Sample (500/1000)" } else { "Contoh 500/1000" }).clicked() {
                app.mlbb_edit_tier = 9;
                app.mlbb_edit_stars = 500;
                app.mlbb_edit_wins = 128;
                app.mlbb_edit_losses = 72;
                app.mlbb_edit_peak = "Mythical Immortal".to_string();
                app.config.mlbb.target_stars = 1000;
                mutate_mlbb(app, |m| {
                    set_manual_rank(m, 9, None, 500, Some("Mythical Immortal".to_string()));
                    set_manual_wl(m, Some(128), Some(72), Some(56));
                });
                app.save_config();
            }
        });
    });

    // 4. Sinkron Otomatis (Honest Status + Optional Custom JSON Bridge)
    flork_card(ui, |ui| {
        card_title(ui, if en { "Account Auto-Sync (Optional Bridge)" } else { "Sinkron Otomatis Akun MLBB" });
        ui.horizontal_wrapped(|ui| {
            ui.label("Nickname:");
            ui.add(egui::TextEdit::singleline(&mut app.config.mlbb.nickname).desired_width(140.0));
            ui.label("Role ID:");
            ui.add(egui::TextEdit::singleline(&mut app.config.mlbb.role_id).desired_width(110.0));
            ui.label("Server ID:");
            ui.add(egui::TextEdit::singleline(&mut app.config.mlbb.server_id).desired_width(80.0));
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(if en { "Custom JSON Sync URL:" } else { "URL Endpoint Sync JSON (opsional):" });
            ui.add(
                egui::TextEdit::singleline(&mut app.config.mlbb.sync_url)
                    .hint_text("https://.../mlbb?id={role_id}&server={server_id}")
                    .desired_width(340.0),
            );
            if primary_btn(ui, if app.mlbb_syncing { "Syncing..." } else if en { "Sync Now" } else { "Cek / Sinkron" }).clicked() {
                app.sync_mlbb_now();
            }
        });
        ui.add_space(3.0);
        let note = app.state.mlbb.sync_message.as_deref().unwrap_or(
            if en {
                "Note: Moonton officially shut down MLBB Academy (battlereport/*) on June 30, 2026 (error 10407) with no public REST API for rank/stars. Use Manual Edit / +1 Win / +1 Lose, or plug in your own JSON bridge URL above."
            } else {
                "Info jujur: API resmi MLBB Academy (battlereport/*) ditutup Moonton pada 30 Juni 2026 (error 10407) dan belum ada REST API publik resmi untuk rank & bintang. Gunakan Edit Manual / +1 Win / +1 Lose, atau masukkan URL bridge JSON kustom di atas."
            },
        );
        egui::Frame::NONE
            .fill(Color32::from_rgb(254, 249, 195))
            .stroke(Stroke::new(1.0, Color32::from_rgb(202, 138, 4)))
            .corner_radius(Rounding::same(6))
            .inner_margin(egui::Margin::symmetric(10, 6))
            .show(ui, |ui| {
                ui.label(RichText::new(note).size(11.5).color(Color32::from_rgb(113, 63, 18)));
            });
    });

    // 5. Gaya & Ukuran (Font, Warna, Skala, Tema, Toggles)
    flork_card(ui, |ui| {
        card_title(ui, if en { "Style, Font, Colors & Scale" } else { "Gaya, Font, Warna & Skala" });
        ui.horizontal_wrapped(|ui| {
            if secondary_btn(ui, if en { "Preset: Dark Gold (Reference)" } else { "Preset: Gelap Emas" }).clicked() {
                app.config.themes.mlbb = "flork-mono".to_string();
                app.config.mlbb.bg_color = "#0e1526".to_string();
                app.config.mlbb.accent_color = "#f5c84b".to_string();
                app.config.mlbb.text_color = "#ffffff".to_string();
                app.config.mlbb.bg_opacity = 0.96;
                app.config.mlbb.border_radius = 18;
                app.save_config();
            }
            if secondary_btn(ui, if en { "Preset: Boxless Transparent" } else { "Preset: Transparan Tanpa Kotak" }).clicked() {
                app.config.themes.mlbb = "transparent-minimal".to_string();
                app.config.mlbb.bg_opacity = 0.0;
                app.save_config();
            }
            ui.checkbox(&mut app.config.canvas.mlbb.visible, if en { "Show in All-Overlays Canvas" } else { "Tampil di Semua Overlay" });
        });
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.label("Font:");
            let cur_font = FONTS
                .iter()
                .find(|(k, _)| *k == app.config.mlbb.font_family)
                .map(|(_, l)| *l)
                .unwrap_or("Default Tema");
            egui::ComboBox::from_id_salt("mlbb_font_cb")
                .selected_text(cur_font)
                .show_ui(ui, |ui| {
                    for (k, lbl) in FONTS {
                        ui.selectable_value(&mut app.config.mlbb.font_family, (*k).to_string(), *lbl);
                    }
                });
            ui.label("Layout:");
            egui::ComboBox::from_id_salt("mlbb_layout_cb")
                .selected_text(&app.config.mlbb.layout)
                .width(100.0)
                .show_ui(ui, |ui| {
                    for l in ["card", "compact", "pill"] {
                        ui.selectable_value(&mut app.config.mlbb.layout, l.to_string(), l);
                    }
                });
            ui.label(if en { "Scale:" } else { "Skala:" });
            ui.add(egui::Slider::new(&mut app.config.mlbb.scale, 0.5..=2.5).suffix("×"));
            ui.label(if en { "Font Size:" } else { "Ukuran:" });
            ui.add(egui::Slider::new(&mut app.config.mlbb.font_size, 12..=48).suffix("px"));
        });
        ui.horizontal_wrapped(|ui| {
            theme_color_edit_hex(ui, if en { "Accent:" } else { "Aksen:" }, &mut app.config.mlbb.accent_color);
            theme_color_edit_hex(ui, "BG:", &mut app.config.mlbb.bg_color);
            theme_color_edit_hex(ui, if en { "Text:" } else { "Teks:" }, &mut app.config.mlbb.text_color);
            ui.label(if en { "Opacity:" } else { "Opasitas:" });
            ui.add(egui::Slider::new(&mut app.config.mlbb.bg_opacity, 0.0..=1.0));
            ui.label(if en { "Radius:" } else { "Sudut:" });
            ui.add(egui::Slider::new(&mut app.config.mlbb.border_radius, 0..=48));
        });
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut app.config.mlbb.show_rank_icon, if en { "Rank Crest" } else { "Logo Rank" });
            ui.checkbox(&mut app.config.mlbb.show_stars, if en { "Stars" } else { "Bintang" });
            ui.checkbox(&mut app.config.mlbb.show_star_target, if en { "Target (/1000)" } else { "Target (/1000)" });
            ui.checkbox(&mut app.config.mlbb.show_star_bar, "Progress Bar");
            ui.checkbox(&mut app.config.mlbb.show_wl, "WIN / LOSE");
            ui.checkbox(&mut app.config.mlbb.show_net_stars, "Net ★");
            ui.checkbox(&mut app.config.mlbb.show_peak, "Peak");
            ui.checkbox(&mut app.config.mlbb.show_nickname, "Nickname");
        });
        if primary_btn(ui, if en { "Save MLBB Settings" } else { "Simpan Pengaturan MLBB" }).clicked() {
            app.save_config();
        }
    });
}

fn mutate_mlbb(app: &mut FormingeApp, f: impl FnOnce(&mut forminge_core::mlbb::MlbbState) + Send + 'static) {
    let ctx_c = app.ctx_core.clone();
    let tx = app.ui_tx.clone();
    app.rt.spawn(async move {
        let out = {
            let mut s = ctx_c.state.write().await;
            f(&mut s.mlbb);
            s.mlbb.clone()
        };
        ctx_c.broadcast(WsMessage::Mlbb(out.clone()));
        ctx_c.persist_session().await;
        let _ = tx.send(crate::app::UiEvent::MlbbSynced(out));
    });
}

pub fn paint_mlbb_card(painter: &egui::Painter, rect: Rect, app: &FormingeApp) {
    let t = resolve_widget_theme(&app.config, "mlbb");
    let is_trans = t.transparent;
    draw_checkerboard(painter, rect, 12.0);
    if is_trans {
        painter.rect_filled(rect, 8.0, Color32::from_rgba_unmultiplied(15, 23, 42, 165));
    }

    let bg_default = if t.id == "flork-mono" {
        Color32::from_rgb(14, 21, 38)
    } else {
        hex_to_color32(t.bg_hex, Color32::from_rgb(14, 21, 38))
    };
    let ac_default = if t.id == "flork-mono" {
        Color32::from_rgb(245, 200, 75)
    } else {
        hex_to_color32(t.accent_hex, Color32::from_rgb(245, 200, 75))
    };
    let tx_default = if t.id == "flork-mono" {
        Color32::WHITE
    } else {
        hex_to_color32(t.text_hex, Color32::WHITE)
    };

    let bg = apply_opacity(hex_to_color32(&app.config.mlbb.bg_color, bg_default), app.config.mlbb.bg_opacity);
    let ac = hex_to_color32(&app.config.mlbb.accent_color, ac_default);
    let tx = hex_to_color32(&app.config.mlbb.text_color, tx_default);
    let rad = app.config.mlbb.border_radius.min(32) as f32;

    if !is_trans {
        painter.rect_filled(rect, rad, bg);
        painter.rect_stroke(rect, rad, Stroke::new(2.0, ac), egui::StrokeKind::Inside);
    }

    let mut content_left = rect.left() + 18.0;
    if app.config.mlbb.show_rank_icon {
        let icon_sz = (rect.height() - 34.0).clamp(48.0, 96.0);
        let icon_rect = Rect::from_min_size(
            egui::pos2(rect.left() + 16.0, rect.center().y - icon_sz * 0.5),
            Vec2::splat(icon_sz),
        );
        if let Some(tex) = app.assets.mlbb_badge(app.state.mlbb.tier_id) {
            painter.image(
                tex.id(),
                icon_rect,
                Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        }
        content_left = icon_rect.right() + 18.0;
    }

    let right_w = (rect.right() - content_left - 18.0).max(80.0);
    let top_y = rect.top() + 26.0;

    // Tier title in bold gold/accent
    painter.text(
        egui::pos2(content_left, top_y),
        egui::Align2::LEFT_CENTER,
        display_rank_label(&app.state.mlbb),
        FontId::proportional((rect.height() * 0.16).clamp(13.0, 24.0)),
        ac,
    );

    // Big star counter: ★ 500 / 1000
    if app.config.mlbb.show_stars {
        let stars_y = top_y + (rect.height() * 0.24).clamp(20.0, 38.0);
        painter.text(
            egui::pos2(content_left, stars_y),
            egui::Align2::LEFT_CENTER,
            "★",
            FontId::proportional((rect.height() * 0.22).clamp(16.0, 34.0)),
            ac,
        );
        let main_txt = format!("{}", app.state.mlbb.stars);
        let main_sz = (rect.height() * 0.27).clamp(18.0, 42.0);
        let star_galley = painter.layout_no_wrap(main_txt.clone(), FontId::proportional(main_sz), if is_trans { Color32::WHITE } else { tx });
        let main_x = content_left + (rect.height() * 0.22).clamp(18.0, 32.0);
        painter.galley(
            egui::pos2(main_x, stars_y - star_galley.size().y * 0.5),
            star_galley.clone(),
            if is_trans { Color32::WHITE } else { tx },
        );
        if app.config.mlbb.show_star_target {
            painter.text(
                egui::pos2(main_x + star_galley.size().x + 8.0, stars_y + 4.0),
                egui::Align2::LEFT_CENTER,
                format!("/ {}", app.config.mlbb.target_stars.max(1)),
                FontId::proportional((rect.height() * 0.14).clamp(11.0, 22.0)),
                if is_trans { Color32::from_gray(230) } else { apply_opacity(tx, 0.85) },
            );
        }
    }

    // Gold Star Progress Bar
    if app.config.mlbb.show_star_bar {
        let bar_y = rect.bottom() - 52.0;
        let bar_rect = Rect::from_min_size(egui::pos2(content_left, bar_y), Vec2::new(right_w, 10.0));
        painter.rect_filled(bar_rect, 5.0, Color32::from_rgba_unmultiplied(0, 0, 0, 145));
        painter.rect_stroke(bar_rect, 5.0, Stroke::new(1.0, apply_opacity(ac, 0.35)), egui::StrokeKind::Inside);
        let pct = (app.state.mlbb.stars.max(0) as f32 / app.config.mlbb.target_stars.max(1) as f32).clamp(0.0, 1.0);
        if pct > 0.0 {
            painter.rect_filled(
                Rect::from_min_size(bar_rect.min, Vec2::new((bar_rect.width() * pct).max(6.0), bar_rect.height())),
                5.0,
                ac,
            );
        }
    }

    // Bottom row: WIN 128 | LOSE 72
    if app.config.mlbb.show_wl {
        let wl_y = rect.bottom() - 24.0;
        let sz = (rect.height() * 0.125).clamp(11.0, 19.0);
        let g_win_lbl = painter.layout_no_wrap("WIN ".to_string(), FontId::proportional(sz), ac);
        let g_win_val = painter.layout_no_wrap(format!("{}", app.state.mlbb.session_wins), FontId::proportional(sz + 2.0), if is_trans { Color32::WHITE } else { tx });
        let g_sep = painter.layout_no_wrap("  |  ".to_string(), FontId::proportional(sz), apply_opacity(tx, 0.45));
        let g_lose_lbl = painter.layout_no_wrap("LOSE ".to_string(), FontId::proportional(sz), ac);
        let g_lose_val = painter.layout_no_wrap(format!("{}", app.state.mlbb.session_losses), FontId::proportional(sz + 2.0), if is_trans { Color32::WHITE } else { tx });

        let mut x = content_left;
        for g in [g_win_lbl, g_win_val, g_sep, g_lose_lbl, g_lose_val] {
            let w = g.size().x;
            painter.galley(egui::pos2(x, wl_y - g.size().y * 0.5), g, tx);
            x += w;
        }
    }
}
