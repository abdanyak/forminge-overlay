use super::{card_title, draw_checkerboard, flork_card, page_header, primary_btn, secondary_btn};
use crate::app::FormingeApp;
use egui::{Color32, Rect, RichText, Rounding, Vec2};
use forminge_core::assets::{validate_and_save_asset, AssetKind};

pub fn render(app: &mut FormingeApp, ui: &mut egui::Ui) {
    let en = app.is_en();
    page_header(
        ui,
        "Reactive Avatar",
        if en {
            "Discord Reactive-style avatar driven directly by your microphone — no Discord required."
        } else {
            "Avatar gerak seperti Discord Reactive Images langsung dari mikrofon — tidak perlu join Discord."
        },
    );

    // Live Avatar Preview
    flork_card(ui, |ui| {
        card_title(ui, if en { "Live Avatar Preview" } else { "Preview Avatar Langsung" });
        let (rect, _) = ui.allocate_exact_size(Vec2::new(220.0, 220.0), egui::Sense::hover());
        draw_checkerboard(ui.painter(), rect, 12.0);
        let speaking = app.state.audio.speaking;
        let bounce_y = if speaking && app.config.avatar.bounce_enabled {
            -(app.config.avatar.bounce_px as f32 * 0.45 * app.state.audio.level.clamp(0.3, 1.0))
        } else {
            0.0
        };

        let tex_id = if speaking {
            app.config
                .avatar
                .talking_image
                .clone()
                .and_then(|f| app.assets.custom_image(ui.ctx(), &app.data_dir, &f).map(|t| t.id()))
                .or_else(|| app.assets.default_avatar_talking.as_ref().map(|t| t.id()))
        } else {
            app.config
                .avatar
                .idle_image
                .clone()
                .and_then(|f| app.assets.custom_image(ui.ctx(), &app.data_dir, &f).map(|t| t.id()))
                .or_else(|| app.assets.default_avatar_idle.as_ref().map(|t| t.id()))
        };

        if let Some(tid) = tex_id {
            let tint = if !speaking && app.config.avatar.dim_when_idle {
                let a = (app.config.avatar.idle_opacity.clamp(0.15, 1.0) * 255.0) as u8;
                Color32::from_rgba_unmultiplied(255, 255, 255, a)
            } else {
                Color32::WHITE
            };
            let draw_r = rect.shrink(16.0).translate(Vec2::new(0.0, bounce_y));
            let uv = if app.config.avatar.flip_x {
                Rect::from_min_max(egui::pos2(1.0, 0.0), egui::pos2(0.0, 1.0))
            } else {
                Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0))
            };
            ui.painter().image(tid, draw_r, uv, tint);
        }

        ui.add_space(6.0);
        // VU meter bar
        let (vu_rect, _) = ui.allocate_exact_size(Vec2::new(280.0, 16.0), egui::Sense::hover());
        ui.painter().rect_filled(vu_rect, Rounding::same(6), Color32::from_gray(230));
        let level = app.state.audio.level.clamp(0.0, 1.0);
        if level > 0.0 {
            ui.painter().rect_filled(
                Rect::from_min_size(vu_rect.min, Vec2::new(vu_rect.width() * level, vu_rect.height())),
                Rounding::same(6),
                if speaking { Color32::from_rgb(22, 163, 74) } else { Color32::BLACK },
            );
        }
        let thr_x = vu_rect.left() + vu_rect.width() * app.config.avatar.threshold.clamp(0.0, 1.0);
        ui.painter().line_segment(
            [egui::pos2(thr_x, vu_rect.top()), egui::pos2(thr_x, vu_rect.bottom())],
            egui::Stroke::new(2.0, Color32::from_rgb(220, 38, 38)),
        );
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(if speaking { "SPEAKING ●" } else { "IDLE ○" })
                    .strong()
                    .color(if speaking { Color32::from_rgb(22, 163, 74) } else { Color32::from_gray(90) }),
            );
            if secondary_btn(ui, if en { "Test Bounce (2s)" } else { "Tes Bicara (2d)" }).clicked() {
                let c = app.ctx_core.clone();
                app.rt.spawn(async move {
                    forminge_core::audio::trigger_test_talk(c, 2000).await;
                });
            }
        });
    });

    // Mic & Motion Settings
    flork_card(ui, |ui| {
        card_title(ui, if en { "Microphone & Motion" } else { "Mikrofon & Animasi" });
        ui.horizontal_wrapped(|ui| {
            ui.label(if en { "Microphone:" } else { "Mikrofon:" });
            let cur_mic = app
                .config
                .avatar
                .mic_device
                .as_deref()
                .filter(|s| !s.is_empty())
                .unwrap_or("Default System");
            egui::ComboBox::from_id_salt("avatar_mic_cb")
                .selected_text(cur_mic)
                .width(260.0)
                .show_ui(ui, |ui| {
                    if ui
                        .selectable_label(app.config.avatar.mic_device.is_none(), "Default System")
                        .clicked()
                    {
                        app.config.avatar.mic_device = None;
                    }
                    for d in &app.audio_inputs {
                        if ui
                            .selectable_label(app.config.avatar.mic_device.as_deref() == Some(d.as_str()), d)
                            .clicked()
                        {
                            app.config.avatar.mic_device = Some(d.clone());
                        }
                    }
                });
            if secondary_btn(ui, if en { "Refresh Mics" } else { "Muat Ulang Mic" }).clicked() {
                app.refresh_audio_devices();
            }
        });
        ui.add_space(4.0);
        ui.add(egui::Slider::new(&mut app.config.avatar.threshold, 0.005..=0.5).text("Threshold"));
        ui.add(egui::Slider::new(&mut app.config.avatar.gain, 0.2..=6.0).text("Gain"));
        ui.add(egui::Slider::new(&mut app.config.avatar.smoothing, 0.0..=0.95).text("Smoothing"));
        ui.add(egui::Slider::new(&mut app.config.avatar.bounce_px, 0..=60).text("Bounce px"));
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut app.config.avatar.bounce_enabled, "Bounce");
            ui.checkbox(&mut app.config.avatar.glow_enabled, "Glow");
            ui.checkbox(&mut app.config.avatar.dim_when_idle, if en { "Dim when idle" } else { "Redup saat diam" });
            ui.checkbox(&mut app.config.avatar.flip_x, "Flip X");
            ui.checkbox(&mut app.config.avatar.show_name_tag, if en { "Name Tag" } else { "Label Nama" });
        });
        ui.horizontal(|ui| {
            ui.label(if en { "Name Tag:" } else { "Nama:" });
            ui.add(egui::TextEdit::singleline(&mut app.config.avatar.name_tag).desired_width(180.0));
        });
    });

    // Custom Images
    flork_card(ui, |ui| {
        card_title(ui, if en { "Custom Avatar Images" } else { "Upload Gambar Avatar Custom" });
        let data_dir = app.data_dir.clone();
        ui.horizontal_wrapped(|ui| {
            if secondary_btn(ui, if en { "Upload Idle Image..." } else { "Pilih Gambar Diam..." }).clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("Images", &["png", "jpg", "jpeg", "webp", "gif"])
                    .pick_file()
                {
                    if let Ok(bytes) = std::fs::read(&path) {
                        let fname = path.file_name().and_then(|s| s.to_str()).unwrap_or("idle.png");
                        match validate_and_save_asset(&data_dir, AssetKind::Image, fname, &bytes) {
                            Ok(saved) => {
                                app.assets.invalidate_custom(&saved);
                                app.config.avatar.idle_image = Some(saved);
                                app.save_config();
                            }
                            Err(e) => app.notify(e, true),
                        }
                    }
                }
            }
            if secondary_btn(ui, if en { "Upload Talking Image..." } else { "Pilih Gambar Bicara..." }).clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("Images", &["png", "jpg", "jpeg", "webp", "gif"])
                    .pick_file()
                {
                    if let Ok(bytes) = std::fs::read(&path) {
                        let fname = path.file_name().and_then(|s| s.to_str()).unwrap_or("talk.png");
                        match validate_and_save_asset(&data_dir, AssetKind::Image, fname, &bytes) {
                            Ok(saved) => {
                                app.assets.invalidate_custom(&saved);
                                app.config.avatar.talking_image = Some(saved);
                                app.save_config();
                            }
                            Err(e) => app.notify(e, true),
                        }
                    }
                }
            }
            if secondary_btn(ui, if en { "Reset Default Flork" } else { "Reset Avatar Flork" }).clicked() {
                app.config.avatar.idle_image = None;
                app.config.avatar.talking_image = None;
                app.save_config();
            }
        });
        if primary_btn(ui, if en { "Save Avatar Settings" } else { "Simpan Pengaturan Avatar" }).clicked() {
            app.save_config();
        }
    });
}
