use crate::assets_ui::UiAssets;
use crate::pages;
use crate::tray::{DesktopTray, TrayAction};
use chrono::{DateTime, Utc};
use egui::{Color32, FontId, RichText, Rounding, Stroke, Vec2, ViewportCommand};
use forminge_core::gifts::{self, GiftCatalog};
use forminge_core::logging::{active_logs_dir, open_folder_in_os, read_recent_logs};
use forminge_core::state::{AppContext, RuntimeState, TikTokStatus, WsMessage, APP_VERSION};
use forminge_core::updater::UpdateCheckResult;
use forminge_core::AppConfig;
use std::collections::VecDeque;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use tokio::runtime::Runtime;
use tokio::sync::mpsc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Dashboard,
    Themes,
    Likes,
    Alerts,
    Avatar,
    Valorant,
    Mlbb,
    Canvas,
    Voice,
    Simulator,
    Settings,
}

#[derive(Debug, Clone)]
pub struct ChatLine {
    pub user: String,
    pub comment: String,
    pub simulated: bool,
    pub timestamp: DateTime<Utc>,
}

pub enum UiEvent {
    Toast { text: String, is_err: bool },
    ConfigSaved(AppConfig),
    GiftCatalogLoaded(GiftCatalog),
    AudioInputs(Vec<String>),
    AudioOutputs { devices: Vec<String>, default_device: Option<String> },
    UpdateResult(UpdateCheckResult),
    UpdateDownloaded(PathBuf),
    UpdateError(String),
    MlbbSynced(forminge_core::mlbb::MlbbState),
    ValorantUpdated(forminge_core::state::ValorantState),
}

pub struct FormingeApp {
    pub rt: Runtime,
    pub ctx_core: AppContext,
    pub data_dir: PathBuf,
    pub config: AppConfig,
    pub state: RuntimeState,
    pub assets: UiAssets,
    pub active_page: Page,

    pub ui_tx: mpsc::UnboundedSender<UiEvent>,
    ui_rx: mpsc::UnboundedReceiver<UiEvent>,
    ws_rx: tokio::sync::broadcast::Receiver<WsMessage>,

    pub toast: Option<(String, bool, Instant)>,
    pub tiktok_user_input: String,
    pub tiktok_connect_started: Option<Instant>,

    pub gift_catalog: GiftCatalog,
    pub gift_search: String,
    pub gift_refreshing: bool,

    pub audio_inputs: Vec<String>,
    pub audio_outputs: Vec<String>,
    pub default_output_device: Option<String>,

    pub chat_feed: VecDeque<ChatLine>,
    pub tts_test_text: String,
    pub tts_status: forminge_core::tts_player::TtsPlayerStatus,

    // MLBB manual editor buffers
    pub mlbb_edit_tier: u32,
    pub mlbb_edit_div: String,
    pub mlbb_edit_stars: i32,
    pub mlbb_edit_wins: u32,
    pub mlbb_edit_losses: u32,
    pub mlbb_edit_peak: String,
    pub mlbb_syncing: bool,

    // Valorant manual editor buffers
    pub val_edit_tier_id: u32,
    pub val_edit_rr: i32,

    // Simulator form
    pub sim_user: String,
    pub sim_gift_name: String,
    pub sim_gift_count: u64,
    pub sim_gift_diamonds: u64,
    pub sim_chat_text: String,
    pub sim_like_burst: u64,
    pub sim_auto_interval_ms: u64,

    // Likes multi-sim
    pub multi_like_users: usize,
    pub multi_like_min: u64,
    pub multi_like_max: u64,

    // Canvas Studio state
    pub canvas_selected: Option<String>,
    pub canvas_zoom: f32,
    pub canvas_drag_widget: Option<String>,
    pub canvas_resize_widget: Option<String>,
    pub canvas_snap_x: Option<f32>,
    pub canvas_snap_y: Option<f32>,
    pub canvas_dirty: bool,

    // Settings / updater / logs
    pub update_checking: bool,
    pub update_downloading: bool,
    pub update_result: Option<UpdateCheckResult>,
    pub recent_logs_text: String,
    pub last_logs_refresh: Instant,
    pub last_state_sync: Instant,

    // Alerts custom gift UI
    pub new_cg_gift: String,
    pub new_cg_template: String,
    pub new_cg_tts: String,

    // Window / tray
    tray: Option<DesktopTray>,
    allow_quit: bool,
    clipboard: Option<arboard::Clipboard>,
}

impl FormingeApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        rt: Runtime,
        ctx_core: AppContext,
        data_dir: PathBuf,
        initial_config: AppConfig,
        tray: Option<DesktopTray>,
    ) -> Self {
        apply_flork_theme(&cc.egui_ctx);
        let assets = UiAssets::load(&cc.egui_ctx);
        let ws_rx = ctx_core.ws_tx.subscribe();
        let (ui_tx, ui_rx) = mpsc::unbounded_channel();

        let initial_state = rt.block_on(async { ctx_core.state.read().await.clone() });
        let gift_catalog = gifts::load_catalog(&data_dir);
        let (audio_outputs, default_output_device) = forminge_core::audio::list_output_devices();
        let audio_inputs = forminge_core::audio::list_input_devices();
        let tts_status = ctx_core.tts_player.status();

        let mut app = Self {
            rt,
            ctx_core,
            data_dir: data_dir.clone(),
            tiktok_user_input: initial_config.tiktok.username.clone(),
            mlbb_edit_tier: initial_state.mlbb.tier_id,
            mlbb_edit_div: if initial_state.mlbb.division.is_empty() {
                "III".to_string()
            } else {
                initial_state.mlbb.division.clone()
            },
            mlbb_edit_stars: initial_state.mlbb.stars,
            mlbb_edit_wins: initial_state.mlbb.session_wins,
            mlbb_edit_losses: initial_state.mlbb.session_losses,
            mlbb_edit_peak: initial_state.mlbb.peak_tier_name.clone(),
            mlbb_syncing: false,
            val_edit_tier_id: initial_state.valorant.tier_id,
            val_edit_rr: initial_state.valorant.rr,
            config: initial_config,
            state: initial_state,
            assets,
            active_page: Page::Dashboard,
            ui_tx,
            ui_rx,
            ws_rx,
            toast: None,
            tiktok_connect_started: None,
            gift_catalog,
            gift_search: String::new(),
            gift_refreshing: false,
            audio_inputs,
            audio_outputs,
            default_output_device,
            chat_feed: VecDeque::new(),
            tts_test_text: "Halo! Ini tes suara AI Forminge Overlay.".to_string(),
            tts_status,
            sim_user: "RizkyGaming".to_string(),
            sim_gift_name: "Rose".to_string(),
            sim_gift_count: 1,
            sim_gift_diamonds: 1,
            sim_chat_text: "Halo bang, semangat live nya!".to_string(),
            sim_like_burst: 50,
            sim_auto_interval_ms: 2400,
            multi_like_users: 5,
            multi_like_min: 30,
            multi_like_max: 350,
            canvas_selected: Some("mlbb".to_string()),
            canvas_zoom: 0.44,
            canvas_drag_widget: None,
            canvas_resize_widget: None,
            canvas_snap_x: None,
            canvas_snap_y: None,
            canvas_dirty: false,
            update_checking: false,
            update_downloading: false,
            update_result: None,
            recent_logs_text: String::new(),
            last_logs_refresh: Instant::now() - Duration::from_secs(10),
            last_state_sync: Instant::now(),
            new_cg_gift: "Galaxy".to_string(),
            new_cg_template: "WAH! {user} mengirim {count}× {gift}!".to_string(),
            new_cg_tts: "Terima kasih {user} sudah mengirim {count} {gift}!".to_string(),
            tray,
            allow_quit: false,
            clipboard: arboard::Clipboard::new().ok(),
        };

        app.refresh_logs_preview();
        if app.config.updater.auto_check {
            app.check_updates();
        }
        app
    }

    pub fn is_en(&self) -> bool {
        self.config.language == forminge_core::config::Language::En
    }

    pub fn tr<'a>(&self, id_text: &'a str, en_text: &'a str) -> &'a str {
        if self.is_en() {
            en_text
        } else {
            id_text
        }
    }

    pub fn notify(&mut self, text: impl Into<String>, is_err: bool) {
        self.toast = Some((text.into(), is_err, Instant::now() + Duration::from_secs(4)));
    }

    pub fn copy_text(&mut self, text: &str, label: &str) {
        if let Some(ref mut cb) = self.clipboard {
            if cb.set_text(text.to_string()).is_ok() {
                self.notify(format!("{} {label}", self.tr("Disalin:", "Copied:")), false);
                return;
            }
        }
        self.notify(self.tr("Gagal menyalin ke clipboard", "Failed to copy to clipboard"), true);
    }

    pub fn open_url(&mut self, url: &str) {
        if let Err(e) = open::that(url) {
            self.notify(format!("Gagal membuka URL: {e}"), true);
        }
    }

    pub fn open_logs_folder(&mut self) {
        let dir = active_logs_dir(&self.data_dir);
        if let Err(e) = open_folder_in_os(&dir) {
            self.notify(format!("Gagal membuka folder log: {e}"), true);
        }
    }

    pub fn refresh_logs_preview(&mut self) {
        let val = read_recent_logs(&self.data_dir, 140);
        self.recent_logs_text = val
            .get("app_log")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        self.last_logs_refresh = Instant::now();
    }

    pub fn save_config(&mut self) {
        let mut next = self.config.clone();
        next.sanitized();
        self.config = next.clone();
        let ctx_c = self.ctx_core.clone();
        let tx = self.ui_tx.clone();
        let en = self.is_en();
        self.rt.spawn(async move {
            let prev_mic = ctx_c.config.read().await.avatar.mic_device.clone();
            let mic_changed = prev_mic != next.avatar.mic_device;
            if let Err(e) = next.save_to_dir(&ctx_c.data_dir) {
                let _ = tx.send(UiEvent::Toast {
                    text: format!("Save failed: {e}"),
                    is_err: true,
                });
                return;
            }
            let pub_json = next.to_public_overlay_json();
            let new_goal = next.likes.goal;
            {
                let mut w = ctx_c.config.write().await;
                *w = next.clone();
            }
            ctx_c.broadcast(WsMessage::ConfigUpdated(pub_json));
            let (total, recent_liker, viewers, top_likers) = {
                let s = ctx_c.state.read().await;
                (s.like_count, s.recent_liker.clone(), s.viewer_count, s.top_likers.clone())
            };
            ctx_c.broadcast(WsMessage::Likes {
                total,
                delta: 0,
                goal: new_goal,
                recent_liker,
                top_likers,
                viewer_count: viewers,
            });
            if mic_changed {
                let v = *ctx_c.audio_reload_tx.borrow();
                let _ = ctx_c.audio_reload_tx.send(v.wrapping_add(1));
            }
            let _ = tx.send(UiEvent::ConfigSaved(next));
            let _ = tx.send(UiEvent::Toast {
                text: if en { "Settings saved!" } else { "Pengaturan disimpan!" }.to_string(),
                is_err: false,
            });
        });
    }

    pub fn connect_tiktok(&mut self) {
        let username = self.tiktok_user_input.trim().to_string();
        if username.is_empty() {
            self.notify(
                self.tr("Masukkan @username TikTok dulu", "Enter a TikTok @username first"),
                true,
            );
            return;
        }
        self.config.tiktok.username = username.clone();
        self.save_config();
        self.tiktok_connect_started = Some(Instant::now());
        let ctx_c = self.ctx_core.clone();
        let tx = self.ui_tx.clone();
        self.rt.spawn(async move {
            if let Err(e) = forminge_core::tiktok::connect(ctx_c, username).await {
                let _ = tx.send(UiEvent::Toast { text: e, is_err: true });
            }
        });
    }

    pub fn disconnect_tiktok(&mut self) {
        self.tiktok_connect_started = None;
        let ctx_c = self.ctx_core.clone();
        self.rt.spawn(async move {
            forminge_core::tiktok::disconnect(&ctx_c).await;
        });
    }

    pub fn refresh_gifts(&mut self) {
        if self.gift_refreshing {
            return;
        }
        self.gift_refreshing = true;
        let ctx_c = self.ctx_core.clone();
        let tx = self.ui_tx.clone();
        self.rt.spawn(async move {
            let room_id = ctx_c.state.read().await.tiktok_room_id.clone();
            match forminge_core::gifts::refresh_catalog(
                &ctx_c.http_client,
                &ctx_c.data_dir,
                room_id.as_deref(),
            )
            .await
            {
                Ok(cat) => {
                    let count = cat.gifts.len();
                    let _ = tx.send(UiEvent::GiftCatalogLoaded(cat));
                    let _ = tx.send(UiEvent::Toast {
                        text: format!("List gift diperbarui ({count} gift)"),
                        is_err: false,
                    });
                }
                Err(e) => {
                    let _ = tx.send(UiEvent::Toast {
                        text: format!("Gagal update gift: {e}"),
                        is_err: true,
                    });
                }
            }
        });
    }

    pub fn refresh_audio_devices(&mut self) {
        let tx = self.ui_tx.clone();
        let ctx_c = self.ctx_core.clone();
        self.rt.spawn(async move {
            let inputs = forminge_core::audio::list_input_devices();
            let (outputs, def) = forminge_core::audio::list_output_devices();
            {
                let mut s = ctx_c.state.write().await;
                s.audio.devices = inputs.clone();
            }
            let _ = tx.send(UiEvent::AudioInputs(inputs));
            let _ = tx.send(UiEvent::AudioOutputs {
                devices: outputs,
                default_device: def,
            });
        });
    }

    pub fn check_updates(&mut self) {
        if self.update_checking {
            return;
        }
        self.update_checking = true;
        let ctx_c = self.ctx_core.clone();
        let tx = self.ui_tx.clone();
        self.rt.spawn(async move {
            let res = forminge_core::updater::check_github_release(&ctx_c).await;
            let _ = tx.send(UiEvent::UpdateResult(res));
        });
    }

    pub fn download_and_launch_update(&mut self, url: String, name: String) {
        if self.update_downloading {
            return;
        }
        self.update_downloading = true;
        let client = self.ctx_core.http_client.clone();
        let tx = self.ui_tx.clone();
        self.rt.spawn(async move {
            match forminge_core::updater::download_installer(&client, &url, &name).await {
                Ok(path) => {
                    let _ = tx.send(UiEvent::UpdateDownloaded(path));
                }
                Err(e) => {
                    let _ = tx.send(UiEvent::UpdateError(e));
                }
            }
        });
    }

    pub fn sync_mlbb_now(&mut self) {
        self.mlbb_syncing = true;
        self.save_config();
        let ctx_c = self.ctx_core.clone();
        let tx = self.ui_tx.clone();
        self.rt.spawn(async move {
            let out = forminge_core::mlbb::sync_mlbb(&ctx_c).await;
            let _ = tx.send(UiEvent::MlbbSynced(out));
        });
    }

    pub fn overlay_url(&self, path: &str) -> String {
        format!("http://127.0.0.1:{}{path}", self.config.server_port)
    }

    fn drain_events(&mut self) {
        while let Ok(ev) = self.ui_rx.try_recv() {
            match ev {
                UiEvent::Toast { text, is_err } => self.notify(text, is_err),
                UiEvent::ConfigSaved(c) => {
                    let _ = c;
                }
                UiEvent::GiftCatalogLoaded(cat) => {
                    self.gift_catalog = cat;
                    self.gift_refreshing = false;
                }
                UiEvent::AudioInputs(list) => self.audio_inputs = list,
                UiEvent::AudioOutputs { devices, default_device } => {
                    self.audio_outputs = devices;
                    self.default_output_device = default_device;
                }
                UiEvent::UpdateResult(res) => {
                    self.update_checking = false;
                    self.update_result = Some(res);
                }
                UiEvent::UpdateDownloaded(path) => {
                    self.update_downloading = false;
                    self.notify(format!("Installer siap: {}", path.display()), false);
                    let _ = std::process::Command::new(&path).spawn();
                    self.allow_quit = true;
                }
                UiEvent::UpdateError(e) => {
                    self.update_downloading = false;
                    self.notify(e, true);
                }
                UiEvent::MlbbSynced(m) => {
                    self.mlbb_syncing = false;
                    let is_err = m.sync_status == "error";
                    if let Some(msg) = m.sync_message.clone() {
                        self.notify(msg, is_err);
                    }
                    self.state.mlbb = m;
                    self.sync_mlbb_editor_from_state();
                }
                UiEvent::ValorantUpdated(v) => {
                    self.state.valorant = v;
                    self.val_edit_tier_id = self.state.valorant.tier_id;
                    self.val_edit_rr = self.state.valorant.rr;
                }
            }
        }

        loop {
            match self.ws_rx.try_recv() {
                Ok(msg) => self.apply_ws_message(msg),
                Err(tokio::sync::broadcast::error::TryRecvError::Empty) => break,
                Err(tokio::sync::broadcast::error::TryRecvError::Lagged(_)) => continue,
                Err(tokio::sync::broadcast::error::TryRecvError::Closed) => break,
            }
        }
    }

    pub fn sync_mlbb_editor_from_state(&mut self) {
        self.mlbb_edit_tier = self.state.mlbb.tier_id;
        if !self.state.mlbb.division.is_empty() {
            self.mlbb_edit_div = self.state.mlbb.division.clone();
        }
        self.mlbb_edit_stars = self.state.mlbb.stars;
        self.mlbb_edit_wins = self.state.mlbb.session_wins;
        self.mlbb_edit_losses = self.state.mlbb.session_losses;
        self.mlbb_edit_peak = self.state.mlbb.peak_tier_name.clone();
    }

    fn apply_ws_message(&mut self, msg: WsMessage) {
        match msg {
            WsMessage::TikTokStatus { status, username, room_id, error } => {
                if status == TikTokStatus::Connected || status == TikTokStatus::Disconnected || status == TikTokStatus::Error {
                    self.tiktok_connect_started = None;
                }
                self.state.tiktok_status = status;
                self.state.tiktok_username = username;
                self.state.tiktok_room_id = room_id;
                self.state.tiktok_error = error;
            }
            WsMessage::Likes { total, recent_liker, top_likers, viewer_count, .. } => {
                self.state.like_count = total;
                self.state.recent_liker = recent_liker;
                self.state.top_likers = top_likers;
                self.state.viewer_count = viewer_count;
            }
            WsMessage::Avatar { level, speaking } => {
                self.state.audio.level = level;
                self.state.audio.speaking = speaking;
            }
            WsMessage::Valorant(v) => {
                self.state.valorant = v;
            }
            WsMessage::Mlbb(m) => {
                self.state.mlbb = m;
            }
            WsMessage::EventLog(entry) => {
                if self.state.recent_events.len() >= 100 {
                    self.state.recent_events.pop_back();
                }
                self.state.recent_events.push_front(entry);
            }
            WsMessage::EventsCleared => self.state.recent_events.clear(),
            WsMessage::Chat { user, comment, simulated, timestamp, .. } => {
                if self.chat_feed.len() >= 80 {
                    self.chat_feed.pop_back();
                }
                self.chat_feed.push_front(ChatLine {
                    user,
                    comment,
                    simulated,
                    timestamp,
                });
            }
            WsMessage::Counters(c) => self.state.counters = c,
            WsMessage::SimStatus { running } => self.state.auto_sim_running = running,
            _ => {}
        }
    }

    fn handle_tray_and_close(&mut self, ctx: &egui::Context) {
        if let Some(ref tray) = self.tray {
            for action in tray.poll() {
                match action {
                    TrayAction::Show => {
                        ctx.send_viewport_cmd(ViewportCommand::Visible(true));
                        ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
                        ctx.send_viewport_cmd(ViewportCommand::Focus);
                    }
                    TrayAction::OpenLogs => self.open_logs_folder(),
                    TrayAction::Quit => {
                        self.allow_quit = true;
                        ctx.send_viewport_cmd(ViewportCommand::Close);
                    }
                }
            }
        }

        if self.allow_quit {
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return;
        }

        #[cfg(windows)]
        if ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(ViewportCommand::Visible(false));
        }
    }
}

impl eframe::App for FormingeApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.drain_events();
        self.handle_tray_and_close(ctx);

        if self.last_state_sync.elapsed() >= Duration::from_millis(500) {
            self.tts_status = self.ctx_core.tts_player.status();
            self.last_state_sync = Instant::now();
        }
        if self.active_page == Page::Settings && self.last_logs_refresh.elapsed() >= Duration::from_secs(3) {
            self.refresh_logs_preview();
        }

        if let Some((_, _, until)) = &self.toast {
            if Instant::now() >= *until {
                self.toast = None;
            }
        }

        // Light periodic repaint for live VU meter, TikTok status timer & overlays
        let interval = if self.active_page == Page::Avatar || self.active_page == Page::Canvas {
            Duration::from_millis(50)
        } else {
            Duration::from_millis(200)
        };
        ctx.request_repaint_after(interval);

        // Left Sidebar (Flork Monochrome B&W Studio)
        egui::SidePanel::left("sidebar")
            .resizable(false)
            .exact_width(228.0)
            .frame(
                egui::Frame::NONE
                    .fill(Color32::WHITE)
                    .stroke(Stroke::new(1.5, Color32::BLACK))
                    .inner_margin(egui::Margin::same(12)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if let Some(ref logo) = self.assets.logo {
                        ui.add(
                            egui::Image::new((logo.id(), Vec2::splat(38.0)))
                                .corner_radius(Rounding::same(8)),
                        );
                    }
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("FORMINGE")
                                .font(FontId::proportional(15.0))
                                .strong()
                                .color(Color32::BLACK),
                        );
                        ui.label(
                            RichText::new(format!("OVERLAY v{APP_VERSION}"))
                                .font(FontId::proportional(10.0))
                                .color(Color32::from_gray(90)),
                        );
                    });
                });

                ui.add_space(6.0);
                ui.label(
                    RichText::new("100% PURE RUST • NO WEBVIEW")
                        .font(FontId::proportional(9.5))
                        .strong()
                        .color(Color32::from_gray(75)),
                );
                ui.add_space(8.0);
                ui.separator();
                ui.add_space(6.0);

                let nav_items: &[(Page, &str, &str)] = &[
                    (Page::Dashboard, "Ringkasan", "Dashboard"),
                    (Page::Themes, "Tema Overlay (10)", "Overlay Themes (10)"),
                    (Page::Likes, "Like Counter", "Like Counter"),
                    (Page::Alerts, "Live Alerts", "Live Alerts"),
                    (Page::Avatar, "Reactive Avatar", "Reactive Avatar"),
                    (Page::Valorant, "Valorant Rank", "Valorant Rank"),
                    (Page::Mlbb, "MLBB Rank", "MLBB Rank"),
                    (Page::Canvas, "Canvas Studio", "Canvas Studio"),
                    (Page::Voice, "Suara & Chat", "Voice & Chat"),
                    (Page::Simulator, "Simulator", "Simulator"),
                    (Page::Settings, "Pengaturan", "Settings"),
                ];

                egui::ScrollArea::vertical().show(ui, |ui| {
                    for (page, id_lbl, en_lbl) in nav_items {
                        let active = self.active_page == *page;
                        let fill = if active { Color32::BLACK } else { Color32::WHITE };
                        let fg = if active { Color32::WHITE } else { Color32::BLACK };
                        let lbl = if self.is_en() { *en_lbl } else { *id_lbl };
                        let btn = egui::Button::new(RichText::new(lbl).color(fg).strong().size(13.0))
                            .fill(fill)
                            .stroke(Stroke::new(1.2, if active { Color32::BLACK } else { Color32::from_gray(205) }))
                            .corner_radius(Rounding::same(6))
                            .min_size(Vec2::new(ui.available_width(), 34.0));
                        if ui.add(btn).clicked() {
                            self.active_page = *page;
                        }
                        ui.add_space(4.0);
                    }
                });

                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        let cur_id = self.config.language == forminge_core::config::Language::Id;
                        let id_btn = egui::Button::new(
                            RichText::new("ID")
                                .strong()
                                .color(if cur_id { Color32::WHITE } else { Color32::BLACK }),
                        )
                        .fill(if cur_id { Color32::BLACK } else { Color32::WHITE })
                        .stroke(Stroke::new(1.2_f32, Color32::BLACK))
                        .corner_radius(Rounding::same(5))
                        .min_size(Vec2::new(42.0, 26.0));
                        let en_btn = egui::Button::new(
                            RichText::new("EN")
                                .strong()
                                .color(if !cur_id { Color32::WHITE } else { Color32::BLACK }),
                        )
                        .fill(if !cur_id { Color32::BLACK } else { Color32::WHITE })
                        .stroke(Stroke::new(1.2_f32, Color32::BLACK))
                        .corner_radius(Rounding::same(5))
                        .min_size(Vec2::new(42.0, 26.0));
                        if ui.add(id_btn).clicked() && !cur_id {
                            self.config.language = forminge_core::config::Language::Id;
                            self.save_config();
                        }
                        if ui.add(en_btn).clicked() && cur_id {
                            self.config.language = forminge_core::config::Language::En;
                            self.save_config();
                        }
                    });
                    ui.add_space(6.0);
                    let (dot_color, status_text) = match self.state.tiktok_status {
                        TikTokStatus::Connected => (Color32::from_rgb(22, 163, 74), self.tr("Terhubung", "Connected")),
                        TikTokStatus::Connecting => (Color32::from_rgb(217, 119, 6), self.tr("Menyambung...", "Connecting...")),
                        TikTokStatus::Reconnecting => (Color32::from_rgb(234, 88, 12), self.tr("Menyambung ulang...", "Reconnecting...")),
                        TikTokStatus::Error => (Color32::from_rgb(220, 38, 38), "Error"),
                        TikTokStatus::Disconnected => (Color32::from_gray(145), self.tr("Terputus", "Disconnected")),
                    };
                    egui::Frame::NONE
                        .fill(Color32::from_gray(244))
                        .stroke(Stroke::new(1.0, Color32::BLACK))
                        .corner_radius(Rounding::same(6))
                        .inner_margin(egui::Margin::symmetric(8, 6))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let (rect, _) = ui.allocate_exact_size(Vec2::splat(10.0), egui::Sense::hover());
                                ui.painter().circle_filled(rect.center(), 4.5, dot_color);
                                ui.label(RichText::new(status_text).strong().size(11.5).color(Color32::BLACK));
                            });
                            if let Some(ref u) = self.state.tiktok_username {
                                if self.state.tiktok_status != TikTokStatus::Disconnected {
                                    ui.label(RichText::new(format!("@{u}")).size(10.5).color(Color32::from_gray(75)));
                                }
                            }
                        });
                    ui.add_space(4.0);
                    ui.separator();
                });
            });

        // Main Content Area
        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(Color32::from_gray(246))
                    .inner_margin(egui::Margin::same(18)),
            )
            .show(ctx, |ui| {
                // Toast overlay banner
                if let Some((ref text, is_err, _)) = self.toast {
                    let bg = if is_err { Color32::from_rgb(220, 38, 38) } else { Color32::BLACK };
                    egui::Frame::NONE
                        .fill(bg)
                        .corner_radius(Rounding::same(6))
                        .inner_margin(egui::Margin::symmetric(12, 8))
                        .show(ui, |ui| {
                            ui.label(RichText::new(text).color(Color32::WHITE).strong().size(12.5));
                        });
                    ui.add_space(8.0);
                }

                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| match self.active_page {
                        Page::Dashboard => pages::dashboard::render(self, ui),
                        Page::Themes => pages::themes::render(self, ui),
                        Page::Likes => pages::likes::render(self, ui),
                        Page::Alerts => pages::alerts::render(self, ui),
                        Page::Avatar => pages::avatar::render(self, ui),
                        Page::Valorant => pages::valorant::render(self, ui),
                        Page::Mlbb => pages::mlbb::render(self, ui),
                        Page::Canvas => pages::canvas::render(self, ui),
                        Page::Voice => pages::voice::render(self, ui),
                        Page::Simulator => pages::simulator::render(self, ui),
                        Page::Settings => pages::settings::render(self, ui),
                    });
            });
    }
}

fn apply_flork_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::light();
    visuals.window_fill = Color32::WHITE;
    visuals.panel_fill = Color32::WHITE;
    visuals.extreme_bg_color = Color32::WHITE;
    visuals.faint_bg_color = Color32::from_gray(244);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, Color32::from_gray(215));
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, Color32::BLACK);
    visuals.widgets.inactive.bg_fill = Color32::from_gray(222);
    visuals.widgets.inactive.weak_bg_fill = Color32::WHITE;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.2_f32, Color32::BLACK);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, Color32::BLACK);
    visuals.widgets.hovered.bg_fill = Color32::from_gray(198);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.5_f32, Color32::BLACK);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, Color32::BLACK);
    visuals.widgets.active.bg_fill = Color32::BLACK;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.selection.bg_fill = Color32::BLACK;
    visuals.selection.stroke = Stroke::new(1.0, Color32::WHITE);
    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.button_padding = Vec2::new(10.0, 6.0);
    ctx.set_style(style);
}
