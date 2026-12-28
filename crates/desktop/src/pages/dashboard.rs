use super::{card_title, danger_btn, flork_card, page_header, primary_btn, secondary_btn};
use crate::app::{FormingeApp, Page};
use egui::{Color32, RichText, Rounding, Stroke, Vec2};
use forminge_core::state::{TikTokStatus, WsMessage};

pub fn render(app: &mut FormingeApp, ui: &mut egui::Ui) {
    let en = app.is_en();
    page_header(
        ui,
        if en { "Dashboard" } else { "Ringkasan Studio" },
        if en {
            "Pure Rust native desktop control center — zero WebView2. Browser Sources stay active for OBS / TikTok Live Studio."
        } else {
            "Pusat kontrol desktop 100% Rust tanpa WebView2. URL Browser Source tetap aktif untuk OBS / TikTok Live Studio."
        },
    );

    // TikTok Connection Card
    flork_card(ui, |ui| {
        card_title(ui, if en { "TikTok Live Connection" } else { "Koneksi TikTok Live" });
        ui.horizontal_wrapped(|ui| {
            ui.label("@");
            let resp = ui.add(
                egui::TextEdit::singleline(&mut app.tiktok_user_input)
                    .hint_text("username_tiktok")
                    .desired_width(220.0),
            );
            if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                app.connect_tiktok();
            }

            let is_busy = matches!(
                app.state.tiktok_status,
                TikTokStatus::Connecting | TikTokStatus::Reconnecting | TikTokStatus::Connected
            );
            if !is_busy {
                if primary_btn(ui, if en { "Connect Live" } else { "Hubungkan Live" }).clicked() {
                    app.connect_tiktok();
                }
            } else if danger_btn(ui, if en { "Disconnect / Cancel" } else { "Putus / Batal" }).clicked() {
                app.disconnect_tiktok();
            }

            if secondary_btn(ui, if en { "Open Logs" } else { "Buka Log" }).clicked() {
                app.open_logs_folder();
            }
        });

        ui.add_space(4.0);
        let (badge_bg, badge_label) = match app.state.tiktok_status {
            TikTokStatus::Connected => (Color32::from_rgb(22, 163, 74), if en { "CONNECTED" } else { "TERHUBUNG" }),
            TikTokStatus::Connecting => (Color32::from_rgb(217, 119, 6), if en { "CONNECTING..." } else { "MENGHUBUNGKAN..." }),
            TikTokStatus::Reconnecting => (Color32::from_rgb(234, 88, 12), if en { "RECONNECTING..." } else { "MENYAMBUNG ULANG..." }),
            TikTokStatus::Error => (Color32::from_rgb(220, 38, 38), "ERROR"),
            TikTokStatus::Disconnected => (Color32::from_gray(110), if en { "DISCONNECTED" } else { "TERPUTUS" }),
        };
        ui.horizontal_wrapped(|ui| {
            egui::Frame::NONE
                .fill(badge_bg)
                .corner_radius(Rounding::same(4))
                .inner_margin(egui::Margin::symmetric(8, 3))
                .show(ui, |ui| {
                    ui.label(RichText::new(badge_label).color(Color32::WHITE).strong().size(11.0));
                });
            if let Some(started) = app.tiktok_connect_started {
                ui.label(
                    RichText::new(format!("{}s", started.elapsed().as_secs()))
                        .size(11.5)
                        .color(Color32::from_gray(90)),
                );
            }
            if let Some(ref room) = app.state.tiktok_room_id {
                ui.label(
                    RichText::new(format!("Room ID: {room}"))
                        .size(11.5)
                        .color(Color32::from_gray(80)),
                );
            }
        });
        if let Some(ref err) = app.state.tiktok_error {
            ui.add_space(4.0);
            ui.label(RichText::new(err).color(Color32::from_rgb(200, 30, 30)).size(12.0));
        }
    });

    // Quick Session Stats
    flork_card(ui, |ui| {
        card_title(ui, if en { "Live Session Summary" } else { "Statistik Sesi Live" });
        let cols = [
            (if en { "Total Likes" } else { "Total Tap/Like" }, app.state.like_count.to_string()),
            (if en { "Viewers" } else { "Penonton" }, app.state.viewer_count.to_string()),
            ("Join", app.state.counters.joins.to_string()),
            ("Follow", app.state.counters.follows.to_string()),
            ("Share", app.state.counters.shares.to_string()),
            ("Gift", format!("{} ({} coin)", app.state.counters.gifts, app.state.counters.diamonds)),
        ];
        ui.horizontal_wrapped(|ui| {
            for (lbl, val) in cols {
                egui::Frame::NONE
                    .fill(Color32::from_gray(246))
                    .stroke(Stroke::new(1.0_f32, Color32::BLACK))
                    .corner_radius(Rounding::same(8))
                    .inner_margin(egui::Margin::symmetric(14, 10))
                    .show(ui, |ui| {
                        ui.set_min_width(120.0);
                        ui.vertical(|ui| {
                            ui.label(RichText::new(lbl).size(11.0).color(Color32::from_gray(90)));
                            ui.label(RichText::new(val).size(18.0).strong().color(Color32::BLACK));
                        });
                    });
            }
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if secondary_btn(ui, if en { "Open Canvas Studio" } else { "Buka Canvas Studio" }).clicked() {
                app.active_page = Page::Canvas;
            }
            if secondary_btn(ui, if en { "MLBB Rank" } else { "Rank MLBB" }).clicked() {
                app.active_page = Page::Mlbb;
            }
            if secondary_btn(ui, if en { "Themes (10)" } else { "Tema (10)" }).clicked() {
                app.active_page = Page::Themes;
            }
            if secondary_btn(ui, if en { "Reset Counters" } else { "Reset Counter" }).clicked() {
                let c = app.ctx_core.clone();
                app.rt.spawn(async move {
                    let counters = {
                        let mut s = c.state.write().await;
                        s.counters = Default::default();
                        s.counters.clone()
                    };
                    c.broadcast(WsMessage::Counters(counters));
                    c.persist_session().await;
                });
                app.notify(if en { "Counters reset" } else { "Counter direset" }, false);
            }
        });
    });

    // OBS Browser Source URLs
    flork_card(ui, |ui| {
        card_title(
            ui,
            if en {
                "OBS / TikTok Live Studio Browser Sources"
            } else {
                "URL Browser Source (OBS / TikTok Live Studio)"
            },
        );
        let urls: &[(&str, &str)] = &[
            (if en { "All Overlays (Canvas)" } else { "Semua Overlay (Canvas)" }, "/overlay/all"),
            ("Like Counter", "/overlay/likes"),
            ("Live Alerts", "/overlay/alerts"),
            ("Reactive Avatar", "/overlay/avatar"),
            ("Valorant Rank", "/overlay/valorant"),
            ("MLBB Rank", "/overlay/mlbb"),
        ];
        let mut copy_req: Option<(String, &str)> = None;
        let mut open_req: Option<String> = None;
        for (label, path) in urls {
            let full = app.overlay_url(path);
            ui.horizontal(|ui| {
                ui.allocate_ui_with_layout(
                    Vec2::new(190.0, 26.0),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        ui.label(RichText::new(*label).strong().color(Color32::BLACK));
                    },
                );
                let mut disp = full.clone();
                ui.add(
                    egui::TextEdit::singleline(&mut disp)
                        .desired_width(340.0)
                        .interactive(false),
                );
                if secondary_btn(ui, if en { "Copy" } else { "Salin" }).clicked() {
                    copy_req = Some((full.clone(), *label));
                }
                if secondary_btn(ui, if en { "Open" } else { "Buka" }).clicked() {
                    open_req = Some(full.clone());
                }
            });
            ui.add_space(2.0);
        }
        if let Some((u, lbl)) = copy_req {
            app.copy_text(&u, lbl);
        }
        if let Some(u) = open_req {
            app.open_url(&u);
        }
    });

    // Recent Event Log
    flork_card(ui, |ui| {
        ui.horizontal(|ui| {
            card_title(ui, if en { "Recent Event Log" } else { "Log Event Terbaru" });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if danger_btn(ui, if en { "Clear Log" } else { "Hapus Log" }).clicked() {
                    let c = app.ctx_core.clone();
                    app.rt.spawn(async move {
                        {
                            let mut s = c.state.write().await;
                            s.recent_events.clear();
                        }
                        c.broadcast(WsMessage::EventsCleared);
                    });
                    app.state.recent_events.clear();
                    app.notify(if en { "Event log cleared" } else { "Log event dibersihkan" }, false);
                }
            });
        });

        if app.state.recent_events.is_empty() {
            ui.label(
                RichText::new(if en {
                    "No live events yet. Connect TikTok or fire a test in Simulator."
                } else {
                    "Belum ada event live. Hubungkan TikTok atau uji dari halaman Simulator."
                })
                .color(Color32::from_gray(100)),
            );
        } else {
            for entry in app.state.recent_events.iter().take(20) {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(entry.timestamp.format("%H:%M:%S").to_string())
                            .monospace()
                            .size(11.0)
                            .color(Color32::from_gray(110)),
                    );
                    let tag = if entry.simulated {
                        format!("[SIM:{}]", entry.kind.to_uppercase())
                    } else {
                        format!("[{}]", entry.kind.to_uppercase())
                    };
                    ui.label(RichText::new(tag).strong().size(11.0).color(Color32::BLACK));
                    ui.label(RichText::new(&entry.user).strong().size(12.0));
                    ui.label(RichText::new(&entry.detail).size(12.0).color(Color32::from_gray(70)));
                });
            }
        }
    });
}
