use super::{card_title, danger_btn, flork_card, page_header, primary_btn, secondary_btn};
use crate::app::FormingeApp;
use crate::theme_defs::theme_color_edit_hex;
use egui::{Color32, RichText};
use forminge_core::assets::{validate_and_save_asset, AssetKind};
use forminge_core::config::{AlertEventRule, CustomGiftRule};
use forminge_core::state::AlertQueueCommand;

pub fn render(app: &mut FormingeApp, ui: &mut egui::Ui) {
    let en = app.is_en();
    page_header(
        ui,
        "Live Alerts",
        if en {
            "TikTok Join, Follow, Share, and Gift alerts with custom sounds, AI voice, and live TikTok gift catalog."
        } else {
            "Alert Join, Follow, Share, dan Gift TikTok dengan suara custom, pembacaan AI, dan dropdown daftar gift TikTok live."
        },
    );

    // General alert style card
    flork_card(ui, |ui| {
        card_title(ui, if en { "General Alert Settings" } else { "Pengaturan Umum Alert" });
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut app.config.alerts.enabled, if en { "Enable Alerts" } else { "Aktifkan Alert" });
            ui.checkbox(&mut app.config.alerts.show_avatar, if en { "Show Avatar" } else { "Tampilkan Avatar" });
            ui.label(if en { "Delay (ms):" } else { "Jeda (ms):" });
            ui.add(egui::DragValue::new(&mut app.config.alerts.delay_between_ms).range(0..=10000).speed(50));
            ui.label(if en { "Font:" } else { "Ukuran Font:" });
            ui.add(egui::Slider::new(&mut app.config.alerts.font_size, 12..=36));
            ui.label(if en { "Opacity:" } else { "Opasitas:" });
            ui.add(egui::Slider::new(&mut app.config.alerts.bg_opacity, 0.0..=1.0));
            ui.label(if en { "Radius:" } else { "Sudut:" });
            ui.add(egui::Slider::new(&mut app.config.alerts.border_radius, 0..=48));
        });
        ui.horizontal_wrapped(|ui| {
            theme_color_edit_hex(ui, "BG:", &mut app.config.alerts.bg_color);
            theme_color_edit_hex(ui, if en { "Text:" } else { "Teks:" }, &mut app.config.alerts.text_color);
            if secondary_btn(ui, if en { "Skip Current" } else { "Lewati Alert" }).clicked() {
                let tx = app.ctx_core.alert_tx.clone();
                app.rt.spawn(async move {
                    let _ = tx.send(AlertQueueCommand::SkipCurrent).await;
                });
            }
            if danger_btn(ui, if en { "Clear Queue" } else { "Kosongkan Antrean" }).clicked() {
                let tx = app.ctx_core.alert_tx.clone();
                app.rt.spawn(async move {
                    let _ = tx.send(AlertQueueCommand::ClearAll).await;
                });
            }
        });
    });

    // Core Event Rules (Subscribe intentionally omitted per user request)
    let data_dir = app.data_dir.clone();
    let mut toast_msg: Option<(String, bool)> = None;
    let mut save_now = false;

    for (id, title_id, title_en) in [
        ("join", "Bergabung (Join)", "Joined Live"),
        ("follow", "Follow Baru", "New Follow"),
        ("share", "Share Live", "Share Live"),
        ("gift", "Gift Umum", "General Gift"),
    ] {
        let rule: &mut AlertEventRule = match id {
            "join" => &mut app.config.alerts.join,
            "follow" => &mut app.config.alerts.follow,
            "share" => &mut app.config.alerts.share,
            _ => &mut app.config.alerts.gift,
        };
        flork_card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.checkbox(&mut rule.enabled, RichText::new(if en { title_en } else { title_id }).strong().size(14.0));
                if id == "gift" {
                    ui.label(if en { "Min Diamonds:" } else { "Min Diamond:" });
                    ui.add(egui::DragValue::new(&mut rule.min_diamonds).range(0..=50000));
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.label(if en { "Template:" } else { "Pesan:" });
                ui.add(egui::TextEdit::singleline(&mut rule.template).desired_width(280.0));
                ui.label(if en { "Duration (ms):" } else { "Durasi:" });
                ui.add(egui::DragValue::new(&mut rule.duration_ms).range(800..=30000).speed(100));
                theme_color_edit_hex(ui, if en { "Accent:" } else { "Aksen:" }, &mut rule.accent_color);
            });
            ui.horizontal_wrapped(|ui| {
                ui.checkbox(&mut rule.sound_enabled, if en { "Sound" } else { "Suara" });
                ui.add(egui::Slider::new(&mut rule.sound_volume, 0.0..=1.0).text("Vol"));
                if secondary_btn(ui, if en { "Pick Audio..." } else { "Pilih Audio..." }).clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("Audio", &["mp3", "wav", "ogg", "m4a"])
                        .pick_file()
                    {
                        if let Ok(bytes) = std::fs::read(&path) {
                            let fname = path.file_name().and_then(|s| s.to_str()).unwrap_or("sound.mp3");
                            match validate_and_save_asset(&data_dir, AssetKind::Sound, fname, &bytes) {
                                Ok(saved) => {
                                    rule.sound_file = Some(saved);
                                    save_now = true;
                                    toast_msg = Some(("Audio disimpan!".to_string(), false));
                                }
                                Err(e) => toast_msg = Some((e, true)),
                            }
                        }
                    }
                }
                if rule.sound_file.is_some() && secondary_btn(ui, if en { "Default Sound" } else { "Reset Suara" }).clicked() {
                    rule.sound_file = None;
                    save_now = true;
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.checkbox(&mut rule.tts_enabled, "AI TTS");
                ui.label("TTS:");
                ui.add(egui::TextEdit::singleline(&mut rule.tts_template).desired_width(300.0));
            });
        });
    }

    // Custom Gift Alerts with Live TikTok Gift Dropdown
    flork_card(ui, |ui| {
        ui.horizontal(|ui| {
            card_title(ui, if en { "Custom Gift Alerts (Live TikTok Gift List)" } else { "Gift Khusus (Dropdown Gift TikTok Live)" });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if secondary_btn(
                    ui,
                    if app.gift_refreshing {
                        "Memperbarui..."
                    } else if en {
                        "Update Gift List"
                    } else {
                        "Update List Gift"
                    },
                )
                .clicked()
                {
                    app.refresh_gifts();
                }
                ui.label(
                    RichText::new(format!("{} gift ({})", app.gift_catalog.gifts.len(), app.gift_catalog.source))
                        .size(11.0)
                        .color(Color32::from_gray(90)),
                );
            });
        });

        ui.horizontal_wrapped(|ui| {
            ui.label(if en { "Search Gift:" } else { "Cari Gift:" });
            ui.add(egui::TextEdit::singleline(&mut app.gift_search).hint_text("Rose / Galaxy / Lion...").desired_width(170.0));

            let q = app.gift_search.trim().to_ascii_lowercase();
            let filtered: Vec<_> = app
                .gift_catalog
                .gifts
                .iter()
                .filter(|g| q.is_empty() || g.name.to_ascii_lowercase().contains(&q))
                .take(120)
                .collect();

            egui::ComboBox::from_id_salt("tiktok_gift_picker")
                .selected_text(if app.new_cg_gift.is_empty() { "Pilih gift..." } else { app.new_cg_gift.as_str() })
                .width(230.0)
                .show_ui(ui, |ui| {
                    for g in filtered {
                        let label = format!("{} ({} coin)", g.name, g.diamond_count);
                        if ui.selectable_label(app.new_cg_gift == g.name, label).clicked() {
                            app.new_cg_gift = g.name.clone();
                        }
                    }
                });
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(if en { "Alert Text:" } else { "Teks Alert:" });
            ui.add(egui::TextEdit::singleline(&mut app.new_cg_template).desired_width(240.0));
            ui.label("TTS:");
            ui.add(egui::TextEdit::singleline(&mut app.new_cg_tts).desired_width(240.0));
            if primary_btn(ui, if en { "+ Add Rule" } else { "+ Tambah Gift Khusus" }).clicked() {
                if !app.new_cg_gift.trim().is_empty() {
                    app.config.alerts.custom_gifts.push(CustomGiftRule {
                        gift_name: app.new_cg_gift.trim().to_string(),
                        template: app.new_cg_template.clone(),
                        tts_template: app.new_cg_tts.clone(),
                        ..Default::default()
                    });
                    save_now = true;
                }
            }
        });

        ui.add_space(6.0);
        let mut remove_idx: Option<usize> = None;
        for (idx, cg) in app.config.alerts.custom_gifts.iter_mut().enumerate() {
            ui.group(|ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut cg.enabled, RichText::new(&cg.gift_name).strong());
                    ui.add(egui::TextEdit::singleline(&mut cg.template).desired_width(210.0));
                    ui.checkbox(&mut cg.tts_enabled, "TTS");
                    ui.add(egui::TextEdit::singleline(&mut cg.tts_template).desired_width(200.0));
                    if secondary_btn(ui, if en { "Sound" } else { "Suara" }).clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("Audio", &["mp3", "wav", "ogg", "m4a"])
                            .pick_file()
                        {
                            if let Ok(bytes) = std::fs::read(&path) {
                                let fname = path.file_name().and_then(|s| s.to_str()).unwrap_or("gift.mp3");
                                if let Ok(saved) = validate_and_save_asset(&data_dir, AssetKind::Sound, fname, &bytes) {
                                    cg.sound_file = Some(saved);
                                    save_now = true;
                                }
                            }
                        }
                    }
                    if danger_btn(ui, if en { "Delete" } else { "Hapus" }).clicked() {
                        remove_idx = Some(idx);
                    }
                });
            });
        }
        if let Some(idx) = remove_idx {
            app.config.alerts.custom_gifts.remove(idx);
            save_now = true;
        }
    });

    if primary_btn(ui, if en { "Save Alert Settings" } else { "Simpan Pengaturan Alert" }).clicked() {
        save_now = true;
    }
    if save_now {
        app.save_config();
    }
    if let Some((msg, is_err)) = toast_msg {
        app.notify(msg, is_err);
    }
}
