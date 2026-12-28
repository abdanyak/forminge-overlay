pub mod alerts;
pub mod avatar;
pub mod canvas;
pub mod dashboard;
pub mod likes;
pub mod mlbb;
pub mod settings;
pub mod simulator;
pub mod themes;
pub mod valorant;
pub mod voice;

use egui::{Color32, RichText, Rounding, Stroke, Vec2};

pub fn page_header(ui: &mut egui::Ui, title: &str, subtitle: &str) {
    ui.label(RichText::new(title).size(24.0).strong().color(Color32::BLACK));
    ui.label(RichText::new(subtitle).size(12.5).color(Color32::from_gray(85)));
    ui.add_space(10.0);
}

pub fn flork_card(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::NONE
        .fill(Color32::WHITE)
        .stroke(Stroke::new(1.5, Color32::BLACK))
        .corner_radius(Rounding::same(10))
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            add_contents(ui);
        });
    ui.add_space(10.0);
}

pub fn card_title(ui: &mut egui::Ui, title: &str) {
    ui.label(RichText::new(title).size(14.5).strong().color(Color32::BLACK));
    ui.add_space(4.0);
}

pub fn primary_btn(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(text).color(Color32::WHITE).strong())
            .fill(Color32::BLACK)
            .stroke(Stroke::new(1.5, Color32::BLACK))
            .corner_radius(Rounding::same(6))
            .min_size(Vec2::new(0.0, 30.0)),
    )
}

pub fn secondary_btn(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(text).color(Color32::BLACK).strong())
            .fill(Color32::WHITE)
            .stroke(Stroke::new(1.2, Color32::BLACK))
            .corner_radius(Rounding::same(6))
            .min_size(Vec2::new(0.0, 30.0)),
    )
}

pub fn danger_btn(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(text).color(Color32::WHITE).strong())
            .fill(Color32::from_rgb(200, 30, 30))
            .stroke(Stroke::new(1.2, Color32::from_rgb(150, 20, 20)))
            .corner_radius(Rounding::same(6))
            .min_size(Vec2::new(0.0, 30.0)),
    )
}

pub fn draw_checkerboard(painter: &egui::Painter, rect: egui::Rect, cell: f32) {
    let light = Color32::from_gray(232);
    let dark = Color32::from_gray(208);
    let cols = (rect.width() / cell).ceil() as i32;
    let rows = (rect.height() / cell).ceil() as i32;
    for r in 0..rows {
        for c in 0..cols {
            let x0 = rect.left() + c as f32 * cell;
            let y0 = rect.top() + r as f32 * cell;
            let r_cell = egui::Rect::from_min_max(
                egui::pos2(x0, y0),
                egui::pos2((x0 + cell).min(rect.right()), (y0 + cell).min(rect.bottom())),
            );
            painter.rect_filled(r_cell, 0.0, if (r + c) % 2 == 0 { light } else { dark });
        }
    }
}
