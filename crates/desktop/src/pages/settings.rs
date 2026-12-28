use super::{card_title, flork_card, page_header, primary_btn, secondary_btn};
use crate::app::FormingeApp;
use egui::{Color32, RichText};
use forminge_core::config::Language;
use forminge_core::logging::active_logs_dir;
use forminge_core::state::APP_VERSION;

pub fn render(app: &mut FormingeApp, ui: &mut egui::Ui) {
    let en = app.is_en();
    page_header(
        ui,
        if en { "Settings & Auto-Update" } else { "Pengaturan & Pembaruan" },
        if en {
            "Configure language, local server port, diagnostic logs, and pure Rust GitHub Releases updates."
        } else {
            "Atur bahasa, port server overlay, folder log diagnostik, dan pembaruan otomatis dari GitHub Releases."
        },
    );

    // General
    flork_card(ui, |ui| {
        card_title(ui, if en { "General" } else { "Umum" });
        ui.horizontal_wrapped(|ui| {
            ui.label(if en { "Language:" } else { "Bahasa:" });
            egui::ComboBox::from_id_salt("settings_lang_cb")
                .selected_text(if en { "English" } else { "Bahasa Indonesia" })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut app.config.language, Language::Id, "Bahasa Indonesia");
                    ui.selectable_value(&mut app.config.language, Language::En, "English");
                });
            ui.label(if en { "Overlay Port:" } else { "Port Server:" });
            ui.add(egui::DragValue::new(&mut app.config.server_port).range(1024..=65535));
            ui.checkbox(&mut app.config.updater.auto_check, if en { "Auto check updates" } else { "Cek update otomatis" });
        });
        ui.horizontal(|ui| {
            ui.label("GitHub Repo:");
            ui.add(egui::TextEdit::singleline(&mut app.config.updater.github_repo).desired_width(260.0));
        });
        if primary_btn(ui, if en { "Save Settings" } else { "Simpan Pengaturan" }).clicked() {
            app.save_config();
        }
    });

    // Auto-Update
    flork_card(ui, |ui| {
        card_title(ui, if en { "App Updates" } else { "Pembaruan Aplikasi" });
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(format!("Versi terpasang: v{APP_VERSION}")).strong());
            if secondary_btn(
                ui,
                if app.update_checking {
                    "Mengecek..."
                } else if en {
                    "Check for Updates"
                } else {
                    "Cek Update Sekarang"
                },
            )
            .clicked()
            {
                app.check_updates();
            }
        });
        if let Some(res) = app.update_result.clone() {
            if let Some(err) = res.error {
                ui.label(RichText::new(err).color(Color32::from_rgb(200, 30, 30)));
            } else if res.update_available {
                let latest = res.latest_version.clone().unwrap_or_default();
                ui.label(RichText::new(format!("Versi baru tersedia: v{latest}")).strong().color(Color32::from_rgb(22, 163, 74)));
                ui.horizontal_wrapped(|ui| {
                    if let (Some(url), Some(name)) = (res.installer_url, res.installer_name) {
                        if primary_btn(
                            ui,
                            if app.update_downloading {
                                "Mengunduh..."
                            } else {
                                "Download & Install Update"
                            },
                        )
                        .clicked()
                        {
                            app.download_and_launch_update(url, name);
                        }
                    }
                    if let Some(rel_url) = res.release_url {
                        if secondary_btn(ui, if en { "Open Release Page" } else { "Buka Halaman Rilis" }).clicked() {
                            app.open_url(&rel_url);
                        }
                    }
                });
            } else {
                ui.label(RichText::new(if en { "You are on the latest version!" } else { "Aplikasi sudah versi terbaru!" }).color(Color32::from_rgb(22, 163, 74)));
            }
        }
    });

    // Logs
    flork_card(ui, |ui| {
        ui.horizontal(|ui| {
            card_title(ui, if en { "Diagnostic Logs" } else { "Folder Log Diagnostik" });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if secondary_btn(ui, if en { "Refresh Log" } else { "Muat Ulang Log" }).clicked() {
                    app.refresh_logs_preview();
                }
                if primary_btn(ui, if en { "Open Logs Folder" } else { "Buka Folder Log" }).clicked() {
                    app.open_logs_folder();
                }
            });
        });
        ui.label(
            RichText::new(format!("Lokasi: {}", active_logs_dir(&app.data_dir).display()))
                .monospace()
                .size(11.0)
                .color(Color32::from_gray(85)),
        );
        egui::ScrollArea::vertical()
            .id_salt("settings_log_scroll")
            .max_height(220.0)
            .show(ui, |ui| {
                ui.add(
                    egui::TextEdit::multiline(&mut app.recent_logs_text.clone())
                        .font(egui::TextStyle::Monospace)
                        .desired_width(f32::INFINITY)
                        .desired_rows(12),
                );
            });
    });
}
