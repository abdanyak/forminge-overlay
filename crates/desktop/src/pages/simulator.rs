use super::{card_title, danger_btn, flork_card, page_header, primary_btn, secondary_btn};
use crate::app::FormingeApp;
use egui::{Color32, RichText};

pub fn render(app: &mut FormingeApp, ui: &mut egui::Ui) {
    let en = app.is_en();
    page_header(
        ui,
        "Simulator",
        if en {
            "Trigger test TikTok events safely without going live — simulated likers never persist across restarts."
        } else {
            "Uji alert, like, gift, dan komentar tanpa harus live — data simulasi tidak tersimpan ke sesi asli."
        },
    );

    flork_card(ui, |ui| {
        card_title(ui, if en { "Event Parameters" } else { "Parameter Event Uji" });
        ui.horizontal_wrapped(|ui| {
            ui.label("User:");
            ui.add(egui::TextEdit::singleline(&mut app.sim_user).desired_width(150.0));
            ui.label("Gift:");
            ui.add(egui::TextEdit::singleline(&mut app.sim_gift_name).desired_width(130.0));
            ui.label("Count:");
            ui.add(egui::DragValue::new(&mut app.sim_gift_count).range(1..=999));
            ui.label("Diamonds:");
            ui.add(egui::DragValue::new(&mut app.sim_gift_diamonds).range(1..=50000));
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("Komentar:");
            ui.add(egui::TextEdit::singleline(&mut app.sim_chat_text).desired_width(300.0));
            ui.label("Likes:");
            ui.add(egui::DragValue::new(&mut app.sim_like_burst).range(1..=10000));
        });
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            if secondary_btn(ui, "Test Join").clicked() { fire(app, "join", None, None, None); }
            if secondary_btn(ui, "Test Follow").clicked() { fire(app, "follow", None, None, None); }
            if secondary_btn(ui, "Test Share").clicked() { fire(app, "share", None, None, None); }
            let gname = app.sim_gift_name.clone();
            let gcnt = app.sim_gift_count;
            let gdia = app.sim_gift_diamonds;
            if primary_btn(ui, "Test Gift").clicked() { fire(app, "gift", Some(gname), Some(gcnt), Some(gdia)); }
            let burst = app.sim_like_burst;
            if secondary_btn(ui, &format!("Test +{burst} Likes")).clicked() { fire(app, "like", None, Some(burst), None); }
            let chat = app.sim_chat_text.clone();
            if secondary_btn(ui, "Test Chat").clicked() { fire(app, "chat", Some(chat), None, None); }
        });
    });

    flork_card(ui, |ui| {
        card_title(ui, if en { "Auto Simulator" } else { "Simulasi Otomatis" });
        ui.horizontal_wrapped(|ui| {
            ui.label("Interval (ms):");
            ui.add(egui::DragValue::new(&mut app.sim_auto_interval_ms).range(800..=15000).speed(100));
            if !app.state.auto_sim_running {
                if primary_btn(ui, if en { "Start Auto-Sim" } else { "Mulai Auto-Sim" }).clicked() {
                    let c = app.ctx_core.clone();
                    let iv = app.sim_auto_interval_ms;
                    app.rt.spawn(async move {
                        forminge_core::simulator::start_auto_sim(c, iv).await;
                    });
                }
            } else if danger_btn(ui, if en { "Stop Auto-Sim" } else { "Hentikan Auto-Sim" }).clicked() {
                let c = app.ctx_core.clone();
                app.rt.spawn(async move {
                    forminge_core::simulator::stop_auto_sim(&c).await;
                });
            }
            ui.label(
                RichText::new(if app.state.auto_sim_running { "RUNNING ●" } else { "STOPPED" })
                    .strong()
                    .color(if app.state.auto_sim_running { Color32::from_rgb(22, 163, 74) } else { Color32::from_gray(95) }),
            );
        });
    });
}

fn fire(app: &mut FormingeApp, event: &'static str, gift_or_chat: Option<String>, count: Option<u64>, diamonds: Option<u64>) {
    let c = app.ctx_core.clone();
    let user = Some(app.sim_user.clone());
    app.rt.spawn(async move {
        let _ = forminge_core::simulator::trigger_simulated_event(&c, event, user, gift_or_chat, count, diamonds, None).await;
    });
}
