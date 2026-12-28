use super::{card_title, danger_btn, draw_checkerboard, flork_card, page_header, primary_btn, secondary_btn};
use crate::app::FormingeApp;
use crate::theme_defs::{apply_opacity, hex_to_color32, resolve_widget_theme, theme_color_edit_hex};
use egui::{Color32, FontId, Rect, RichText, Stroke, Vec2};
use forminge_core::state::WsMessage;

pub fn render(app: &mut FormingeApp, ui: &mut egui::Ui) {
    let en = app.is_en();
    page_header(
        ui,
        "Like Counter",
        if en {
            "Real-time TikTok tap/like counter with top-anchored leaderboard that grows downward."
        } else {
            "Counter tap/like real-time dengan leaderboard Top N yang terkunci di atas dan memanjang ke bawah."
        },
    );

    // Live native preview card
    flork_card(ui, |ui| {
        card_title(ui, if en { "Live Preview (Native Rust)" } else { "Preview Langsung (Native Rust)" });
        let preview_h = 128.0
            + if app.config.likes.show_top_likers && !app.state.top_likers.is_empty() {
                (app.state.top_likers.len().min(app.config.likes.top_likers_count as usize) as f32) * 22.0 + 26.0
            } else {
                0.0
            };
        let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width().min(480.0), preview_h), egui::Sense::hover());
        paint_likes_preview(ui.painter(), rect, app);
    });

    // Quick controls + multi-user simulator
    flork_card(ui, |ui| {
        card_title(ui, if en { "Manual Controls & Multi-Liker Simulator" } else { "Kontrol Manual & Simulasi Banyak Penonton" });
        ui.horizontal_wrapped(|ui| {
            for d in [10i64, 100, 1000] {
                if secondary_btn(ui, &format!("+{d}")).clicked() {
                    let c = app.ctx_core.clone();
                    app.rt.spawn(async move {
                        let (total, goal, recent_liker, viewers, top_likers) = {
                            let cfg = c.config.read().await;
                            let mut s = c.state.write().await;
                            s.like_count = s.like_count.saturating_add(d as u64);
                            (s.like_count, cfg.likes.goal, s.recent_liker.clone(), s.viewer_count, s.top_likers.clone())
                        };
                        c.broadcast(WsMessage::Likes { total, delta: d as u64, goal, recent_liker, top_likers, viewer_count: viewers });
                        c.persist_session().await;
                    });
                }
            }
            if danger_btn(ui, "Reset").clicked() {
                let c = app.ctx_core.clone();
                app.rt.spawn(async move {
                    let (goal, viewers) = {
                        let cfg = c.config.read().await;
                        let mut s = c.state.write().await;
                        s.like_count = 0;
                        s.last_tiktok_total_likes = 0;
                        s.clear_all_likers();
                        (cfg.likes.goal, s.viewer_count)
                    };
                    c.broadcast(WsMessage::Likes { total: 0, delta: 0, goal, recent_liker: None, top_likers: Vec::new(), viewer_count: viewers });
                    c.persist_session().await;
                });
            }
        });
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(if en { "Users:" } else { "Jumlah Orang:" });
            ui.add(egui::DragValue::new(&mut app.multi_like_users).range(1..=12));
            ui.label("Min:");
            ui.add(egui::DragValue::new(&mut app.multi_like_min).range(1..=5000));
            ui.label("Max:");
            ui.add(egui::DragValue::new(&mut app.multi_like_max).range(1..=50000));
            if primary_btn(ui, if en { "Simulate Multi-Likes" } else { "Simulasikan Multi-Like" }).clicked() {
                let c = app.ctx_core.clone();
                let n = app.multi_like_users;
                let lo = app.multi_like_min;
                let hi = app.multi_like_max.max(lo);
                app.rt.spawn(async move {
                    let _ = forminge_core::simulator::simulate_multi_likes(&c, n, lo, hi).await;
                });
            }
        });
    });

    // Style & Config
    flork_card(ui, |ui| {
        card_title(ui, if en { "Appearance & Goal Settings" } else { "Tampilan & Target Like" });
        let mut dirty = false;
        ui.horizontal_wrapped(|ui| {
            ui.label(if en { "Title:" } else { "Judul:" });
            dirty |= ui.add(egui::TextEdit::singleline(&mut app.config.likes.title).desired_width(180.0)).changed();
            ui.label(if en { "Goal:" } else { "Target:" });
            dirty |= ui.add(egui::DragValue::new(&mut app.config.likes.goal).range(100..=10_000_000).speed(100)).changed();
            ui.label("Top N:");
            dirty |= ui.add(egui::Slider::new(&mut app.config.likes.top_likers_count, 1..=10)).changed();
        });
        ui.horizontal_wrapped(|ui| {
            dirty |= ui.checkbox(&mut app.config.likes.show_goal_bar, if en { "Progress Bar" } else { "Bar Target" }).changed();
            dirty |= ui.checkbox(&mut app.config.likes.show_viewer_count, if en { "Viewer Count" } else { "Jumlah Penonton" }).changed();
            dirty |= ui.checkbox(&mut app.config.likes.show_recent_liker, if en { "Recent Liker" } else { "Pengelike Terakhir" }).changed();
            dirty |= ui.checkbox(&mut app.config.likes.show_top_likers, "Top Likers").changed();
            dirty |= ui.checkbox(&mut app.config.likes.heart_particles, if en { "Heart Particles" } else { "Partikel Hati" }).changed();
        });
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            dirty |= theme_color_edit_hex(ui, if en { "Accent:" } else { "Aksen:" }, &mut app.config.likes.accent_color);
            dirty |= theme_color_edit_hex(ui, "BG:", &mut app.config.likes.bg_color);
            dirty |= theme_color_edit_hex(ui, if en { "Text:" } else { "Teks:" }, &mut app.config.likes.text_color);
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(if en { "Opacity:" } else { "Transparansi:" });
            dirty |= ui.add(egui::Slider::new(&mut app.config.likes.bg_opacity, 0.0..=1.0)).changed();
            ui.label(if en { "Font:" } else { "Ukuran Font:" });
            dirty |= ui.add(egui::Slider::new(&mut app.config.likes.font_size, 12..=48)).changed();
            ui.label(if en { "Radius:" } else { "Sudut:" });
            dirty |= ui.add(egui::Slider::new(&mut app.config.likes.border_radius, 0..=48)).changed();
        });
        if dirty {
            // Save on button or explicit click to avoid spamming disk during slider drags
        }
        if primary_btn(ui, if en { "Save Like Overlay" } else { "Simpan Overlay Like" }).clicked() {
            app.save_config();
        }
    });
}

pub fn paint_likes_preview(painter: &egui::Painter, rect: Rect, app: &FormingeApp) {
    let t = resolve_widget_theme(&app.config, "likes");
    draw_checkerboard(painter, rect, 12.0);
    let bg_c = if t.transparent {
        Color32::TRANSPARENT
    } else {
        apply_opacity(hex_to_color32(&app.config.likes.bg_color, hex_to_color32(t.bg_hex, Color32::WHITE)), app.config.likes.bg_opacity)
    };
    let tx_c = hex_to_color32(&app.config.likes.text_color, hex_to_color32(t.text_hex, Color32::BLACK));
    let ac_c = hex_to_color32(&app.config.likes.accent_color, hex_to_color32(t.accent_hex, Color32::BLACK));
    let rad = app.config.likes.border_radius.min(32) as f32;

    if !t.transparent {
        painter.rect_filled(rect, rad, bg_c);
        painter.rect_stroke(rect, rad, Stroke::new(2.0, hex_to_color32(t.border_hex, ac_c)), egui::StrokeKind::Inside);
    } else {
        painter.rect_filled(rect, 6.0, Color32::from_rgba_unmultiplied(15, 23, 42, 150));
    }

    let pad = 14.0;
    painter.text(
        egui::pos2(rect.left() + pad, rect.top() + 18.0),
        egui::Align2::LEFT_CENTER,
        &app.config.likes.title,
        FontId::proportional(13.0),
        ac_c,
    );
    let goal = app.config.likes.goal.max(1);
    painter.text(
        egui::pos2(rect.left() + pad, rect.top() + 44.0),
        egui::Align2::LEFT_CENTER,
        format!("{} / {} {}", app.state.like_count, goal, if app.is_en() { "likes" } else { "tap" }),
        FontId::proportional(20.0),
        if t.transparent { Color32::WHITE } else { tx_c },
    );

    if app.config.likes.show_goal_bar {
        let bar = Rect::from_min_size(egui::pos2(rect.left() + pad, rect.top() + 66.0), Vec2::new(rect.width() - pad * 2.0, app.config.likes.bar_height.clamp(6, 22) as f32));
        painter.rect_filled(bar, 6.0, Color32::from_rgba_unmultiplied(120, 120, 120, 70));
        let pct = (app.state.like_count as f32 / goal as f32).clamp(0.0, 1.0);
        if pct > 0.0 {
            painter.rect_filled(Rect::from_min_size(bar.min, Vec2::new(bar.width() * pct, bar.height())), 6.0, ac_c);
        }
    }

    if app.config.likes.show_top_likers && !app.state.top_likers.is_empty() {
        let mut y = rect.top() + 96.0;
        let max_n = app.config.likes.top_likers_count as usize;
        let max_v = app.state.top_likers.first().map(|x| x.likes.max(1)).unwrap_or(1);
        for (i, liker) in app.state.top_likers.iter().take(max_n).enumerate() {
            if y + 18.0 > rect.bottom() - 4.0 {
                break;
            }
            let row = Rect::from_min_size(egui::pos2(rect.left() + pad, y), Vec2::new(rect.width() - pad * 2.0, 19.0));
            painter.rect_filled(row, 4.0, Color32::from_rgba_unmultiplied(ac_c.r(), ac_c.g(), ac_c.b(), 30));
            let frac = (liker.likes as f32 / max_v as f32).clamp(0.04, 1.0);
            painter.rect_filled(Rect::from_min_size(row.min, Vec2::new(row.width() * frac, row.height())), 4.0, Color32::from_rgba_unmultiplied(ac_c.r(), ac_c.g(), ac_c.b(), 55));
            painter.text(egui::pos2(row.left() + 6.0, row.center().y), egui::Align2::LEFT_CENTER, format!("#{} {}", i + 1, liker.user), FontId::proportional(11.5), if t.transparent { Color32::WHITE } else { tx_c });
            painter.text(egui::pos2(row.right() - 6.0, row.center().y), egui::Align2::RIGHT_CENTER, format!("{}", liker.likes), FontId::proportional(11.5), ac_c);
            y += 22.0;
        }
    }
}
