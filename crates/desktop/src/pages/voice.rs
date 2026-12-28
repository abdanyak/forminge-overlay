use super::{card_title, danger_btn, flork_card, page_header, primary_btn, secondary_btn};
use crate::app::FormingeApp;
use egui::{Color32, RichText};
use forminge_core::tts_player::TtsSpeakJob;

const VOICES: &[(&str, &str)] = &[
    ("default", "Standard (Google TTS)"),
    ("anime-cute", "Anime Cute (High Pitch)"),
    ("anime-jp", "Anime JP (Japanese)"),
    ("kawaii-soft", "Kawaii Soft"),
    ("energetic", "Energetic Host"),
    ("deep-narrator", "Deep Narrator"),
    ("demon-boss", "Demon Boss"),
    ("robot-mecha", "Robot Mecha"),
    ("en-brian", "Brian (English AI)"),
];

pub fn render(app: &mut FormingeApp, ui: &mut egui::Ui) {
    let en = app.is_en();
    page_header(
        ui,
        if en { "Voice & Comment Reader (AI TTS)" } else { "Suara AI & Baca Komentar Privat" },
        if en {
            "Pure Rust native audio playback (cpal/rodio) — read comments privately to your headset without viewers hearing."
        } else {
            "Pemutaran suara 100% Rust (cpal/rodio) — baca komentar hanya untuk telinga Anda sendiri tanpa masuk ke audio live."
        },
    );

    // Output Device Selector & Test
    flork_card(ui, |ui| {
        card_title(ui, if en { "Audio Output Device & Test" } else { "Perangkat Output Audio & Tes Suara" });
        ui.horizontal_wrapped(|ui| {
            ui.label(if en { "Speaker / Headset:" } else { "Speaker / Headset:" });
            let cur_dev = if app.config.tts.comment_tts_output_device.trim().is_empty() {
                app.default_output_device
                    .clone()
                    .unwrap_or_else(|| "Default System".to_string())
            } else {
                app.config.tts.comment_tts_output_device.clone()
            };
            egui::ComboBox::from_id_salt("tts_out_cb")
                .selected_text(cur_dev)
                .width(280.0)
                .show_ui(ui, |ui| {
                    if ui
                        .selectable_label(app.config.tts.comment_tts_output_device.is_empty(), "Default System")
                        .clicked()
                    {
                        app.config.tts.comment_tts_output_device.clear();
                    }
                    for d in &app.audio_outputs {
                        if ui
                            .selectable_label(app.config.tts.comment_tts_output_device == *d, d)
                            .clicked()
                        {
                            app.config.tts.comment_tts_output_device = d.clone();
                        }
                    }
                });
            if secondary_btn(ui, if en { "Reload Devices" } else { "Muat Ulang Output" }).clicked() {
                app.refresh_audio_devices();
            }
        });
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.add(egui::TextEdit::singleline(&mut app.tts_test_text).desired_width(300.0));
            if primary_btn(ui, if en { "Test Speak" } else { "Tes Suara AI" }).clicked() {
                let job = TtsSpeakJob {
                    text: app.tts_test_text.clone(),
                    lang: app.config.tts.comment_tts_lang.clone(),
                    voice: app.config.tts.comment_tts_voice.clone(),
                    volume: app.config.tts.comment_tts_volume,
                    rate: app.config.tts.comment_tts_rate,
                    output_device: Some(app.config.tts.comment_tts_output_device.clone()),
                    bypass_pause: true,
                };
                if let Err(e) = app.ctx_core.tts_player.enqueue(job, 0) {
                    app.notify(e, true);
                }
            }
            let paused = app.tts_status.paused;
            if secondary_btn(ui, if paused { "Resume" } else { "Pause" }).clicked() {
                app.ctx_core.tts_player.set_paused(!paused);
            }
            if danger_btn(ui, if en { "Clear Queue" } else { "Hapus Antrean" }).clicked() {
                app.ctx_core.tts_player.clear();
            }
        });
        ui.label(
            RichText::new(format!(
                "Backend: {} | Queued: {} | Playing: {}",
                app.tts_status.backend, app.tts_status.queued, app.tts_status.playing
            ))
            .size(11.0)
            .color(Color32::from_gray(90)),
        );
        if let Some(ref e) = app.tts_status.last_error {
            ui.label(RichText::new(e).color(Color32::from_rgb(200, 30, 30)).size(11.5));
        }
    });

    // Alert AI TTS
    flork_card(ui, |ui| {
        card_title(ui, if en { "Alert Notification AI Reader" } else { "Baca Notifikasi Alert oleh AI" });
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut app.config.tts.alert_tts_enabled, if en { "Enable Alert TTS" } else { "Aktifkan TTS Alert" });
            ui.checkbox(&mut app.config.tts.alert_tts_private, if en { "Private (Headset Only)" } else { "Privat (Hanya Saya)" });
        });
        voice_controls(
            ui,
            "alert_tts",
            &mut app.config.tts.alert_tts_lang,
            &mut app.config.tts.alert_tts_voice,
            &mut app.config.tts.alert_tts_volume,
            &mut app.config.tts.alert_tts_rate,
        );
    });

    // Private Comment Reader
    flork_card(ui, |ui| {
        card_title(ui, if en { "Private Comment Reader" } else { "Pembaca Komentar Privat" });
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut app.config.tts.comment_tts_enabled, if en { "Enable Comment Reader" } else { "Aktifkan Baca Komentar" });
            ui.checkbox(&mut app.config.tts.comment_tts_ignore_commands, if en { "Ignore !commands" } else { "Abaikan !perintah" });
        });
        voice_controls(
            ui,
            "comment_tts",
            &mut app.config.tts.comment_tts_lang,
            &mut app.config.tts.comment_tts_voice,
            &mut app.config.tts.comment_tts_volume,
            &mut app.config.tts.comment_tts_rate,
        );
        ui.horizontal_wrapped(|ui| {
            ui.label("Template:");
            ui.add(egui::TextEdit::singleline(&mut app.config.tts.comment_tts_template).desired_width(240.0));
            ui.label("Min len:");
            ui.add(egui::DragValue::new(&mut app.config.tts.comment_tts_min_len).range(1..=50));
            ui.label("Cooldown ms:");
            ui.add(egui::DragValue::new(&mut app.config.tts.comment_tts_cooldown_ms).range(200..=15000).speed(100));
        });
        if primary_btn(ui, if en { "Save Voice Settings" } else { "Simpan Pengaturan Suara" }).clicked() {
            app.save_config();
        }
    });

    // Live Chat Feed
    flork_card(ui, |ui| {
        card_title(ui, if en { "Live Comments Feed" } else { "Komentar Masuk Terbaru" });
        if app.chat_feed.is_empty() {
            ui.label(RichText::new(if en { "Waiting for live comments..." } else { "Menunggu komentar live..." }).color(Color32::from_gray(100)));
        } else {
            for line in app.chat_feed.iter().take(25) {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(line.timestamp.format("%H:%M:%S").to_string()).monospace().size(10.5).color(Color32::from_gray(110)));
                    ui.label(RichText::new(&line.user).strong());
                    ui.label(&line.comment);
                    if line.simulated {
                        ui.label(RichText::new("[SIM]").size(10.0).color(Color32::from_gray(120)));
                    }
                });
            }
        }
    });
}

fn voice_controls(
    ui: &mut egui::Ui,
    salt: &str,
    lang: &mut String,
    voice: &mut String,
    volume: &mut f32,
    rate: &mut f32,
) {
    ui.horizontal_wrapped(|ui| {
        ui.label("Bahasa:");
        egui::ComboBox::from_id_salt(format!("{salt}_lang"))
            .selected_text(lang.as_str())
            .width(72.0)
            .show_ui(ui, |ui| {
                for l in ["id", "en", "ja"] {
                    ui.selectable_value(lang, l.to_string(), l);
                }
            });
        ui.label("Voice:");
        let cur_v = VOICES.iter().find(|(k, _)| *k == voice.as_str()).map(|(_, lbl)| *lbl).unwrap_or("Standard");
        egui::ComboBox::from_id_salt(format!("{salt}_voice"))
            .selected_text(cur_v)
            .width(200.0)
            .show_ui(ui, |ui| {
                for (k, lbl) in VOICES {
                    ui.selectable_value(voice, (*k).to_string(), *lbl);
                }
            });
        ui.add(egui::Slider::new(volume, 0.0..=1.0).text("Vol"));
        ui.add(egui::Slider::new(rate, 0.6..=1.6).text("Rate"));
    });
}
