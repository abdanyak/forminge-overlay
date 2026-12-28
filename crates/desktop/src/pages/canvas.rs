use super::{card_title, draw_checkerboard, flork_card, page_header, primary_btn, secondary_btn};
use crate::app::FormingeApp;
use egui::{Color32, FontId, Pos2, Rect, RichText, Rounding, Sense, Stroke, Vec2};
use forminge_core::config::CanvasItem;

const PRESETS: &[(&str, u32, u32, &str)] = &[
    ("1920×1080 (16:9 FHD)", 1920, 1080, "landscape"),
    ("1280×720 (16:9 HD)", 1280, 720, "landscape"),
    ("1080×1920 (9:16 TikTok)", 1080, 1920, "portrait"),
    ("720×1280 (9:16 HD)", 720, 1280, "portrait"),
];

pub fn render(app: &mut FormingeApp, ui: &mut egui::Ui) {
    let en = app.is_en();
    page_header(
        ui,
        "Canvas Overlay Studio",
        if en {
            "Drag widgets anywhere freely with Smart Magnetic Snap Guides. Paste /overlay/all once into OBS or TikTok Live Studio."
        } else {
            "Tarik seluruh kartu overlay bebas ke mana saja dengan Garis Bantu Magnet. Tempel cukup 1 URL (/overlay/all) di OBS / TikTok Live Studio."
        },
    );

    // Top Toolbar: Resolution, Zoom, Copy URL, Save
    flork_card(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            let cur_res = format!("{}×{}", app.config.canvas.width, app.config.canvas.height);
            egui::ComboBox::from_id_salt("canvas_res_cb")
                .selected_text(cur_res)
                .width(190.0)
                .show_ui(ui, |ui| {
                    for (lbl, w, h, ori) in PRESETS {
                        if ui
                            .selectable_label(app.config.canvas.width == *w && app.config.canvas.height == *h, *lbl)
                            .clicked()
                        {
                            app.config.canvas.width = *w;
                            app.config.canvas.height = *h;
                            app.config.canvas.orientation = (*ori).to_string();
                            app.canvas_dirty = true;
                        }
                    }
                });
            ui.label(if en { "Zoom:" } else { "Zoom:" });
            ui.add(egui::Slider::new(&mut app.canvas_zoom, 0.2..=0.85).suffix("×"));
            if secondary_btn(ui, "Fit").clicked() {
                let cw = app.config.canvas.width as f32;
                let ch = app.config.canvas.height as f32;
                let avail_w = (ui.available_width() - 28.0).max(320.0);
                let avail_h = 500.0;
                app.canvas_zoom = (avail_w / cw).min(avail_h / ch).clamp(0.18, 0.85);
            }
            if secondary_btn(ui, if en { "Copy /overlay/all" } else { "Salin /overlay/all" }).clicked() {
                let u = app.overlay_url("/overlay/all");
                app.copy_text(&u, "All Overlays Canvas");
            }
            if primary_btn(ui, if app.canvas_dirty { if en { "Save Layout *" } else { "Simpan Layout *" } } else if en { "Save Layout" } else { "Simpan Layout" }).clicked() {
                app.save_config();
                app.canvas_dirty = false;
            }
        });

        ui.add_space(4.0);
        // Visibility quick toggles
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut app.config.canvas.likes.visible, "Likes");
            ui.checkbox(&mut app.config.canvas.alerts.visible, "Alerts");
            ui.checkbox(&mut app.config.canvas.valorant.visible, "Valorant");
            ui.checkbox(&mut app.config.canvas.mlbb.visible, "MLBB");
            ui.checkbox(&mut app.config.canvas.avatar.visible, "Avatar");
            ui.label(
                RichText::new(if en {
                    "Tip: Use Arrow keys to nudge selected widget (Shift = 10px)."
                } else {
                    "Tip: Gunakan tombol Panah untuk geser presisi (Shift = 10px)."
                })
                .size(11.0)
                .color(Color32::from_gray(95)),
            );
        });
    });

    // Keyboard nudge for selected widget
    if let Some(sel) = app.canvas_selected.clone() {
        let step = if ui.input(|i| i.modifiers.shift) { 10.0 } else { 1.0 };
        let (dx, dy) = ui.input(|i| {
            let mut x = 0.0;
            let mut y = 0.0;
            if i.key_pressed(egui::Key::ArrowLeft) { x -= step; }
            if i.key_pressed(egui::Key::ArrowRight) { x += step; }
            if i.key_pressed(egui::Key::ArrowUp) { y -= step; }
            if i.key_pressed(egui::Key::ArrowDown) { y += step; }
            (x, y)
        });
        if dx != 0.0 || dy != 0.0 {
            let item = item_mut(&mut app.config.canvas, &sel);
            item.x += dx;
            item.y += dy;
            app.canvas_dirty = true;
        }
    }

    // Interactive Stage
    flork_card(ui, |ui| {
        let cw = app.config.canvas.width.max(320) as f32;
        let ch = app.config.canvas.height.max(320) as f32;
        let scale = app.canvas_zoom;
        let stage_size = Vec2::new(cw * scale, ch * scale);

        egui::ScrollArea::both().max_height(540.0).show(ui, |ui| {
            let (stage_rect, stage_resp) = ui.allocate_exact_size(stage_size, Sense::click_and_drag());
            let painter = ui.painter_at(stage_rect);
            draw_checkerboard(&painter, stage_rect, 16.0);
            painter.rect_stroke(stage_rect, 0.0, Stroke::new(2.0, Color32::BLACK), egui::StrokeKind::Inside);

            // Subtle rule-of-thirds & center crosshair
            let cx = stage_rect.center().x;
            let cy = stage_rect.center().y;
            painter.line_segment([egui::pos2(cx, stage_rect.top()), egui::pos2(cx, stage_rect.bottom())], Stroke::new(1.0, Color32::from_rgba_unmultiplied(0, 0, 0, 35)));
            painter.line_segment([egui::pos2(stage_rect.left(), cy), egui::pos2(stage_rect.right(), cy)], Stroke::new(1.0, Color32::from_rgba_unmultiplied(0, 0, 0, 35)));

            // Collect visible widgets sorted by z-order
            let keys = ["likes", "alerts", "valorant", "mlbb", "avatar"];
            let mut order: Vec<(&str, i32)> = keys
                .iter()
                .map(|k| (*k, item_ref(&app.config.canvas, k).z))
                .collect();
            order.sort_by_key(|(_, z)| *z);

            let pointer_pos = ui.input(|i| i.pointer.interact_pos());
            let primary_pressed = ui.input(|i| i.pointer.primary_pressed());
            let primary_down = ui.input(|i| i.pointer.primary_down());
            let drag_delta = ui.input(|i| i.pointer.delta());

            if primary_pressed {
                app.canvas_drag_widget = None;
                app.canvas_resize_widget = None;
                if let Some(pp) = pointer_pos {
                    if stage_rect.contains(pp) {
                        for (k, _) in order.iter().rev() {
                            let it = item_ref(&app.config.canvas, k);
                            if !it.visible {
                                continue;
                            }
                            let wr = widget_screen_rect(stage_rect.min, scale, it);
                            let handle = Rect::from_min_max(egui::pos2(wr.right() - 14.0, wr.bottom() - 14.0), wr.max);
                            if handle.contains(pp) {
                                app.canvas_selected = Some((*k).to_string());
                                app.canvas_resize_widget = Some((*k).to_string());
                                break;
                            }
                            if wr.contains(pp) {
                                app.canvas_selected = Some((*k).to_string());
                                app.canvas_drag_widget = Some((*k).to_string());
                                break;
                            }
                        }
                    }
                }
            }

            if !primary_down {
                app.canvas_drag_widget = None;
                app.canvas_resize_widget = None;
                app.canvas_snap_x = None;
                app.canvas_snap_y = None;
            } else if let Some(key) = app.canvas_drag_widget.clone() {
                let d_canvas = drag_delta / scale;
                if d_canvas != Vec2::ZERO {
                    let it_copy = item_ref(&app.config.canvas, &key).clone();
                    let mut nx = (it_copy.x + d_canvas.x).clamp(-cw * 0.25, cw);
                    let mut ny = (it_copy.y + d_canvas.y).clamp(-ch * 0.25, ch);
                    let ww = it_copy.w * it_copy.scale;
                    let wh = it_copy.h * it_copy.scale;

                    // Smart Magnetic Snap Guides (edges + canvas center)
                    let snap_thr = 12.0;
                    let mut snap_x_line: Option<f32> = None;
                    let mut snap_y_line: Option<f32> = None;
                    for (cand, offset) in [(cw * 0.5, ww * 0.5), (0.0, 0.0), (cw, ww), (32.0, 0.0), (cw - 32.0, ww)] {
                        if ((nx + offset) - cand).abs() <= snap_thr {
                            nx = cand - offset;
                            snap_x_line = Some(cand);
                            break;
                        }
                    }
                    for (cand, offset) in [(ch * 0.5, wh * 0.5), (0.0, 0.0), (ch, wh), (32.0, 0.0), (ch - 32.0, wh)] {
                        if ((ny + offset) - cand).abs() <= snap_thr {
                            ny = cand - offset;
                            snap_y_line = Some(cand);
                            break;
                        }
                    }
                    let it = item_mut(&mut app.config.canvas, &key);
                    it.x = nx.round();
                    it.y = ny.round();
                    app.canvas_snap_x = snap_x_line;
                    app.canvas_snap_y = snap_y_line;
                    app.canvas_dirty = true;
                }
            } else if let Some(key) = app.canvas_resize_widget.clone() {
                let d_canvas = drag_delta / scale;
                let it = item_mut(&mut app.config.canvas, &key);
                it.w = (it.w + d_canvas.x / it.scale.max(0.2)).clamp(140.0, cw);
                it.h = (it.h + d_canvas.y / it.scale.max(0.2)).clamp(70.0, ch);
                app.canvas_dirty = true;
            }

            // Draw widgets
            for (k, _) in &order {
                let it = item_ref(&app.config.canvas, k);
                if !it.visible {
                    continue;
                }
                let wr = widget_screen_rect(stage_rect.min, scale, it);
                let is_sel = app.canvas_selected.as_deref() == Some(*k);
                let fill = match *k {
                    "mlbb" => Color32::from_rgba_unmultiplied(14, 21, 38, 225),
                    "valorant" => Color32::from_rgba_unmultiplied(24, 24, 27, 215),
                    "likes" => Color32::from_rgba_unmultiplied(255, 255, 255, 225),
                    "alerts" => Color32::from_rgba_unmultiplied(250, 250, 250, 215),
                    _ => Color32::from_rgba_unmultiplied(228, 228, 231, 200),
                };
                painter.rect_filled(wr, Rounding::same(6), fill);
                let text_col = if *k == "mlbb" || *k == "valorant" { Color32::WHITE } else { Color32::BLACK };
                let label = match *k {
                    "mlbb" => format!("MLBB • {} ★{}/{}", app.state.mlbb.tier_name, app.state.mlbb.stars, app.config.mlbb.target_stars),
                    "valorant" => format!("VALORANT • {} ({} RR)", app.state.valorant.tier_name, app.state.valorant.rr),
                    "likes" => format!("LIKES • {} / {}", app.state.like_count, app.config.likes.goal),
                    "alerts" => "LIVE ALERTS".to_string(),
                    _ => "REACTIVE AVATAR".to_string(),
                };
                painter.text(wr.center(), egui::Align2::CENTER_CENTER, label, FontId::proportional((13.0 * scale * 1.8).clamp(10.0, 16.0)), text_col);

                // If MLBB badge is available, draw crest miniature inside canvas box!
                if *k == "mlbb" {
                    if let Some(tex) = app.assets.mlbb_badge(app.state.mlbb.tier_id) {
                        let sz = (wr.height() - 10.0).clamp(18.0, 48.0);
                        let ir = Rect::from_min_size(egui::pos2(wr.left() + 6.0, wr.center().y - sz * 0.5), Vec2::splat(sz));
                        painter.image(tex.id(), ir, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                    }
                }

                let border_col = if is_sel { Color32::from_rgb(245, 158, 11) } else { Color32::BLACK };
                painter.rect_stroke(wr, Rounding::same(6), Stroke::new(if is_sel { 2.5 } else { 1.2 }, border_col), egui::StrokeKind::Inside);

                if is_sel {
                    let h = Rect::from_min_max(egui::pos2(wr.right() - 11.0, wr.bottom() - 11.0), wr.max);
                    painter.rect_filled(h, 2.0, Color32::from_rgb(245, 158, 11));
                }
            }

            // Draw Smart Magnetic Snap Guides
            let snap_color = Color32::from_rgb(220, 38, 38);
            if let Some(sx) = app.canvas_snap_x {
                let x = stage_rect.left() + sx * scale;
                painter.line_segment([egui::pos2(x, stage_rect.top()), egui::pos2(x, stage_rect.bottom())], Stroke::new(1.5, snap_color));
            }
            if let Some(sy) = app.canvas_snap_y {
                let y = stage_rect.top() + sy * scale;
                painter.line_segment([egui::pos2(stage_rect.left(), y), egui::pos2(stage_rect.right(), y)], Stroke::new(1.5, snap_color));
            }
            let _ = stage_resp;
        });
    });

    // Selected Widget Inspector
    if let Some(sel) = app.canvas_selected.clone() {
        flork_card(ui, |ui| {
            card_title(ui, &format!("Selected Widget: {}", sel.to_uppercase()));
            let it = item_mut(&mut app.config.canvas, &sel);
            ui.horizontal_wrapped(|ui| {
                ui.label("X:");
                if ui.add(egui::DragValue::new(&mut it.x)).changed() { app.canvas_dirty = true; }
                ui.label("Y:");
                if ui.add(egui::DragValue::new(&mut it.y)).changed() { app.canvas_dirty = true; }
                ui.label("W:");
                if ui.add(egui::DragValue::new(&mut it.w).range(120.0..=3840.0)).changed() { app.canvas_dirty = true; }
                ui.label("H:");
                if ui.add(egui::DragValue::new(&mut it.h).range(60.0..=3840.0)).changed() { app.canvas_dirty = true; }
                ui.label("Scale:");
                if ui.add(egui::Slider::new(&mut it.scale, 0.3..=2.5)).changed() { app.canvas_dirty = true; }
                ui.label("Z:");
                if ui.add(egui::DragValue::new(&mut it.z).range(0..=50)).changed() { app.canvas_dirty = true; }
            });
        });
    }
}

fn widget_screen_rect(origin: Pos2, scale: f32, item: &CanvasItem) -> Rect {
    Rect::from_min_size(
        egui::pos2(origin.x + item.x * scale, origin.y + item.y * scale),
        Vec2::new(item.w * item.scale * scale, item.h * item.scale * scale),
    )
}

fn item_ref<'a>(c: &'a forminge_core::config::CanvasConfig, key: &str) -> &'a CanvasItem {
    match key {
        "likes" => &c.likes,
        "alerts" => &c.alerts,
        "valorant" => &c.valorant,
        "mlbb" => &c.mlbb,
        _ => &c.avatar,
    }
}

fn item_mut<'a>(c: &'a mut forminge_core::config::CanvasConfig, key: &str) -> &'a mut CanvasItem {
    match key {
        "likes" => &mut c.likes,
        "alerts" => &mut c.alerts,
        "valorant" => &mut c.valorant,
        "mlbb" => &mut c.mlbb,
        _ => &mut c.avatar,
    }
}
