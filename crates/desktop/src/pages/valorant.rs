use super::{card_title, danger_btn, draw_checkerboard, flork_card, page_header, primary_btn, secondary_btn};
use crate::app::{FormingeApp, UiEvent};
use crate::theme_defs::{apply_opacity, hex_to_color32, resolve_widget_theme, theme_color_edit_hex};
use egui::{Color32, FontId, Rect, RichText, Stroke, Vec2};
use forminge_core::state::WsMessage;

const VAL_TIERS: &[(u32, &str)] = &[
    (0, "Unranked"),
    (3, "Iron 1"), (6, "Bronze 1"), (9, "Silver 1"),
    (12, "Gold 1"), (15, "Platinum 1"), (18, "Diamond 1"),
    (21, "Ascendant 1"), (24, "Immortal 1"), (27, "Radiant"),
];

pub fn render(app: &mut FormingeApp, ui: &mut egui::Ui) {
    let en = app.is_en();
    page_header(
        ui,
        "Valorant Rank Tracker",
        if en {
            "Riot ID MMR sync (HenrikDev API), win/loss session counter, and RR overlay."
        } else {
            "Tracking rank Valorant otomatis (API HenrikDev) atau manual dengan counter Win/Lose & poin RR."
        },
    );

    // Live Preview
    flork_card(ui, |ui| {
        card_title(ui, if en { "Live Valorant Card Preview" } else { "Preview Rank Valorant" });
        let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width().min(460.0), 124.0), egui::Sense::hover());
        paint_valorant_card(ui.painter(), rect, app);
    });

    // Account Sync
    flork_card(ui, |ui| {
        card_title(ui, if en { "Riot Account & HenrikDev API" } else { "Akun Riot & API HenrikDev" });
        ui.horizontal_wrapped(|ui| {
            ui.label("Name:");
            ui.add(egui::TextEdit::singleline(&mut app.config.valorant.riot_name).desired_width(140.0));
            ui.label("#");
            ui.add(egui::TextEdit::singleline(&mut app.config.valorant.riot_tag).desired_width(80.0));
            ui.label("Region:");
            egui::ComboBox::from_id_salt("val_region_cb")
                .selected_text(&app.config.valorant.region)
                .width(70.0)
                .show_ui(ui, |ui| {
                    for r in ["ap", "na", "eu", "kr", "latam", "br"] {
                        ui.selectable_value(&mut app.config.valorant.region, r.to_string(), r);
                    }
                });
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("API Key:");
            ui.add(egui::TextEdit::singleline(&mut app.config.valorant.api_key).password(true).desired_width(240.0));
            ui.checkbox(&mut app.config.valorant.auto_poll, "Auto Poll");
            if primary_btn(ui, if en { "Refresh Rank" } else { "Sinkron Rank" }).clicked() {
                app.save_config();
                let c = app.ctx_core.clone();
                let tx = app.ui_tx.clone();
                app.rt.spawn(async move {
                    let v = forminge_core::valorant::fetch_and_update_valorant(&c).await;
                    let _ = tx.send(UiEvent::ValorantUpdated(v));
                });
            }
        });
        if let Some(ref err) = app.state.valorant.last_error {
            ui.label(RichText::new(err).color(Color32::from_rgb(200, 30, 30)).size(11.5));
        }
    });

    // Session Win/Loss & Manual Override
    flork_card(ui, |ui| {
        card_title(ui, if en { "Session Win / Lose & Manual RR" } else { "Win / Lose Sesi & Edit Manual" });
        ui.horizontal_wrapped(|ui| {
            if primary_btn(ui, "+1 WIN (+18 RR)").clicked() {
                mutate_val(app, |v| {
                    v.session_wins = v.session_wins.saturating_add(1);
                    v.session_rr_delta = v.session_rr_delta.saturating_add(18);
                    v.rr = (v.rr + 18).clamp(0, 999);
                    v.status = "ok".to_string();
                });
            }
            if danger_btn(ui, "+1 LOSE (-16 RR)").clicked() {
                mutate_val(app, |v| {
                    v.session_losses = v.session_losses.saturating_add(1);
                    v.session_rr_delta = v.session_rr_delta.saturating_sub(16);
                    v.rr = (v.rr - 16).max(0);
                    v.status = "ok".to_string();
                });
            }
            if secondary_btn(ui, "Reset Sesi").clicked() {
                mutate_val(app, |v| {
                    v.session_wins = 0;
                    v.session_losses = 0;
                    v.session_rr_delta = 0;
                });
            }
        });
        ui.horizontal_wrapped(|ui| {
            let cur_tier = VAL_TIERS.iter().find(|(id, _)| *id == app.val_edit_tier_id).map(|(_, n)| *n).unwrap_or("Rank");
            egui::ComboBox::from_id_salt("val_tier_cb")
                .selected_text(cur_tier)
                .show_ui(ui, |ui| {
                    for (id, name) in VAL_TIERS {
                        ui.selectable_value(&mut app.val_edit_tier_id, *id, *name);
                    }
                });
            ui.label("RR:");
            ui.add(egui::DragValue::new(&mut app.val_edit_rr).range(0..=1500));
            if secondary_btn(ui, if en { "Apply Manual" } else { "Terapkan" }).clicked() {
                let tid = app.val_edit_tier_id;
                let rr = app.val_edit_rr;
                let tname = VAL_TIERS.iter().find(|(id, _)| *id == tid).map(|(_, n)| *n).unwrap_or("Unranked").to_string();
                mutate_val(app, move |v| {
                    v.tier_id = tid;
                    v.tier_name = tname;
                    v.rr = rr;
                    v.icon_url = format!("/api/valorant/badge/{tid}");
                    v.status = "ok".to_string();
                });
            }
        });
        ui.horizontal_wrapped(|ui| {
            theme_color_edit_hex(ui, if en { "Accent:" } else { "Aksen:" }, &mut app.config.valorant.accent_color);
            theme_color_edit_hex(ui, "BG:", &mut app.config.valorant.bg_color);
            theme_color_edit_hex(ui, if en { "Text:" } else { "Teks:" }, &mut app.config.valorant.text_color);
            ui.add(egui::Slider::new(&mut app.config.valorant.bg_opacity, 0.0..=1.0).text("Opacity"));
        });
        if primary_btn(ui, if en { "Save Valorant Settings" } else { "Simpan Pengaturan Valorant" }).clicked() {
            app.save_config();
        }
    });
}

fn mutate_val(app: &mut FormingeApp, f: impl FnOnce(&mut forminge_core::state::ValorantState) + Send + 'static) {
    let c = app.ctx_core.clone();
    let tx = app.ui_tx.clone();
    app.rt.spawn(async move {
        let out = {
            let mut s = c.state.write().await;
            f(&mut s.valorant);
            s.valorant.clone()
        };
        c.broadcast(WsMessage::Valorant(out.clone()));
        c.persist_session().await;
        let _ = tx.send(UiEvent::ValorantUpdated(out));
    });
}

pub fn paint_valorant_card(painter: &egui::Painter, rect: Rect, app: &FormingeApp) {
    let t = resolve_widget_theme(&app.config, "valorant");
    draw_checkerboard(painter, rect, 12.0);
    let bg = apply_opacity(hex_to_color32(&app.config.valorant.bg_color, hex_to_color32(t.bg_hex, Color32::WHITE)), app.config.valorant.bg_opacity);
    let ac = hex_to_color32(&app.config.valorant.accent_color, hex_to_color32(t.accent_hex, Color32::BLACK));
    let tx = hex_to_color32(&app.config.valorant.text_color, hex_to_color32(t.text_hex, Color32::BLACK));
    let rad = app.config.valorant.border_radius.min(28) as f32;
    if !t.transparent {
        painter.rect_filled(rect, rad, bg);
        painter.rect_stroke(rect, rad, Stroke::new(2.0, ac), egui::StrokeKind::Inside);
    } else {
        painter.rect_filled(rect, 6.0, Color32::from_rgba_unmultiplied(15, 23, 42, 150));
    }
    painter.text(egui::pos2(rect.left() + 16.0, rect.top() + 26.0), egui::Align2::LEFT_CENTER, &app.state.valorant.tier_name, FontId::proportional(19.0), if t.transparent { Color32::WHITE } else { tx });
    painter.text(egui::pos2(rect.right() - 16.0, rect.top() + 26.0), egui::Align2::RIGHT_CENTER, format!("{} RR", app.state.valorant.rr), FontId::proportional(16.0), ac);
    let bar = Rect::from_min_size(egui::pos2(rect.left() + 16.0, rect.top() + 52.0), Vec2::new(rect.width() - 32.0, 10.0));
    painter.rect_filled(bar, 5.0, Color32::from_rgba_unmultiplied(120, 120, 120, 70));
    let pct = (app.state.valorant.rr as f32 / 100.0).clamp(0.0, 1.0);
    if pct > 0.0 {
        painter.rect_filled(Rect::from_min_size(bar.min, Vec2::new(bar.width() * pct, bar.height())), 5.0, ac);
    }
    painter.text(
        egui::pos2(rect.left() + 16.0, rect.bottom() - 24.0),
        egui::Align2::LEFT_CENTER,
        format!("{}W · {}L   ({:+} RR)", app.state.valorant.session_wins, app.state.valorant.session_losses, app.state.valorant.session_rr_delta),
        FontId::proportional(13.0),
        if t.transparent { Color32::WHITE } else { tx },
    );
}
