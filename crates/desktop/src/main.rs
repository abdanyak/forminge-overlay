#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod single_instance;
mod slint_state;
mod tray;
mod win_pip;

slint::include_modules!();

use chrono::{DateTime, Utc};
use forminge_core::assets::{validate_and_save_asset, AssetKind};
use forminge_core::config::{AppConfig, CanvasItem, CanvasProfile, CustomGiftRule, Language};
use forminge_core::gifts::{self, GiftCatalog};
use forminge_core::logging::{active_logs_dir, open_folder_in_os, read_recent_logs};
use forminge_core::mlbb::{apply_match_result, display_rank_label, set_manual_rank, set_manual_wl};
use forminge_core::reports::{format_duration_hms, ReportsSummary};
use forminge_core::state::{AlertQueueCommand, AppContext, RuntimeState, TikTokStatus, WsMessage, APP_VERSION};
use forminge_core::tts_player::TtsSpeakJob;
use forminge_core::updater::UpdateCheckResult;
use forminge_core::{default_data_dir, init_context, init_logging, run_server, show_error_dialog, write_crash_report};
use single_instance::SingleInstanceGuard;
use slint::{Color, ComponentHandle, Image, Model, ModelRc, SharedString, Timer, TimerMode, VecModel};
use slint_state::{
    apply_palette_to_config, decode_slint_image, find_theme_meta, load_app_icon_rgba,
    load_asset_slint_image, load_mlbb_slint_image, load_valorant_slint_image, parse_hex_color,
    with_opacity, DIVISIONS, FONTS, LANG_KEYS, LAYOUTS, REGIONS, THEMES_META, THEME_IDS,
    VAL_TIERS, VOICE_KEYS,
};
use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant};
use tokio::runtime::Runtime;
use tray::{DesktopTray, TrayAction};

const DEFAULT_IDLE_BYTES: &[u8] = include_bytes!("../ui/images/avatar-idle.png");
const DEFAULT_TALK_BYTES: &[u8] = include_bytes!("../ui/images/avatar-talking.png");

struct ChatEntry {
    user: String,
    comment: String,
    simulated: bool,
    timestamp: DateTime<Utc>,
}

enum UiEvent {
    GiftsRefreshed(Result<GiftCatalog, String>),
    MlbbSynced(forminge_core::mlbb::MlbbState),
    MlbbOtpSent(Result<String, String>),
    MlbbAuthDone(Result<forminge_core::mlbb::MlbbState, String>),
    MusicCoverLoaded { url: String, bytes: Vec<u8> },
    MusicSearchLoaded(Result<Vec<forminge_core::music_resolver::ResolvedTrack>, String>),
    MusicActionResult(Result<String, String>),
    YtdlpDownloaded(Result<PathBuf, String>),
    UpdateChecked(UpdateCheckResult),
    UpdateDownloaded(Result<PathBuf, String>),
}

const SIM_ROLE_KEYS: &[&str] = &["everyone", "follower", "friend", "subscriber", "moderator", "top_gifter", "host"];
const EVENT_FILTERS: &[&str] = &["all", "like", "follow", "gift", "share", "join", "chat", "music"];

struct AppStore {
    rt: Runtime,
    ctx_core: AppContext,
    data_dir: PathBuf,
    config: AppConfig,
    state: RuntimeState,
    reports: ReportsSummary,
    gifters: forminge_core::gifters::GiftersSnapshot,
    ws_rx: tokio::sync::broadcast::Receiver<WsMessage>,
    ui_tx: tokio::sync::mpsc::UnboundedSender<UiEvent>,
    ui_rx: tokio::sync::mpsc::UnboundedReceiver<UiEvent>,
    toast_until: Option<Instant>,
    tiktok_connect_started: Option<Instant>,
    gift_catalog: GiftCatalog,
    filtered_gift_names: Vec<String>,
    mic_devices: Vec<String>,
    output_devices: Vec<String>,
    chat_feed: VecDeque<ChatEntry>,
    update_result: Option<UpdateCheckResult>,
    badge_cache: HashMap<u32, Image>,
    val_badge_cache: HashMap<u32, Image>,
    music_cover_url: String,
    music_cover_loading: String,
    music_cover_img: Image,
    last_music_queue_sig: u64,
    last_tts_sig: String,
    last_avatar_speaking: bool,
    last_avatar_level: f32,
    custom_avatar_cache: HashMap<String, Image>,
    default_idle_img: Image,
    default_talk_img: Image,
    clipboard: Option<arboard::Clipboard>,
    tray: Option<DesktopTray>,
    pip_win: Option<PipLogWindow>,
    allow_quit: bool,
    snap_x: Option<f32>,
    snap_y: Option<f32>,
}

impl AppStore {
    fn is_en(&self) -> bool {
        self.config.language == Language::En
    }

    fn tr<'a>(&self, id_txt: &'a str, en_txt: &'a str) -> &'a str {
        if self.is_en() { en_txt } else { id_txt }
    }

    fn mlbb_badge(&mut self, tier_id: u32) -> Image {
        if let Some(im) = self.badge_cache.get(&tier_id) {
            return im.clone();
        }
        self.badge_cache.clear();
        let im = load_mlbb_slint_image(tier_id);
        self.badge_cache.insert(tier_id, im.clone());
        im
    }

    fn val_badge(&mut self, tier_id: u32) -> Image {
        if let Some(im) = self.val_badge_cache.get(&tier_id) {
            return im.clone();
        }
        self.val_badge_cache.clear();
        let im = load_valorant_slint_image(tier_id);
        self.val_badge_cache.insert(tier_id, im.clone());
        im
    }

    fn avatar_image(&mut self, speaking: bool) -> Image {
        let pick = if speaking {
            self.config.avatar.talking_image.clone().or_else(|| self.config.avatar.idle_image.clone())
        } else {
            self.config.avatar.idle_image.clone()
        };
        if let Some(fname) = pick {
            if let Some(im) = self.custom_avatar_cache.get(&fname) {
                return im.clone();
            }
            if let Some(im) = load_asset_slint_image(&self.data_dir, &fname) {
                self.custom_avatar_cache.insert(fname, im.clone());
                return im;
            }
        }
        if speaking {
            self.default_talk_img.clone()
        } else {
            self.default_idle_img.clone()
        }
    }

    fn notify(&mut self, win: &AppWindow, text: impl Into<String>, is_err: bool) {
        let b = win.global::<Bridge>();
        b.set_toast_text(SharedString::from(text.into()));
        b.set_toast_is_error(is_err);
        b.set_toast_visible(true);
        self.toast_until = Some(Instant::now() + Duration::from_secs(4));
    }

    fn save_config(&mut self, win: &AppWindow, show_toast: bool) {
        self.config.sanitized();
        let next = self.config.clone();
        let c = self.ctx_core.clone();
        self.rt.spawn(async move {
            let (prev_mic, prev_music_en, prev_music_url) = {
                let r = c.config.read().await;
                (r.avatar.mic_device.clone(), r.music.enabled, r.music.aeri_ws_url.clone())
            };
            let mic_changed = prev_mic != next.avatar.mic_device;
            let music_changed = prev_music_en != next.music.enabled || prev_music_url != next.music.aeri_ws_url;
            if let Err(e) = next.save_to_dir(&c.data_dir) {
                tracing::error!("Failed saving config: {e}");
                return;
            }
            let pub_json = next.to_public_overlay_json();
            let new_goal = next.likes.goal;
            {
                let mut w = c.config.write().await;
                *w = next;
            }
            c.broadcast(WsMessage::ConfigUpdated(pub_json));
            let (total, recent_liker, viewers, top_likers) = {
                let s = c.state.read().await;
                (s.like_count, s.recent_liker.clone(), s.viewer_count, s.top_likers.clone())
            };
            c.broadcast(WsMessage::Likes { total, delta: 0, goal: new_goal, recent_liker, top_likers, viewer_count: viewers });
            if mic_changed {
                let v = *c.audio_reload_tx.borrow();
                let _ = c.audio_reload_tx.send(v.wrapping_add(1));
            }
            if music_changed {
                let v = *c.aeri_reload_tx.borrow();
                let _ = c.aeri_reload_tx.send(v.wrapping_add(1));
            }
        });
        if show_toast {
            self.notify(win, self.tr("Pengaturan disimpan!", "Settings saved!").to_string(), false);
        }
        self.sync_all_to_ui(win);
    }

    /// Lightweight update for live TikTok status/likes/counters/Valorant without rebuilding static theme cards or device models.
    fn sync_stats_to_ui(&mut self, win: &AppWindow) {
        let b = win.global::<Bridge>();
        let en = self.is_en();
        let (sk, sl) = match self.state.tiktok_status {
            TikTokStatus::Connected => ("connected", if en { "CONNECTED" } else { "TERHUBUNG" }),
            TikTokStatus::Connecting => ("connecting", if en { "CONNECTING..." } else { "MENGHUBUNGKAN..." }),
            TikTokStatus::Reconnecting => ("reconnecting", if en { "RECONNECTING..." } else { "MENYAMBUNG ULANG..." }),
            TikTokStatus::Error => ("error", "ERROR"),
            TikTokStatus::Disconnected => ("disconnected", if en { "DISCONNECTED" } else { "TERPUTUS" }),
        };
        b.set_tiktok_status_key(SharedString::from(sk));
        b.set_tiktok_status_label(SharedString::from(sl));
        b.set_tiktok_active_user(SharedString::from(self.state.tiktok_username.clone().unwrap_or_default()));
        b.set_tiktok_room_id(SharedString::from(self.state.tiktok_room_id.clone().unwrap_or_default()));
        b.set_tiktok_error(SharedString::from(self.state.tiktok_error.clone().unwrap_or_default()));
        b.set_tiktok_elapsed(SharedString::from(
            self.tiktok_connect_started.map(|t| format!("{}s", t.elapsed().as_secs())).unwrap_or_default(),
        ));

        b.set_stat_likes(SharedString::from(self.state.like_count.to_string()));
        b.set_stat_viewers(SharedString::from(self.state.viewer_count.to_string()));
        b.set_stat_joins(SharedString::from(self.state.counters.joins.to_string()));
        b.set_stat_follows(SharedString::from(self.state.counters.follows.to_string()));
        b.set_stat_shares(SharedString::from(self.state.counters.shares.to_string()));
        b.set_stat_gifts(SharedString::from(format!("{} ({} coin)", self.state.counters.gifts, self.state.counters.diamonds)));
        b.set_likes_progress((self.state.like_count as f32 / self.config.likes.goal.max(1) as f32).clamp(0.0, 1.0));
        self.sync_top_likers(win);
        self.sync_goals_to_ui(win);

        b.set_val_tier_name(SharedString::from(self.state.valorant.tier_name.clone()));
        b.set_val_rr(self.state.valorant.rr);
        b.set_val_wins(SharedString::from(self.state.valorant.session_wins.to_string()));
        b.set_val_losses(SharedString::from(self.state.valorant.session_losses.to_string()));
        b.set_val_net_rr(SharedString::from(format!("{:+}", self.state.valorant.session_rr_delta)));
        b.set_val_peak(SharedString::from(self.state.valorant.peak_tier_name.clone()));
        b.set_val_error(SharedString::from(self.state.valorant.last_error.clone().unwrap_or_default()));
    }

    fn sync_goals_to_ui(&self, win: &AppWindow) {
        let b = win.global::<Bridge>();
        let tid = self.config.themes.global.as_str();
        let tm = find_theme_meta(tid);
        let port = self.config.server_port;
        b.set_goal_theme_id(SharedString::from(tid));
        if tm.transparent {
            b.set_goal_theme_card_bg(Color::from_argb_u8(0, 0, 0, 0));
            b.set_goal_theme_border(Color::from_argb_u8(0, 0, 0, 0));
            b.set_goal_theme_count(Color::from_rgb_u8(17, 17, 17));
            b.set_goal_theme_track(Color::from_argb_u8(120, 0, 0, 0));
            b.set_goal_theme_accent(Color::from_rgb_u8(245, 158, 11));
            b.set_goal_theme_radius(0.0);
        } else {
            let bg = parse_hex_color(tm.bg, Color::from_rgb_u8(255, 255, 255));
            let brd = parse_hex_color(tm.border, Color::from_rgb_u8(17, 17, 17));
            let txt = parse_hex_color(tm.text, Color::from_rgb_u8(17, 17, 17));
            let acc = parse_hex_color(tm.accent, Color::from_rgb_u8(17, 17, 17));
            let dark_bg = (bg.red() as u32 * 299 + bg.green() as u32 * 587 + bg.blue() as u32 * 114) / 1000 < 128;
            let track = if dark_bg {
                Color::from_rgb_u8(15, 23, 42)
            } else {
                Color::from_rgb_u8(228, 228, 231)
            };
            b.set_goal_theme_card_bg(bg);
            b.set_goal_theme_border(brd);
            b.set_goal_theme_count(Color::from_argb_u8(210, txt.red(), txt.green(), txt.blue()));
            b.set_goal_theme_track(track);
            b.set_goal_theme_accent(acc);
            b.set_goal_theme_radius((tm.radius as f32).min(20.0));
        }

        let g = &self.config.goals;
        let defs: [(&str, &str, &forminge_core::config::GoalItemConfig, u64); 5] = [
            ("followers", "New Followers", &g.followers, self.state.counters.follows),
            ("shares", "Shares", &g.shares, self.state.counters.shares),
            ("subscribers", "New Subscribers", &g.subscribers, self.state.counters.subscribes),
            ("coins", "Coins", &g.coins, self.state.counters.diamonds),
            ("viewers", "Viewer Count", &g.viewers, self.state.viewer_count),
        ];
        let mut cards = Vec::with_capacity(5);
        for (key, label, item, current) in defs {
            let target = item.target.max(1);
            let ratio = (current as f32 / target as f32).clamp(0.0, 1.0);
            let pct = ((current as f64 / target as f64) * 100.0).floor().clamp(0.0, 100.0) as u32;
            cards.push(GoalCardData {
                key: SharedString::from(key),
                label: SharedString::from(label),
                title: SharedString::from(item.title.clone()),
                count_text: SharedString::from(format!("{} / {} {}", current, target, item.unit)),
                pct_text: SharedString::from(format!("{}%", pct)),
                ratio,
                accent: parse_hex_color(&item.accent_color, Color::from_rgb_u8(14, 165, 233)),
                show_pct: item.show_percent,
                bar_h: item.bar_height as i32,
                url: SharedString::from(format!("http://127.0.0.1:{port}/overlay/goals/{key}")),
                use_theme: item.use_theme_color,
                enabled: item.enabled,
            });
        }
        b.set_goal_cards(ModelRc::new(VecModel::from(cards)));
        b.set_goal_en_followers(g.followers.enabled);
        b.set_goal_en_shares(g.shares.enabled);
        b.set_goal_en_subscribers(g.subscribers.enabled);
        b.set_goal_en_coins(g.coins.enabled);
        b.set_goal_en_viewers(g.viewers.enabled);
    }

    fn sync_all_to_ui(&mut self, win: &AppWindow) {
        let b = win.global::<Bridge>();
        let en = self.is_en();
        b.set_is_en(en);
        b.set_app_version(SharedString::from(APP_VERSION));
        b.set_server_port(SharedString::from(self.config.server_port.to_string()));
        b.set_github_repo(SharedString::from(self.config.updater.github_repo.clone()));
        b.set_auto_check_updates(self.config.updater.auto_check);
        b.set_logs_dir_path(SharedString::from(active_logs_dir(&self.data_dir).display().to_string()));

        self.sync_stats_to_ui(win);
        self.sync_reports_to_ui(win);
        self.sync_pip_state_to_ui(win);

        // OBS URLs
        let port = self.config.server_port;
        let urls = vec![
            ObsUrlData { label: SharedString::from(if en { "All Overlays (Canvas)" } else { "Semua Overlay (Canvas)" }), url: SharedString::from(format!("http://127.0.0.1:{port}/overlay/all")) },
            ObsUrlData { label: SharedString::from("Like Counter"), url: SharedString::from(format!("http://127.0.0.1:{port}/overlay/likes")) },
            ObsUrlData { label: SharedString::from("Goals (5-in-1)"), url: SharedString::from(format!("http://127.0.0.1:{port}/overlay/goals")) },
            ObsUrlData { label: SharedString::from("Live Alerts"), url: SharedString::from(format!("http://127.0.0.1:{port}/overlay/alerts")) },
            ObsUrlData { label: SharedString::from("Reactive Avatar"), url: SharedString::from(format!("http://127.0.0.1:{port}/overlay/avatar")) },
            ObsUrlData { label: SharedString::from("Valorant Rank"), url: SharedString::from(format!("http://127.0.0.1:{port}/overlay/valorant")) },
            ObsUrlData { label: SharedString::from("MLBB Rank"), url: SharedString::from(format!("http://127.0.0.1:{port}/overlay/mlbb")) },
            ObsUrlData { label: SharedString::from(if en { "Music & Request" } else { "Musik & Request" }), url: SharedString::from(format!("http://127.0.0.1:{port}/overlay/music")) },
            ObsUrlData { label: SharedString::from("Record Gifter"), url: SharedString::from(format!("http://127.0.0.1:{port}/overlay/gifters")) },
        ];
        b.set_obs_urls(ModelRc::new(VecModel::from(urls)));

        // Theme cards & overrides
        let tcards: Vec<ThemeCardData> = THEMES_META.iter().map(|t| ThemeCardData {
            id: SharedString::from(t.id),
            name: SharedString::from(if en { t.name_en } else { t.name_id }),
            tag: SharedString::from(if en { t.tag_en } else { t.tag_id }),
            desc: SharedString::from(if en { t.desc_en } else { t.desc_id }),
            bg: parse_hex_color(t.bg, Color::from_rgb_u8(255, 255, 255)),
            text_col: parse_hex_color(t.text, Color::from_rgb_u8(17, 17, 17)),
            accent: parse_hex_color(t.accent, Color::from_rgb_u8(17, 17, 17)),
            accent2: parse_hex_color(t.accent2, Color::from_rgb_u8(63, 63, 70)),
            border_col: parse_hex_color(t.border, Color::from_rgb_u8(17, 17, 17)),
            radius: t.radius as f32,
            is_transparent: t.transparent,
            is_active: self.config.themes.global == t.id,
            style_kind: t.style_kind,
        }).collect();
        b.set_theme_cards(ModelRc::new(VecModel::from(tcards)));

        let mut ov_names = vec![SharedString::from(if en { "Follow Global" } else { "Ikut Global" })];
        for t in THEMES_META {
            ov_names.push(SharedString::from(if en { t.name_en } else { t.name_id }));
        }
        b.set_theme_override_names(ModelRc::new(VecModel::from(ov_names)));
        let ov_idx = |v: &str| -> i32 {
            THEME_IDS.iter().position(|id| *id == v).map(|i| i as i32 + 1).unwrap_or(0)
        };
        b.set_ov_likes_idx(ov_idx(&self.config.themes.likes));
        b.set_ov_alerts_idx(ov_idx(&self.config.themes.alerts));
        b.set_ov_avatar_idx(ov_idx(&self.config.themes.avatar));
        b.set_ov_valorant_idx(ov_idx(&self.config.themes.valorant));
        b.set_ov_mlbb_idx(ov_idx(&self.config.themes.mlbb));
        b.set_ov_music_idx(ov_idx(&self.config.themes.music));
        b.set_ov_gifters_idx(ov_idx(&self.config.themes.gifters));

        // Logs & Gifters
        self.sync_logs_model(win);
        self.sync_top_likers(win);
        self.sync_gifters_to_ui(win, true);
        self.sync_alert_rules(win);
        self.sync_custom_gifts(win);
        self.sync_gift_dropdown(win);
        self.sync_chat_feed(win);

        // Likes preview & config
        let lt = find_theme_meta(if self.config.themes.likes == "inherit" { &self.config.themes.global } else { &self.config.themes.likes });
        b.set_likes_title(SharedString::from(self.config.likes.title.clone()));
        b.set_likes_goal(SharedString::from(self.config.likes.goal.to_string()));
        b.set_likes_top_n(self.config.likes.top_likers_count as i32);
        b.set_likes_show_bar(self.config.likes.show_goal_bar);
        b.set_likes_show_viewers(self.config.likes.show_viewer_count);
        b.set_likes_show_recent(self.config.likes.show_recent_liker);
        b.set_likes_show_top(self.config.likes.show_top_likers);
        b.set_likes_particles(self.config.likes.heart_particles);
        b.set_likes_accent(SharedString::from(self.config.likes.accent_color.clone()));
        b.set_likes_bg(SharedString::from(self.config.likes.bg_color.clone()));
        b.set_likes_text(SharedString::from(self.config.likes.text_color.clone()));
        b.set_likes_opacity(self.config.likes.bg_opacity);
        b.set_likes_font_size(self.config.likes.font_size as i32);
        b.set_likes_radius(self.config.likes.border_radius as i32);
        b.set_likes_progress((self.state.like_count as f32 / self.config.likes.goal.max(1) as f32).clamp(0.0, 1.0));
        b.set_likes_preview_transparent(lt.transparent);
        b.set_likes_preview_bg(with_opacity(parse_hex_color(&self.config.likes.bg_color, Color::from_rgb_u8(255, 255, 255)), self.config.likes.bg_opacity));
        b.set_likes_preview_accent(parse_hex_color(&self.config.likes.accent_color, Color::from_rgb_u8(9, 9, 11)));
        b.set_likes_preview_text(parse_hex_color(&self.config.likes.text_color, Color::from_rgb_u8(9, 9, 11)));

        // Alerts general
        b.set_alerts_enabled(self.config.alerts.enabled);
        b.set_alerts_show_avatar(self.config.alerts.show_avatar);
        b.set_alerts_delay_ms(SharedString::from(self.config.alerts.delay_between_ms.to_string()));
        b.set_alerts_font_size(self.config.alerts.font_size as i32);
        b.set_alerts_opacity(self.config.alerts.bg_opacity);
        b.set_alerts_radius(self.config.alerts.border_radius as i32);
        b.set_alerts_bg(SharedString::from(self.config.alerts.bg_color.clone()));
        b.set_alerts_text(SharedString::from(self.config.alerts.text_color.clone()));
        b.set_gift_catalog_meta(SharedString::from(format!("{} gift ({})", self.gift_catalog.gifts.len(), self.gift_catalog.source)));

        // Avatar
        b.set_avatar_speaking(self.state.audio.speaking);
        b.set_avatar_level(self.state.audio.level);
        b.set_avatar_preview_img(self.avatar_image(self.state.audio.speaking));
        b.set_avatar_threshold(self.config.avatar.threshold);
        b.set_avatar_gain(self.config.avatar.gain);
        b.set_avatar_smoothing(self.config.avatar.smoothing);
        b.set_avatar_bounce_px(self.config.avatar.bounce_px as i32);
        b.set_avatar_bounce_enabled(self.config.avatar.bounce_enabled);
        b.set_avatar_glow_enabled(self.config.avatar.glow_enabled);
        b.set_avatar_dim_idle(self.config.avatar.dim_when_idle);
        b.set_avatar_flip_x(self.config.avatar.flip_x);
        b.set_avatar_show_name(self.config.avatar.show_name_tag);
        b.set_avatar_name_tag(SharedString::from(self.config.avatar.name_tag.clone()));
        self.sync_device_models(win);

        // Valorant
        let val_tid = self.state.valorant.tier_id;
        let val_img = self.val_badge(val_tid);
        b.set_val_badge_img(val_img);
        b.set_val_tier_name(SharedString::from(self.state.valorant.tier_name.clone()));
        b.set_val_rr(self.state.valorant.rr);
        b.set_val_wins(SharedString::from(self.state.valorant.session_wins.to_string()));
        b.set_val_losses(SharedString::from(self.state.valorant.session_losses.to_string()));
        b.set_val_net_rr(SharedString::from(format!("{:+}", self.state.valorant.session_rr_delta)));
        b.set_val_peak(SharedString::from(self.state.valorant.peak_tier_name.clone()));
        b.set_val_error(SharedString::from(self.state.valorant.last_error.clone().unwrap_or_default()));
        b.set_val_riot_name(SharedString::from(self.config.valorant.riot_name.clone()));
        b.set_val_riot_tag(SharedString::from(self.config.valorant.riot_tag.clone()));
        b.set_val_region_idx(REGIONS.iter().position(|r| *r == self.config.valorant.region).unwrap_or(0) as i32);
        b.set_val_api_key(SharedString::from(self.config.valorant.api_key.clone()));
        b.set_val_auto_poll(self.config.valorant.auto_poll);
        b.set_val_accent(SharedString::from(self.config.valorant.accent_color.clone()));
        b.set_val_bg(SharedString::from(self.config.valorant.bg_color.clone()));
        b.set_val_text(SharedString::from(self.config.valorant.text_color.clone()));
        b.set_val_opacity(self.config.valorant.bg_opacity);

        // MLBB
        self.sync_mlbb_to_ui(win, true);

        // Music (Aeri)
        self.sync_music_to_ui(win, true);

        // Canvas
        self.sync_canvas_to_ui(win);

        // Voice
        b.set_tts_alert_enabled(self.config.tts.alert_tts_enabled);
        b.set_tts_alert_private(self.config.tts.alert_tts_private);
        b.set_tts_alert_lang_idx(LANG_KEYS.iter().position(|l| *l == self.config.tts.alert_tts_lang).unwrap_or(0) as i32);
        b.set_tts_alert_voice_idx(VOICE_KEYS.iter().position(|v| *v == self.config.tts.alert_tts_voice).unwrap_or(0) as i32);
        b.set_tts_alert_vol(self.config.tts.alert_tts_volume);
        b.set_tts_alert_rate(self.config.tts.alert_tts_rate);
        b.set_tts_comment_enabled(self.config.tts.comment_tts_enabled);
        b.set_tts_comment_ignore_cmd(self.config.tts.comment_tts_ignore_commands);
        b.set_tts_comment_lang_idx(LANG_KEYS.iter().position(|l| *l == self.config.tts.comment_tts_lang).unwrap_or(0) as i32);
        b.set_tts_comment_voice_idx(VOICE_KEYS.iter().position(|v| *v == self.config.tts.comment_tts_voice).unwrap_or(0) as i32);
        b.set_tts_comment_vol(self.config.tts.comment_tts_volume);
        b.set_tts_comment_rate(self.config.tts.comment_tts_rate);
        b.set_tts_comment_template(SharedString::from(self.config.tts.comment_tts_template.clone()));
        b.set_tts_comment_min_len(SharedString::from(self.config.tts.comment_tts_min_len.to_string()));
        b.set_tts_comment_cooldown(SharedString::from(self.config.tts.comment_tts_cooldown_ms.to_string()));

        b.set_sim_auto_running(self.state.auto_sim_running);
    }

    fn sync_mlbb_to_ui(&mut self, win: &AppWindow, sync_editors: bool) {
        let b = win.global::<Bridge>();
        let tier_id = self.state.mlbb.tier_id;
        let badge = self.mlbb_badge(tier_id);
        let m = &self.state.mlbb;
        let mc = &self.config.mlbb;
        let mt = find_theme_meta(if self.config.themes.mlbb == "inherit" { &self.config.themes.global } else { &self.config.themes.mlbb });
        b.set_mlbb_badge_img(badge);
        b.set_mlbb_tier_id(m.tier_id as i32);
        let max_s = forminge_core::mlbb::max_stars_for_tier(m.tier_id);
        let is_mythic = max_s.is_none();
        b.set_mlbb_is_mythic(is_mythic);
        if let Some(cap) = max_s {
            let filled = m.stars.clamp(0, cap) as usize;
            let empty = (cap as usize).saturating_sub(filled);
            b.set_mlbb_max_stars(cap);
            b.set_mlbb_star_pips(SharedString::from(format!("{}{}", "★".repeat(filled), "☆".repeat(empty))));
        } else {
            b.set_mlbb_max_stars(0);
            b.set_mlbb_star_pips(SharedString::from(""));
        }
        b.set_mlbb_rank_label(SharedString::from(display_rank_label(m)));
        b.set_mlbb_stars(m.stars);
        b.set_mlbb_target_stars(mc.target_stars.max(1));
        b.set_mlbb_star_progress((m.stars.max(0) as f32 / mc.target_stars.max(1) as f32).clamp(0.0, 1.0));
        b.set_mlbb_wins(m.session_wins as i32);
        b.set_mlbb_losses(m.session_losses as i32);
        b.set_mlbb_net_stars(SharedString::from(format!("{:+}", m.session_star_delta)));
        b.set_mlbb_peak(SharedString::from(m.peak_tier_name.clone()));
        b.set_mlbb_auth_logged_in(m.auth_logged_in || !mc.auth_jwt.trim().is_empty());
        if let Some(ref msg) = m.sync_message {
            b.set_mlbb_sync_note(SharedString::from(msg.clone()));
        }

        let is_trans = mt.transparent;
        b.set_mlbb_preview_transparent(is_trans);
        let bg_def = parse_hex_color(mt.bg, Color::from_rgb_u8(255, 255, 255));
        let ac_def = parse_hex_color(mt.accent, Color::from_rgb_u8(17, 17, 17));
        let tx_def = parse_hex_color(mt.text, Color::from_rgb_u8(17, 17, 17));
        b.set_mlbb_preview_bg(with_opacity(parse_hex_color(&mc.bg_color, bg_def), mc.bg_opacity));
        b.set_mlbb_preview_accent(parse_hex_color(&mc.accent_color, ac_def));
        b.set_mlbb_preview_text(parse_hex_color(&mc.text_color, tx_def));

        if sync_editors {
            b.set_mlbb_nickname(SharedString::from(mc.nickname.clone()));
            b.set_mlbb_role_id(SharedString::from(mc.role_id.clone()));
            b.set_mlbb_server_id(SharedString::from(mc.server_id.clone()));
            b.set_mlbb_sync_url(SharedString::from(mc.sync_url.clone()));
            b.set_mlbb_edit_tier_idx(m.tier_id as i32);
            b.set_mlbb_edit_div_idx(DIVISIONS.iter().position(|d| *d == m.division).unwrap_or(2) as i32);
            b.set_mlbb_edit_stars(SharedString::from(m.stars.to_string()));
            b.set_mlbb_edit_target(SharedString::from(mc.target_stars.to_string()));
            b.set_mlbb_edit_wins(SharedString::from(m.session_wins.to_string()));
            b.set_mlbb_edit_losses(SharedString::from(m.session_losses.to_string()));
            b.set_mlbb_edit_peak(SharedString::from(m.peak_tier_name.clone()));
            b.set_mlbb_font_idx(FONTS.iter().position(|f| *f == mc.font_family).unwrap_or(0) as i32);
            b.set_mlbb_layout_idx(LAYOUTS.iter().position(|l| *l == mc.layout).unwrap_or(0) as i32);
            b.set_mlbb_scale(mc.scale);
            b.set_mlbb_font_size(mc.font_size as i32);
            b.set_mlbb_radius(mc.border_radius as i32);
            b.set_mlbb_opacity(mc.bg_opacity);
            b.set_mlbb_accent(SharedString::from(mc.accent_color.clone()));
            b.set_mlbb_bg(SharedString::from(mc.bg_color.clone()));
            b.set_mlbb_text(SharedString::from(mc.text_color.clone()));
            b.set_mlbb_show_icon(mc.show_rank_icon);
            b.set_mlbb_show_stars(mc.show_stars);
            b.set_mlbb_show_target(mc.show_star_target);
            b.set_mlbb_show_bar(mc.show_star_bar);
            b.set_mlbb_show_wl(mc.show_wl);
            b.set_mlbb_show_net(mc.show_net_stars);
            b.set_mlbb_show_peak(mc.show_peak);
            b.set_mlbb_show_nick(mc.show_nickname);
            b.set_mlbb_in_canvas(self.config.canvas.mlbb.visible);
        }
    }

    fn sync_music_to_ui(&mut self, win: &AppWindow, sync_editors: bool) {
        let b = win.global::<Bridge>();
        let en = self.is_en();
        let m = &self.state.music;
        let mc = &self.config.music;

        let (sk, sl) = match m.aeri_status.as_str() {
            "connected" => ("connected", if en { "CONNECTED" } else { "TERHUBUNG" }),
            "connecting" => ("connecting", if en { "CONNECTING..." } else { "MENGHUBUNGKAN..." }),
            "error" => ("error", if en { "OFFLINE" } else { "TERPUTUS" }),
            _ => ("disabled", if en { "DISABLED" } else { "NONAKTIF" }),
        };
        b.set_music_status_key(SharedString::from(sk));
        b.set_music_status_label(SharedString::from(sl));
        b.set_music_error(SharedString::from(m.aeri_error.clone().unwrap_or_default()));
        b.set_music_feedback(SharedString::from(m.last_feedback.clone().unwrap_or_default()));
        b.set_music_feedback_err(m.last_feedback_err);
        b.set_music_playing(m.playing);
        b.set_music_player_source(SharedString::from(m.player_source.clone()));
        b.set_music_ytdlp_available(m.ytdlp_available);
        b.set_music_ytdlp_status(SharedString::from(m.ytdlp_status.clone()));
        b.set_music_top_gifter(SharedString::from(m.top_gifter_name.clone().unwrap_or_default()));
        b.set_music_total_requests(SharedString::from(m.total_requests.to_string()));
        b.set_music_req_count(SharedString::from(m.request_queue.len().to_string()));
        b.set_music_pl_count(SharedString::from(m.playlist_queue.len().to_string()));

        let fmt_mmss = |secs: u64| -> String {
            format!("{}:{:02}", secs / 60, secs % 60)
        };
        b.set_music_time_pos(SharedString::from(fmt_mmss(m.position_secs)));
        b.set_music_time_dur(SharedString::from(fmt_mmss(m.duration_secs)));
        let prog = if m.duration_secs > 0 {
            (m.position_secs as f32 / m.duration_secs as f32).clamp(0.0, 1.0)
        } else {
            0.0
        };
        b.set_music_progress(prog);

        if let Some(ref cur) = m.current {
            b.set_music_cur_title(SharedString::from(if cur.title.is_empty() { cur.id.clone() } else { cur.title.clone() }));
            b.set_music_cur_artist(SharedString::from(if cur.artist.is_empty() { "YouTube".to_string() } else { cur.artist.clone() }));
            let req = cur.requested_by.as_deref().map(|u| {
                let role = cur.requester_role.as_deref().unwrap_or("");
                let prefix = if cur.boosted { "⚡ @" } else { "@" };
                if role.is_empty() { format!("{prefix}{u}") } else { format!("{prefix}{u} · {role}") }
            }).unwrap_or_default();
            b.set_music_cur_requester(SharedString::from(req));

            let url = cur.cover_url.clone().unwrap_or_default();
            if url.is_empty() {
                self.music_cover_url.clear();
                self.music_cover_loading.clear();
                b.set_music_has_cover(false);
            } else if url != self.music_cover_url && url != self.music_cover_loading {
                self.music_cover_loading = url.clone();
                let client = self.ctx_core.http_client.clone();
                let tx = self.ui_tx.clone();
                let req_url = url.clone();
                self.rt.spawn(async move {
                    if let Ok(resp) = client.get(&req_url).timeout(Duration::from_secs(5)).send().await {
                        if resp.status().is_success() {
                            if let Ok(bytes) = resp.bytes().await {
                                if bytes.len() <= 2 * 1024 * 1024 {
                                    let _ = tx.send(UiEvent::MusicCoverLoaded {
                                        url: req_url,
                                        bytes: bytes.to_vec(),
                                    });
                                }
                            }
                        }
                    }
                });
            }
        } else {
            b.set_music_cur_title(SharedString::from(if en { "Nothing playing" } else { "Belum ada lagu diputar" }));
            b.set_music_cur_artist(SharedString::from(if en {
                "Search title / artist / link or open Aeri"
            } else {
                "Cari judul / artis / link atau buka Aeri asli"
            }));
            b.set_music_cur_requester(SharedString::from(""));
            if !self.music_cover_url.is_empty() {
                self.music_cover_url.clear();
                b.set_music_has_cover(false);
            }
        }

        // Only rebuild dual queue VecModels when contents actually change (CPU optimization!)
        use std::hash::{Hash, Hasher};
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        m.request_queue.len().hash(&mut hasher);
        m.playlist_queue.len().hash(&mut hasher);
        for q in &m.request_queue {
            q.id.hash(&mut hasher); q.index.hash(&mut hasher); q.title.hash(&mut hasher);
            q.requested_by.hash(&mut hasher); q.boosted.hash(&mut hasher);
        }
        for q in &m.playlist_queue {
            q.id.hash(&mut hasher); q.index.hash(&mut hasher); q.title.hash(&mut hasher);
        }
        let sig = hasher.finish();
        if sig != self.last_music_queue_sig {
            self.last_music_queue_sig = sig;
            let map_row = |(i, q): (usize, &forminge_core::music::MusicTrack)| MusicQueueItemData {
                pos: (i + 1) as i32,
                queue_index: q.index.unwrap_or(i) as i32,
                id: SharedString::from(q.id.clone()),
                title: SharedString::from(if q.title.is_empty() { q.id.clone() } else { q.title.clone() }),
                artist: SharedString::from(q.artist.clone()),
                duration: SharedString::from(if q.duration_secs > 0 { fmt_mmss(q.duration_secs) } else { "--:--".to_string() }),
                requested_by: SharedString::from(q.requested_by.clone().unwrap_or_default()),
                is_request: q.is_request,
                boosted: q.boosted,
            };
            let req_rows: Vec<MusicQueueItemData> = m.request_queue.iter().enumerate().take(60).map(map_row).collect();
            let pl_rows: Vec<MusicQueueItemData> = m.playlist_queue.iter().enumerate().take(60).map(map_row).collect();
            b.set_music_request_queue(ModelRc::new(VecModel::from(req_rows)));
            b.set_music_playlist_queue(ModelRc::new(VecModel::from(pl_rows)));
        }

        if sync_editors {
            b.set_music_enabled(mc.enabled);
            b.set_music_builtin_enabled(mc.builtin_player_enabled);
            b.set_music_requests_enabled(mc.requests_enabled);
            b.set_music_aeri_url(SharedString::from(mc.aeri_ws_url.clone()));
            b.set_music_volume(mc.builtin_volume);
            b.set_music_req_prefix(SharedString::from(mc.req_prefix.clone()));
            b.set_music_skip_prefix(SharedString::from(mc.skip_prefix.clone()));
            b.set_music_remove_prefix(SharedString::from(mc.remove_prefix.clone()));
            b.set_music_up_prefix(SharedString::from(mc.up_prefix.clone()));
            b.set_music_allow_everyone(mc.allow_everyone);
            b.set_music_allow_follower(mc.allow_follower);
            b.set_music_allow_friend(mc.allow_friend);
            b.set_music_allow_subscriber(mc.allow_subscriber);
            b.set_music_allow_moderator(mc.allow_moderator);
            b.set_music_allow_top_gifter(mc.allow_top_gifter);
            b.set_music_skip_everyone(mc.skip_allow_everyone);
            b.set_music_skip_follower(mc.skip_allow_follower);
            b.set_music_skip_friend(mc.skip_allow_friend);
            b.set_music_skip_subscriber(mc.skip_allow_subscriber);
            b.set_music_skip_moderator(mc.skip_allow_moderator);
            b.set_music_skip_top_gifter(mc.skip_allow_top_gifter);
            b.set_music_skip_requester(mc.skip_allow_requester);
            b.set_music_revoke_everyone(mc.revoke_allow_everyone);
            b.set_music_revoke_follower(mc.revoke_allow_follower);
            b.set_music_revoke_friend(mc.revoke_allow_friend);
            b.set_music_revoke_subscriber(mc.revoke_allow_subscriber);
            b.set_music_revoke_moderator(mc.revoke_allow_moderator);
            b.set_music_revoke_top_gifter(mc.revoke_allow_top_gifter);
            b.set_music_revoke_requester(mc.revoke_allow_requester);
            b.set_music_up_enabled(mc.up_enabled);
            b.set_music_up_mode_idx(if mc.up_mode == "step" { 1 } else { 0 });
            b.set_music_top_gifter_rank(SharedString::from(mc.top_gifter_max_rank.clamp(1, 20).to_string()));
            b.set_music_cooldown(SharedString::from(mc.cooldown_secs.to_string()));
            b.set_music_max_queue(SharedString::from(mc.max_queue_size.to_string()));
            b.set_music_max_duration(SharedString::from(mc.max_duration_secs.to_string()));
            b.set_music_anti_dup(mc.anti_duplicate);
            b.set_music_show_cover(mc.show_cover);
            b.set_music_show_progress(mc.show_progress);
            b.set_music_show_requester(mc.show_requester);
            b.set_music_show_queue(mc.show_queue);
            b.set_music_queue_visible(mc.queue_visible_count as i32);
            b.set_music_layout_idx(LAYOUTS.iter().position(|l| *l == mc.layout).unwrap_or(0) as i32);
            b.set_music_font_size(mc.font_size as i32);
            b.set_music_radius(mc.border_radius as i32);
            b.set_music_opacity(mc.bg_opacity);
            b.set_music_accent(SharedString::from(mc.accent_color.clone()));
            b.set_music_bg(SharedString::from(mc.bg_color.clone()));
            b.set_music_text(SharedString::from(mc.text_color.clone()));
        }
    }

    fn sync_gifters_to_ui(&self, win: &AppWindow, sync_editors: bool) {
        let b = win.global::<Bridge>();
        let g = &self.gifters;
        let gc = &self.config.gifters;
        b.set_gifters_top1_name(SharedString::from(g.top_gifter_no1.as_ref().map(|r| r.user.clone()).unwrap_or_default()));
        b.set_gifters_top1_coins(SharedString::from(g.top_gifter_no1.as_ref().map(|r| r.total_coins.to_string()).unwrap_or_else(|| "0".into())));
        b.set_gifters_total_users(SharedString::from(g.total_users.to_string()));
        b.set_gifters_total_coins(SharedString::from(g.total_coins_all.to_string()));
        b.set_gifters_total_gifts(SharedString::from(g.total_gifts_all.to_string()));
        let max_c = g.leaderboard.first().map(|r| r.total_coins.max(1)).unwrap_or(1);
        let rows: Vec<GifterRowData> = g.leaderboard.iter().take(50).enumerate().map(|(i, r)| GifterRowData {
            rank: (i + 1) as i32,
            user: SharedString::from(r.user.clone()),
            coins: SharedString::from(r.total_coins.to_string()),
            gifts: SharedString::from(r.total_gifts.to_string()),
            last_gift: SharedString::from(r.last_gift_name.clone().unwrap_or_default()),
            ratio: (r.total_coins as f32 / max_c as f32).clamp(0.05, 1.0),
            simulated: r.simulated,
        }).collect();
        b.set_gifters_rows(ModelRc::new(VecModel::from(rows)));
        if sync_editors {
            b.set_gifters_title(SharedString::from(gc.title.clone()));
            b.set_gifters_mode_idx(if gc.mode == "marquee" { 1 } else { 0 });
            b.set_gifters_visible_count(gc.visible_count as i32);
            b.set_gifters_speed(gc.marquee_speed_secs as i32);
            b.set_gifters_show_count(gc.show_gift_count);
            b.set_gifters_show_last(gc.show_last_gift);
        }
    }

    fn sync_canvas_to_ui(&self, win: &AppWindow) {
        let b = win.global::<Bridge>();
        let c = &self.config.canvas;
        b.set_canvas_w(c.width as f32);
        b.set_canvas_h(c.height as f32);
        let ridx = match (c.width, c.height) {
            (1920, 1080) => 0,
            (1280, 720) => 1,
            (1080, 1920) => 2,
            (720, 1280) => 3,
            _ => 0,
        };
        b.set_canvas_res_idx(ridx);
        b.set_cv_likes_vis(c.likes.visible); b.set_cv_likes_x(c.likes.x); b.set_cv_likes_y(c.likes.y); b.set_cv_likes_w(c.likes.w); b.set_cv_likes_h(c.likes.h); b.set_cv_likes_s(c.likes.scale); b.set_cv_likes_tf(fmt_tf_tag(&c.likes));
        b.set_cv_alerts_vis(c.alerts.visible); b.set_cv_alerts_x(c.alerts.x); b.set_cv_alerts_y(c.alerts.y); b.set_cv_alerts_w(c.alerts.w); b.set_cv_alerts_h(c.alerts.h); b.set_cv_alerts_s(c.alerts.scale); b.set_cv_alerts_tf(fmt_tf_tag(&c.alerts));
        b.set_cv_val_vis(c.valorant.visible); b.set_cv_val_x(c.valorant.x); b.set_cv_val_y(c.valorant.y); b.set_cv_val_w(c.valorant.w); b.set_cv_val_h(c.valorant.h); b.set_cv_val_s(c.valorant.scale); b.set_cv_val_tf(fmt_tf_tag(&c.valorant));
        b.set_cv_mlbb_vis(c.mlbb.visible); b.set_cv_mlbb_x(c.mlbb.x); b.set_cv_mlbb_y(c.mlbb.y); b.set_cv_mlbb_w(c.mlbb.w); b.set_cv_mlbb_h(c.mlbb.h); b.set_cv_mlbb_s(c.mlbb.scale); b.set_cv_mlbb_tf(fmt_tf_tag(&c.mlbb));
        b.set_cv_avatar_vis(c.avatar.visible); b.set_cv_avatar_x(c.avatar.x); b.set_cv_avatar_y(c.avatar.y); b.set_cv_avatar_w(c.avatar.w); b.set_cv_avatar_h(c.avatar.h); b.set_cv_avatar_s(c.avatar.scale); b.set_cv_avatar_tf(fmt_tf_tag(&c.avatar));
        b.set_cv_music_vis(c.music.visible); b.set_cv_music_x(c.music.x); b.set_cv_music_y(c.music.y); b.set_cv_music_w(c.music.w); b.set_cv_music_h(c.music.h); b.set_cv_music_s(c.music.scale); b.set_cv_music_tf(fmt_tf_tag(&c.music));
        b.set_cv_gifters_vis(c.gifters.visible); b.set_cv_gifters_x(c.gifters.x); b.set_cv_gifters_y(c.gifters.y); b.set_cv_gifters_w(c.gifters.w); b.set_cv_gifters_h(c.gifters.h); b.set_cv_gifters_s(c.gifters.scale); b.set_cv_gifters_tf(fmt_tf_tag(&c.gifters));
        b.set_cv_goals_vis(c.goals.visible); b.set_cv_goals_x(c.goals.x); b.set_cv_goals_y(c.goals.y); b.set_cv_goals_w(c.goals.w); b.set_cv_goals_h(c.goals.h); b.set_cv_goals_s(c.goals.scale); b.set_cv_goals_tf(fmt_tf_tag(&c.goals));
        b.set_canvas_w_input(SharedString::from(format!("{}", c.width)));
        b.set_canvas_h_input(SharedString::from(format!("{}", c.height)));
        let sel = b.get_canvas_selected().to_string();
        let it = canvas_item_ref(c, &sel);
        let rot = if it.rotation.is_finite() { it.rotation.rem_euclid(360.0) } else { 0.0 };
        b.set_cv_sel_x(SharedString::from(format!("{}", it.x.round() as i32)));
        b.set_cv_sel_y(SharedString::from(format!("{}", it.y.round() as i32)));
        b.set_cv_sel_w(SharedString::from(format!("{}", it.w.round() as i32)));
        b.set_cv_sel_h(SharedString::from(format!("{}", it.h.round() as i32)));
        b.set_cv_sel_scale(it.scale);
        b.set_cv_sel_flip_x(it.flip_x);
        b.set_cv_sel_flip_y(it.flip_y);
        b.set_cv_sel_rot(rot);
        b.set_cv_sel_rot_text(SharedString::from(format!("{}", rot.round() as i32 % 360)));
        let mut pnames = Vec::with_capacity(self.config.canvas_profiles.len() + 1);
        pnames.push(SharedString::from("— Pilih Profil —"));
        for p in &self.config.canvas_profiles {
            pnames.push(SharedString::from(format!("{} ({}×{})", p.name, p.canvas.width, p.canvas.height)));
        }
        b.set_canvas_profile_names(ModelRc::new(VecModel::from(pnames)));
        let max_pidx = self.config.canvas_profiles.len() as i32;
        if b.get_canvas_profile_idx() > max_pidx || b.get_canvas_profile_idx() < 0 {
            b.set_canvas_profile_idx(0);
        }
        b.set_canvas_snap_x_active(self.snap_x.is_some());
        b.set_canvas_snap_y_active(self.snap_y.is_some());
        b.set_canvas_snap_x(self.snap_x.unwrap_or(0.0));
        b.set_canvas_snap_y(self.snap_y.unwrap_or(0.0));
    }

    fn sync_reports_to_ui(&self, win: &AppWindow) {
        let b = win.global::<Bridge>();
        let range_idx = b.get_report_range_idx().clamp(0, 2);
        let r = &self.reports;
        b.set_report_is_live(r.is_live_tracking);

        match range_idx {
            0 => {
                let d = &r.today;
                b.set_report_likes(SharedString::from(d.likes.to_string()));
                b.set_report_follows(SharedString::from(d.follows.to_string()));
                b.set_report_gifts(SharedString::from(format!("{} ({} coin)", d.gifts, d.diamonds)));
                b.set_report_shares(SharedString::from(d.shares.to_string()));
                b.set_report_joins(SharedString::from(d.joins.to_string()));
                b.set_report_duration(SharedString::from(format_duration_hms(d.live_duration_secs)));
                b.set_report_active_days(SharedString::from("1"));
                b.set_report_bars(ModelRc::new(VecModel::from(Vec::<ReportDayBarData>::new())));
            }
            _ => {
                let (totals, days) = if range_idx == 1 {
                    (&r.week_totals, &r.daily_7d)
                } else {
                    (&r.month_totals, &r.daily_30d)
                };
                b.set_report_likes(SharedString::from(totals.likes.to_string()));
                b.set_report_follows(SharedString::from(totals.follows.to_string()));
                b.set_report_gifts(SharedString::from(format!("{} ({} coin)", totals.gifts, totals.diamonds)));
                b.set_report_shares(SharedString::from(totals.shares.to_string()));
                b.set_report_joins(SharedString::from(totals.joins.to_string()));
                b.set_report_duration(SharedString::from(format_duration_hms(totals.live_duration_secs)));
                b.set_report_active_days(SharedString::from(totals.active_days.to_string()));

                let max_likes = days.iter().map(|d| d.likes).max().unwrap_or(1).max(1);
                let total_len = days.len();
                let bars: Vec<ReportDayBarData> = days
                    .iter()
                    .enumerate()
                    .map(|(i, d)| {
                        let short = if d.date.len() >= 10 { &d.date[5..] } else { d.date.as_str() };
                        let label = if total_len <= 7 || i == 0 || i == total_len - 1 || i % 5 == 0 {
                            short.to_string()
                        } else {
                            String::new()
                        };
                        let has_activity = d.likes > 0
                            || d.follows > 0
                            || d.gifts > 0
                            || d.shares > 0
                            || d.joins > 0
                            || d.live_duration_secs > 0;
                        ReportDayBarData {
                            label: SharedString::from(label),
                            date: SharedString::from(d.date.clone()),
                            likes: SharedString::from(d.likes.to_string()),
                            follows: SharedString::from(d.follows.to_string()),
                            gifts: SharedString::from(format!("{} ({})", d.gifts, d.diamonds)),
                            shares: SharedString::from(d.shares.to_string()),
                            joins: SharedString::from(d.joins.to_string()),
                            duration: SharedString::from(format_duration_hms(d.live_duration_secs)),
                            ratio: if d.likes > 0 { (d.likes as f32 / max_likes as f32).clamp(0.08, 1.0) } else { 0.04 },
                            has_activity,
                        }
                    })
                    .collect();
                b.set_report_bars(ModelRc::new(VecModel::from(bars)));
            }
        }
    }

    fn sync_pip_state_to_ui(&self, win: &AppWindow) {
        let b = win.global::<Bridge>();
        let p = &self.config.pip_log;
        let idx = EVENT_FILTERS.iter().position(|f| *f == p.filter).unwrap_or(0) as i32;
        b.set_event_filter_idx(idx);
        let mode_idx = match p.filter_mode.as_str() {
            "include" => 1,
            "exclude" => 2,
            _ => 0,
        };
        b.set_event_filter_mode(mode_idx);
        let has = |k: &str| p.filter_kinds.iter().any(|x| x == k);
        b.set_ef_like(has("like"));
        b.set_ef_follow(has("follow"));
        b.set_ef_gift(has("gift"));
        b.set_ef_share(has("share"));
        b.set_ef_join(has("join"));
        b.set_ef_chat(has("chat"));
        b.set_ef_music(has("music"));
        let en = self.is_en();
        let kind_label = |k: &str| -> &'static str {
            match k {
                "like" => "Like",
                "follow" => "Follow",
                "gift" => "Gift",
                "share" => "Share",
                "join" => "Join",
                "chat" => "Chat",
                "music" => if en { "Music" } else { "Musik" },
                _ => "?",
            }
        };
        let summary = if p.filter_mode == "include" && !p.filter_kinds.is_empty() {
            let list: Vec<&str> = p.filter_kinds.iter().map(|s| kind_label(s)).collect();
            if en { format!("Showing only: {}", list.join(", ")) } else { format!("Hanya tampil: {}", list.join(", ")) }
        } else if p.filter_mode == "include" {
            if en { "Pick categories to show (all shown for now)".to_string() } else { "Pilih kategori untuk ditampilkan (sementara semua)".to_string() }
        } else if p.filter_mode == "exclude" && !p.filter_kinds.is_empty() {
            let list: Vec<&str> = p.filter_kinds.iter().map(|s| kind_label(s)).collect();
            if en { format!("All except: {}", list.join(", ")) } else { format!("Semua kecuali: {}", list.join(", ")) }
        } else if p.filter_mode == "exclude" {
            if en { "Pick categories to exclude (all shown for now)".to_string() } else { "Pilih kategori untuk dikecualikan (sementara semua)".to_string() }
        } else if en {
            "Showing all events".to_string()
        } else {
            "Menampilkan semua event".to_string()
        };
        b.set_event_filter_summary(SharedString::from(summary));
        b.set_pip_filter_label(SharedString::from(p.filter_badge()));
        b.set_pip_open(p.open);
        b.set_pip_pinned(p.pinned);
        b.set_pip_opacity(p.opacity);
        b.set_pip_transparent_bg(p.transparent_bg);
        b.set_pip_font_size(p.font_size as i32);

        let tm = find_theme_meta(&self.config.themes.global);
        if tm.transparent {
            b.set_pip_bubble_bg(slint::Color::from_rgb_u8(17, 17, 24));
            b.set_pip_bubble_text(slint::Color::from_rgb_u8(255, 255, 255));
            b.set_pip_bubble_muted(slint::Color::from_rgb_u8(228, 228, 231));
            b.set_pip_bubble_border(slint::Color::from_rgb_u8(113, 113, 122));
            b.set_pip_bubble_radius(12.0);
            b.set_pip_theme_accent(slint::Color::from_rgb_u8(245, 200, 75));
        } else {
            let bg = parse_hex_color(tm.bg, slint::Color::from_rgb_u8(255, 255, 255));
            let txt = parse_hex_color(tm.text, slint::Color::from_rgb_u8(17, 17, 17));
            let acc = parse_hex_color(tm.accent, slint::Color::from_rgb_u8(17, 17, 17));
            let brd = parse_hex_color(tm.border, acc);
            b.set_pip_bubble_bg(slint::Color::from_rgb_u8(bg.red(), bg.green(), bg.blue()));
            b.set_pip_bubble_text(txt);
            b.set_pip_bubble_muted(slint::Color::from_rgb_u8(txt.red(), txt.green(), txt.blue()));
            b.set_pip_bubble_border(brd);
            b.set_pip_bubble_radius(tm.radius.min(18) as f32);
            b.set_pip_theme_accent(acc);
        }
    }

    fn open_or_update_pip_window(&mut self, win: &AppWindow) {
        self.sync_pip_state_to_ui(win);
        if !self.config.pip_log.open {
            if let Some(ref pw) = self.pip_win {
                let _ = pw.hide();
            }
            return;
        }
        if self.pip_win.is_none() {
            if let Ok(pw) = PipLogWindow::new() {
                let win_ref = win.as_weak();
                let ctx_c = self.ctx_core.clone();
                pw.window().on_close_requested(move || {
                    if let Some(w) = win_ref.upgrade() {
                        let br = w.global::<Bridge>();
                        br.set_pip_open(false);
                        br.set_pip_pinned(false);
                    }
                    let c = ctx_c.clone();
                    tokio::spawn(async move {
                        let updated = {
                            let mut cfg = c.config.write().await;
                            cfg.pip_log.open = false;
                            cfg.pip_log.pinned = false;
                            let _ = cfg.save_to_dir(&c.data_dir);
                            cfg.pip_log.clone()
                        };
                        c.broadcast(WsMessage::PipLogUpdated(updated));
                    });
                    slint::CloseRequestResponse::HideWindow
                });
                self.pip_win = Some(pw);
                if let Some(ref pw) = self.pip_win {
                    let _ = pw.show();
                    let safe_x = self.config.pip_log.x.clamp(16, 1200);
                    let safe_y = self.config.pip_log.y.clamp(16, 600);
                    win_pip::set_pip_window_rect(
                        pw.window(),
                        safe_x,
                        safe_y,
                        self.config.pip_log.width,
                        self.config.pip_log.height,
                    );
                }
            }
        } else if let Some(ref pw) = self.pip_win {
            let _ = pw.show();
        }
        if let Some(ref pw) = self.pip_win {
            win_pip::apply_pip_window_style(
                pw.window(),
                self.config.pip_log.pinned,
                self.config.pip_log.opacity,
                self.config.pip_log.transparent_bg,
            );
        }
    }

    fn sync_logs_model(&self, win: &AppWindow) {
        let top1_name = self.gifters.top_gifter_no1.as_ref().map(|r| r.user.trim().to_ascii_lowercase());
        let items: Vec<LogEntryData> = self
            .state
            .recent_events
            .iter()
            .filter(|e| self.config.pip_log.matches_kind(&e.kind))
            .take(30)
            .map(|e| {
                let is_top1 = top1_name
                    .as_deref()
                    .is_some_and(|t| !t.is_empty() && e.user.trim().to_ascii_lowercase() == t);
                let role_key = if is_top1 {
                    "top_gifter"
                } else {
                    e.viewer_role.as_deref().unwrap_or("viewer")
                };
                let (role_label, role_color) = match role_key {
                    "host" => ("HOST", slint::Color::from_rgb_u8(244, 63, 94)),
                    "top_gifter" => ("👑 TOP #1", slint::Color::from_rgb_u8(245, 158, 11)),
                    "moderator" => ("MOD", slint::Color::from_rgb_u8(16, 185, 129)),
                    "subscriber" => ("SUB/SF", slint::Color::from_rgb_u8(168, 85, 247)),
                    "friend" => ("TEMAN", slint::Color::from_rgb_u8(6, 182, 212)),
                    "follower" => ("FOLLOWER", slint::Color::from_rgb_u8(59, 130, 246)),
                    _ => ("", slint::Color::from_rgb_u8(113, 113, 122)),
                };
                let avatar_initial = e
                    .user
                    .trim_start_matches('@')
                    .trim()
                    .chars()
                    .next()
                    .map(|c| c.to_uppercase().to_string())
                    .unwrap_or_else(|| "?".to_string());
                LogEntryData {
                    time: SharedString::from(e.timestamp.format("%H:%M:%S").to_string()),
                    tag: SharedString::from(if e.simulated {
                        format!("SIM:{}", e.kind.to_uppercase())
                    } else {
                        e.kind.to_uppercase()
                    }),
                    user: SharedString::from(e.user.clone()),
                    detail: SharedString::from(e.detail.clone()),
                    simulated: e.simulated,
                    role_label: SharedString::from(role_label),
                    role_color,
                    avatar_initial: SharedString::from(avatar_initial),
                }
            })
            .collect();
        win.global::<Bridge>().set_event_logs(ModelRc::new(VecModel::from(items)));
    }

    fn sync_top_likers(&self, win: &AppWindow) {
        let lim = self.config.likes.top_likers_count as usize;
        let max_v = self.state.top_likers.first().map(|x| x.likes.max(1)).unwrap_or(1);
        let items: Vec<TopLikerData> = self.state.top_likers.iter().take(lim).enumerate().map(|(i, l)| TopLikerData {
            rank: (i + 1) as i32,
            user: SharedString::from(l.user.clone()),
            likes: SharedString::from(l.likes.to_string()),
            ratio: (l.likes as f32 / max_v as f32).clamp(0.04, 1.0),
        }).collect();
        win.global::<Bridge>().set_top_likers(ModelRc::new(VecModel::from(items)));
    }

    fn sync_alert_rules(&self, win: &AppWindow) {
        let en = self.is_en();
        let make = |key: &str, title: &str, r: &forminge_core::config::AlertEventRule| AlertRuleData {
            key: SharedString::from(key),
            title: SharedString::from(title),
            enabled: r.enabled,
            template: SharedString::from(r.template.clone()),
            duration_ms: SharedString::from(r.duration_ms.to_string()),
            accent: SharedString::from(r.accent_color.clone()),
            sound_enabled: r.sound_enabled,
            sound_volume: r.sound_volume,
            has_custom_sound: r.sound_file.is_some(),
            tts_enabled: r.tts_enabled,
            tts_template: SharedString::from(r.tts_template.clone()),
            min_diamonds: SharedString::from(r.min_diamonds.to_string()),
        };
        let list = vec![
            make("join", if en { "Joined Live" } else { "Bergabung (Join)" }, &self.config.alerts.join),
            make("follow", if en { "New Follow" } else { "Follow Baru" }, &self.config.alerts.follow),
            make("share", "Share Live", &self.config.alerts.share),
            make("gift", if en { "General Gift" } else { "Gift Umum" }, &self.config.alerts.gift),
        ];
        win.global::<Bridge>().set_alert_rules(ModelRc::new(VecModel::from(list)));
    }

    fn sync_custom_gifts(&self, win: &AppWindow) {
        let list: Vec<CustomGiftData> = self.config.alerts.custom_gifts.iter().enumerate().map(|(i, cg)| CustomGiftData {
            index: i as i32,
            enabled: cg.enabled,
            gift_name: SharedString::from(cg.gift_name.clone()),
            template: SharedString::from(cg.template.clone()),
            tts_template: SharedString::from(cg.tts_template.clone()),
            tts_enabled: cg.tts_enabled,
            has_sound: cg.sound_file.is_some(),
        }).collect();
        win.global::<Bridge>().set_custom_gifts(ModelRc::new(VecModel::from(list)));
    }

    fn sync_gift_dropdown(&mut self, win: &AppWindow) {
        let b = win.global::<Bridge>();
        let q = b.get_gift_search().trim().to_ascii_lowercase();
        let mut names = Vec::new();
        let mut labels = Vec::new();
        for g in self.gift_catalog.gifts.iter().filter(|g| q.is_empty() || g.name.to_ascii_lowercase().contains(&q)).take(120) {
            names.push(g.name.clone());
            labels.push(SharedString::from(format!("{} ({} coin)", g.name, g.diamond_count)));
        }
        self.filtered_gift_names = names;
        b.set_gift_dropdown_items(ModelRc::new(VecModel::from(labels)));
        b.set_new_cg_gift_idx(0);
        let cur_g = b.get_gifters_add_gift().to_string();
        let gi = self.filtered_gift_names.iter().position(|n| n.eq_ignore_ascii_case(&cur_g)).unwrap_or(0) as i32;
        b.set_gifters_add_gift_idx(gi);
        if let Some(name) = self.filtered_gift_names.get(gi as usize) {
            if let Some(g) = self.gift_catalog.gifts.iter().find(|x| x.name.eq_ignore_ascii_case(name)) {
                b.set_gifters_add_gift(SharedString::from(g.name.clone()));
                if b.get_gifters_add_coins().trim().is_empty() {
                    b.set_gifters_add_coins(SharedString::from(g.diamond_count.max(1).to_string()));
                }
            }
        }
    }

    fn sync_chat_feed(&self, win: &AppWindow) {
        let list: Vec<ChatLineData> = self.chat_feed.iter().take(25).map(|c| ChatLineData {
            time: SharedString::from(c.timestamp.format("%H:%M:%S").to_string()),
            user: SharedString::from(c.user.clone()),
            comment: SharedString::from(c.comment.clone()),
            simulated: c.simulated,
        }).collect();
        win.global::<Bridge>().set_chat_feed(ModelRc::new(VecModel::from(list)));
    }

    fn sync_device_models(&self, win: &AppWindow) {
        let b = win.global::<Bridge>();
        let mut ins = vec![SharedString::from("Default System")];
        for d in &self.mic_devices { ins.push(SharedString::from(d.clone())); }
        b.set_mic_devices(ModelRc::new(VecModel::from(ins)));
        let mi = self.config.avatar.mic_device.as_deref()
            .and_then(|sel| self.mic_devices.iter().position(|d| d == sel).map(|i| i as i32 + 1))
            .unwrap_or(0);
        b.set_avatar_mic_idx(mi);

        let mut outs = vec![SharedString::from("Default System")];
        for d in &self.output_devices { outs.push(SharedString::from(d.clone())); }
        b.set_output_devices(ModelRc::new(VecModel::from(outs)));
        let oi = if self.config.tts.comment_tts_output_device.is_empty() {
            0
        } else {
            self.output_devices.iter().position(|d| d == &self.config.tts.comment_tts_output_device).map(|i| i as i32 + 1).unwrap_or(0)
        };
        b.set_tts_out_idx(oi);
        let moi = if self.config.music.output_device.is_empty() {
            0
        } else {
            self.output_devices.iter().position(|d| d == &self.config.music.output_device).map(|i| i as i32 + 1).unwrap_or(0)
        };
        b.set_music_out_idx(moi);
    }

    fn refresh_logs_tail(&self, win: &AppWindow) {
        let val = read_recent_logs(&self.data_dir, 120);
        let tail = val.get("app_log").and_then(|v| v.as_str()).unwrap_or("").to_string();
        win.global::<Bridge>().set_logs_tail(SharedString::from(tail));
    }
}

fn canvas_item_ref<'a>(c: &'a forminge_core::config::CanvasConfig, key: &str) -> &'a CanvasItem {
    match key {
        "likes" => &c.likes,
        "alerts" => &c.alerts,
        "valorant" => &c.valorant,
        "mlbb" => &c.mlbb,
        "music" => &c.music,
        "gifters" => &c.gifters,
        "goals" => &c.goals,
        _ => &c.avatar,
    }
}

fn canvas_item_mut<'a>(c: &'a mut forminge_core::config::CanvasConfig, key: &str) -> &'a mut CanvasItem {
    match key {
        "likes" => &mut c.likes,
        "alerts" => &mut c.alerts,
        "valorant" => &mut c.valorant,
        "mlbb" => &mut c.mlbb,
        "music" => &mut c.music,
        "gifters" => &mut c.gifters,
        "goals" => &mut c.goals,
        _ => &mut c.avatar,
    }
}

fn fmt_tf_tag(it: &CanvasItem) -> SharedString {
    let mut parts: Vec<String> = Vec::new();
    if it.flip_x {
        parts.push("↔".into());
    }
    if it.flip_y {
        parts.push("↕".into());
    }
    let rot = if it.rotation.is_finite() {
        it.rotation.rem_euclid(360.0).round() as i32 % 360
    } else {
        0
    };
    if rot != 0 {
        parts.push(format!("{}°", rot));
    }
    if parts.is_empty() {
        SharedString::default()
    } else {
        SharedString::from(format!(" [{}]", parts.join(" ")))
    }
}

fn sync_canvas_vis_from_bridge(c: &mut forminge_core::config::CanvasConfig, br: &Bridge) {
    c.likes.visible = br.get_cv_likes_vis();
    c.alerts.visible = br.get_cv_alerts_vis();
    c.valorant.visible = br.get_cv_val_vis();
    c.mlbb.visible = br.get_cv_mlbb_vis();
    c.avatar.visible = br.get_cv_avatar_vis();
    c.music.visible = br.get_cv_music_vis();
    c.gifters.visible = br.get_cv_gifters_vis();
    c.goals.visible = br.get_cv_goals_vis();
}

fn main() {
    let data_dir = default_data_dir();
    let logs_dir = init_logging(&data_dir, "Forminge Overlay (Slint Pure Rust)");

    let _guard = match SingleInstanceGuard::acquire("Global\\FormingeOverlaySingleInstance", "Forminge Overlay") {
        Some(g) => g,
        None => {
            tracing::info!("Another instance already running; exiting cleanly");
            return;
        }
    };

    let config = AppConfig::load_from_dir(&data_dir);
    let port = config.server_port;
    let rt = match tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .thread_stack_size(512 * 1024)
        .enable_all()
        .build()
    {
        Ok(r) => r,
        Err(e) => {
            let msg = format!("Failed creating Tokio runtime: {e}");
            write_crash_report(&logs_dir, &msg, &format!("{e:?}"));
            show_error_dialog("Forminge Overlay - Startup Error", &msg);
            return;
        }
    };

    let _enter = rt.enter();
    let ctx_core = init_context(data_dir.clone());
    let server_ctx = ctx_core.clone();
    let bg_logs_dir = active_logs_dir(&data_dir);
    rt.spawn(async move {
        if let Err(e) = run_server(server_ctx, port, None).await {
            tracing::error!("Overlay server failed on port {port}: {e}");
            show_error_dialog(
                "Forminge Overlay - Server Error",
                &format!("Gagal menjalankan server overlay di port {port}: {e}\n\nLog: {}", bg_logs_dir.display()),
            );
        }
    });

    let (initial_state, initial_reports, initial_gifters) = rt.block_on(async {
        (
            ctx_core.state.read().await.clone(),
            ctx_core.reports.read().await.summary(),
            ctx_core.gifters.read().await.snapshot(100),
        )
    });
    let ws_rx = ctx_core.ws_tx.subscribe();
    let gift_catalog = gifts::load_catalog(&data_dir);
    let mic_devices = forminge_core::audio::list_input_devices();
    let (output_devices, _) = forminge_core::audio::list_output_devices();
    let tray = load_app_icon_rgba().and_then(|(rgba, w, h)| DesktopTray::new(rgba, w, h));

    let win = match AppWindow::new() {
        Ok(w) => w,
        Err(e) => {
            let msg = format!("Failed creating Slint window: {e}");
            write_crash_report(&logs_dir, &msg, &format!("{e:?}"));
            show_error_dialog("Forminge Overlay - UI Error", &msg);
            return;
        }
    };

    // Optional --page <name>, --report-range <0|1|2>, --pip-preview CLI shortcuts for testing/screenshots
    let mut open_pip_on_start = config.pip_log.open;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        if a == "--page" {
            if let Some(p) = args.next() {
                let idx = match p.to_ascii_lowercase().as_str() {
                    "themes" => 1, "likes" => 2, "alerts" => 3, "avatar" => 4,
                    "valorant" => 5, "mlbb" => 6, "canvas" => 7, "voice" => 8,
                    "simulator" => 9, "settings" => 10, "music" => 11, "gifters" => 12, _ => 0,
                };
                win.global::<Bridge>().set_active_page(idx);
            }
        } else if a == "--report-range" {
            if let Some(r) = args.next() {
                let ri: i32 = r.parse().unwrap_or(0);
                win.global::<Bridge>().set_report_range_idx(ri.clamp(0, 2));
            }
        } else if a == "--pip-preview" {
            open_pip_on_start = true;
        }
    }

    let (ui_tx, ui_rx) = tokio::sync::mpsc::unbounded_channel();
    let store = Rc::new(RefCell::new(AppStore {
        rt, ctx_core, data_dir, config, state: initial_state, reports: initial_reports, gifters: initial_gifters, ws_rx, ui_tx, ui_rx,
        toast_until: None, tiktok_connect_started: None,
        gift_catalog, filtered_gift_names: Vec::new(),
        mic_devices, output_devices, chat_feed: VecDeque::new(),
        update_result: None, badge_cache: HashMap::new(), val_badge_cache: HashMap::new(),
        music_cover_url: String::new(), music_cover_loading: String::new(),
        music_cover_img: Image::default(), last_music_queue_sig: 0,
        last_tts_sig: String::new(), last_avatar_speaking: false, last_avatar_level: -1.0,
        custom_avatar_cache: HashMap::new(),
        default_idle_img: decode_slint_image(DEFAULT_IDLE_BYTES),
        default_talk_img: decode_slint_image(DEFAULT_TALK_BYTES),
        clipboard: arboard::Clipboard::new().ok(), tray, pip_win: None, allow_quit: false,
        snap_x: None, snap_y: None,
    }));

    {
        let mut s = store.borrow_mut();
        win.global::<Bridge>().set_tiktok_username_input(SharedString::from(s.config.tiktok.username.clone()));
        s.sync_all_to_ui(&win);
        s.refresh_logs_tail(&win);
        if open_pip_on_start {
            s.config.pip_log.open = true;
            s.open_or_update_pip_window(&win);
        }
    }

    // Close-to-tray on Windows
    {
        let st = store.clone();
        win.window().on_close_requested(move || {
            #[cfg(windows)]
            {
                if !st.borrow().allow_quit {
                    return slint::CloseRequestResponse::HideWindow;
                }
            }
            let _ = &st;
            let _ = slint::quit_event_loop();
            slint::CloseRequestResponse::HideWindow
        });
    }

    wire_callbacks(&win, store.clone());

    // Background polling timer tuned to 150ms with diff-only Slint writes for low CPU usage
    let timer = Timer::default();
    let win_weak = win.as_weak();
    let st_timer = store.clone();
    timer.start(TimerMode::Repeated, Duration::from_millis(150), move || {
        let Some(win) = win_weak.upgrade() else { return; };
        let mut s = st_timer.borrow_mut();

        // Tray events
        let mut tray_actions = Vec::new();
        if let Some(ref tray) = s.tray { tray_actions = tray.poll(); }
        for act in tray_actions {
            match act {
                TrayAction::Show => { let _ = win.show(); }
                TrayAction::UnlockPip => {
                    s.config.pip_log.pinned = false;
                    s.open_or_update_pip_window(&win);
                    s.save_config(&win, false);
                    let _ = win.show();
                    let msg = s.tr("PiP Log dibuka kuncinya", "PiP Log unlocked").to_string();
                    s.notify(&win, msg, false);
                }
                TrayAction::OpenLogs => { let _ = open_folder_in_os(&active_logs_dir(&s.data_dir)); }
                TrayAction::Quit => { s.allow_quit = true; let _ = slint::quit_event_loop(); }
            }
        }

        // Toast expiry
        if let Some(until) = s.toast_until {
            if Instant::now() >= until {
                s.toast_until = None;
                win.global::<Bridge>().set_toast_visible(false);
            }
        }

        // Drain WS messages
        let mut dirty_stats = false;
        let mut dirty_reports = false;
        let mut dirty_pip = false;
        let mut dirty_mlbb = false;
        let mut dirty_music = false;
        let mut dirty_gifters = false;
        let mut dirty_chat = false;
        let mut dirty_logs = false;
        let active_page = win.global::<Bridge>().get_active_page();
        loop {
            match s.ws_rx.try_recv() {
                Ok(msg) => match msg {
                    WsMessage::TikTokStatus { status, username, room_id, error } => {
                        if matches!(status, TikTokStatus::Connected | TikTokStatus::Disconnected | TikTokStatus::Error) {
                            s.tiktok_connect_started = None;
                        }
                        s.state.tiktok_status = status;
                        s.state.tiktok_username = username;
                        s.state.tiktok_room_id = room_id;
                        s.state.tiktok_error = error;
                        dirty_stats = true;
                    }
                    WsMessage::Likes { total, recent_liker, top_likers, viewer_count, .. } => {
                        s.state.like_count = total;
                        s.state.recent_liker = recent_liker;
                        s.state.top_likers = top_likers;
                        s.state.viewer_count = viewer_count;
                        dirty_stats = true;
                    }
                    WsMessage::Avatar { level, speaking } => {
                        s.state.audio.level = level;
                        s.state.audio.speaking = speaking;
                        // Avoid redundant software repaints unless avatar page is visible or speaking flipped
                        if speaking != s.last_avatar_speaking {
                            s.last_avatar_speaking = speaking;
                            let b = win.global::<Bridge>();
                            b.set_avatar_speaking(speaking);
                            b.set_avatar_preview_img(s.avatar_image(speaking));
                        }
                        if active_page == 4 && (level - s.last_avatar_level).abs() > 0.015 {
                            s.last_avatar_level = level;
                            win.global::<Bridge>().set_avatar_level(level);
                        }
                    }
                    WsMessage::Valorant(v) => {
                        let tid = v.tier_id;
                        s.state.valorant = v;
                        let img = s.val_badge(tid);
                        win.global::<Bridge>().set_val_badge_img(img);
                        dirty_stats = true;
                    }
                    WsMessage::Mlbb(m) => { s.state.mlbb = m; dirty_mlbb = true; }
                    WsMessage::Music(m) => { s.state.music = m; dirty_music = true; }
                    WsMessage::Gifters(gs) => { s.gifters = gs; dirty_gifters = true; }
                    WsMessage::Reports(rep) => { s.reports = rep; dirty_reports = true; }
                    WsMessage::PipLogUpdated(pl) => {
                        s.config.pip_log = pl;
                        dirty_pip = true;
                        dirty_logs = true;
                    }
                    WsMessage::EventLog(e) => {
                        let matches = s.config.pip_log.matches_kind(&e.kind);
                        if s.state.recent_events.len() >= 100 { s.state.recent_events.pop_back(); }
                        s.state.recent_events.push_front(e);
                        if matches {
                            dirty_logs = true;
                        }
                    }
                    WsMessage::EventsCleared => { s.state.recent_events.clear(); dirty_logs = true; }
                    WsMessage::Chat { user, comment, simulated, timestamp, .. } => {
                        if s.chat_feed.len() >= 80 { s.chat_feed.pop_back(); }
                        s.chat_feed.push_front(ChatEntry { user, comment, simulated, timestamp });
                        dirty_chat = true;
                    }
                    WsMessage::Counters(c) => { s.state.counters = c; dirty_stats = true; }
                    WsMessage::SimStatus { running } => {
                        s.state.auto_sim_running = running;
                        win.global::<Bridge>().set_sim_auto_running(running);
                    }
                    _ => {}
                },
                Err(tokio::sync::broadcast::error::TryRecvError::Empty) => break,
                Err(tokio::sync::broadcast::error::TryRecvError::Lagged(_)) => continue,
                Err(tokio::sync::broadcast::error::TryRecvError::Closed) => break,
            }
        }
        if dirty_stats { s.sync_stats_to_ui(&win); }
        if dirty_reports { s.sync_reports_to_ui(&win); }
        if dirty_pip { s.open_or_update_pip_window(&win); }
        if dirty_mlbb { s.sync_mlbb_to_ui(&win, false); }
        if dirty_music { s.sync_music_to_ui(&win, false); }
        if dirty_gifters { s.sync_gifters_to_ui(&win, false); }
        if dirty_logs { s.sync_logs_model(&win); }
        if dirty_chat { s.sync_chat_feed(&win); }

        // Drain async UI events from background Tokio tasks
        loop {
            match s.ui_rx.try_recv() {
                Ok(UiEvent::GiftsRefreshed(res)) => {
                    win.global::<Bridge>().set_gift_refreshing(false);
                    match res {
                        Ok(cat) => {
                            let cnt = cat.gifts.len();
                            s.gift_catalog = cat;
                            s.sync_gift_dropdown(&win);
                            win.global::<Bridge>().set_gift_catalog_meta(SharedString::from(format!("{cnt} gift (live)")));
                            s.notify(&win, format!("List gift diperbarui ({cnt} gift)"), false);
                        }
                        Err(e) => s.notify(&win, format!("Gagal update gift: {e}"), true),
                    }
                }
                Ok(UiEvent::MlbbSynced(out)) => {
                    win.global::<Bridge>().set_mlbb_syncing(false);
                    s.state.mlbb = out.clone();
                    s.sync_mlbb_to_ui(&win, true);
                    if let Some(msg) = out.sync_message {
                        s.notify(&win, msg, out.sync_status == "error");
                    }
                }
                Ok(UiEvent::MlbbOtpSent(res)) => {
                    let br = win.global::<Bridge>();
                    br.set_mlbb_syncing(false);
                    match res {
                        Ok(msg) => {
                            br.set_mlbb_sync_note(SharedString::from(msg.clone()));
                            s.notify(&win, msg, false);
                        }
                        Err(e) => {
                            br.set_mlbb_sync_note(SharedString::from(e.clone()));
                            s.notify(&win, e, true);
                        }
                    }
                }
                Ok(UiEvent::MlbbAuthDone(res)) => {
                    let br = win.global::<Bridge>();
                    br.set_mlbb_syncing(false);
                    match res {
                        Ok(out) => {
                            br.set_mlbb_otp_code(SharedString::from(""));
                            s.config = s.ctx_core.config.try_read().map(|c| c.clone()).unwrap_or_else(|_| s.config.clone());
                            s.state.mlbb = out.clone();
                            s.sync_mlbb_to_ui(&win, true);
                            let msg = out.sync_message.unwrap_or_else(|| "Login MLBB & sinkron berhasil!".to_string());
                            s.notify(&win, msg, false);
                        }
                        Err(e) => {
                            br.set_mlbb_sync_note(SharedString::from(e.clone()));
                            let latest_jwt = s.ctx_core.config.try_read().ok().map(|c| c.mlbb.auth_jwt.clone());
                            if let Some(j) = latest_jwt {
                                s.config.mlbb.auth_jwt = j;
                            }
                            s.state.mlbb.auth_logged_in = !s.config.mlbb.auth_jwt.trim().is_empty();
                            br.set_mlbb_auth_logged_in(s.state.mlbb.auth_logged_in);
                            s.notify(&win, e, true);
                        }
                    }
                }
                Ok(UiEvent::MusicCoverLoaded { url, bytes }) => {
                    if s.music_cover_loading == url {
                        s.music_cover_loading.clear();
                        // Decode & downscale to 96x96 thumbnail so RAM stays tiny
                        if let Ok(img) = image::load_from_memory(&bytes) {
                            let thumb = img.thumbnail(96, 96).to_rgba8();
                            let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(
                                thumb.as_raw(),
                                thumb.width(),
                                thumb.height(),
                            );
                            let sl_img = Image::from_rgba8(buf);
                            s.music_cover_url = url;
                            s.music_cover_img = sl_img.clone();
                            let br = win.global::<Bridge>();
                            br.set_music_cover_img(sl_img);
                            br.set_music_has_cover(true);
                        }
                    }
                }
                Ok(UiEvent::MusicSearchLoaded(res)) => {
                    let br = win.global::<Bridge>();
                    br.set_music_searching(false);
                    match res {
                        Ok(items) => {
                            let rows: Vec<MusicSearchItemData> = items
                                .into_iter()
                                .map(|t| {
                                    let d = t.duration_secs.unwrap_or(0);
                                    MusicSearchItemData {
                                        video_id: SharedString::from(t.video_id),
                                        title: SharedString::from(t.title),
                                        artist: SharedString::from(t.artist),
                                        duration: SharedString::from(if d > 0 { format!("{}:{:02}", d / 60, d % 60) } else { "--:--".into() }),
                                        duration_secs: d as i32,
                                        cover_url: SharedString::from(t.cover_url.unwrap_or_default()),
                                    }
                                })
                                .collect();
                            let cnt = rows.len();
                            br.set_music_search_results(ModelRc::new(VecModel::from(rows)));
                            s.notify(&win, format!("Ditemukan {cnt} hasil lagu"), false);
                        }
                        Err(err) => s.notify(&win, err, true),
                    }
                }
                Ok(UiEvent::YtdlpDownloaded(res)) => {
                    match res {
                        Ok(path) => {
                            let br = win.global::<Bridge>();
                            br.set_music_ytdlp_available(true);
                            br.set_music_ytdlp_status(SharedString::from("ready"));
                            s.notify(&win, format!("yt-dlp siap: {}", path.file_name().unwrap_or_default().to_string_lossy()), false);
                        }
                        Err(err) => {
                            win.global::<Bridge>().set_music_ytdlp_status(SharedString::from("error"));
                            s.notify(&win, err, true);
                        }
                    }
                }
                Ok(UiEvent::MusicActionResult(res)) => match res {
                    Ok(msg) => s.notify(&win, msg, false),
                    Err(err) => s.notify(&win, err, true),
                },
                Ok(UiEvent::UpdateChecked(res)) => {
                    let br = win.global::<Bridge>();
                    br.set_update_checking(false);
                    br.set_update_available(res.update_available);
                    let msg = if let Some(ref e) = res.error {
                        e.clone()
                    } else if res.update_available {
                        format!("Versi baru tersedia: v{}", res.latest_version.as_deref().unwrap_or(""))
                    } else {
                        "Aplikasi sudah versi terbaru!".to_string()
                    };
                    br.set_update_message(SharedString::from(msg));
                    s.update_result = Some(res);
                }
                Ok(UiEvent::UpdateDownloaded(res)) => {
                    win.global::<Bridge>().set_update_downloading(false);
                    match res {
                        Ok(path) => {
                            if let Err(e) = forminge_core::updater::launch_silent_installer_and_relaunch(&path, false) {
                                s.notify(&win, e, true);
                            } else {
                                s.allow_quit = true;
                                let _ = slint::quit_event_loop();
                            }
                        }
                        Err(e) => s.notify(&win, e, true),
                    }
                }
                Err(_) => break,
            }
        }

        // Only push TTS properties when something actually changed (eliminates idle redraws!)
        let tts_st = s.ctx_core.tts_player.status();
        let err_str = tts_st.last_error.as_deref().unwrap_or("");
        let tts_sig = format!("{}|{}|{}|{}|{err_str}", tts_st.backend, tts_st.queued, tts_st.playing, tts_st.paused);
        if tts_sig != s.last_tts_sig {
            s.last_tts_sig = tts_sig;
            let b = win.global::<Bridge>();
            b.set_tts_status_text(SharedString::from(format!("{} | Queue: {} | {}", tts_st.backend, tts_st.queued, if tts_st.playing { "Playing" } else { "Idle" })));
            b.set_tts_paused(tts_st.paused);
            b.set_tts_error(SharedString::from(err_str));
        }
    });

    if let Err(e) = win.show().and_then(|_| slint::run_event_loop_until_quit()) {
        let msg = format!("Slint event loop error: {e}");
        tracing::error!("{msg}");
        write_crash_report(&logs_dir, &msg, &format!("{e:?}"));
    }
}

fn wire_callbacks(win: &AppWindow, store: Rc<RefCell<AppStore>>) {
    let b = win.global::<Bridge>();

    // Language
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_set_language(move |en| {
            if let Some(w) = ww.upgrade() {
                let mut s = st.borrow_mut();
                s.config.language = if en { Language::En } else { Language::Id };
                s.save_config(&w, false);
            }
        });
    }
    // Copy & Open URL & Logs
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_copy_text(move |txt, lbl| {
            if let Some(w) = ww.upgrade() {
                let mut s = st.borrow_mut();
                if let Some(ref mut cb) = s.clipboard {
                    if cb.set_text(txt.to_string()).is_ok() {
                        let p = s.tr("Disalin:", "Copied:").to_string();
                        s.notify(&w, format!("{p} {lbl}"), false);
                        return;
                    }
                }
                s.notify(&w, "Clipboard error".to_string(), true);
            }
        });
    }
    {
        b.on_open_url(move |url| { let _ = open::that(url.to_string()); });
    }
    {
        let st = store.clone();
        b.on_open_logs_folder(move || { let _ = open_folder_in_os(&active_logs_dir(&st.borrow().data_dir)); });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_refresh_logs(move || { if let Some(w) = ww.upgrade() { st.borrow().refresh_logs_tail(&w); } });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_reset_counters(move || {
            let c = st.borrow().ctx_core.clone();
            st.borrow().rt.spawn(async move {
                let counters = { let mut rs = c.state.write().await; rs.counters = Default::default(); rs.counters.clone() };
                c.broadcast(WsMessage::Counters(counters));
                c.persist_session().await;
            });
            if let Some(w) = ww.upgrade() { st.borrow_mut().notify(&w, "Counter direset", false); }
        });
    }
    {
        let st = store.clone();
        b.on_clear_event_log(move || {
            let c = st.borrow().ctx_core.clone();
            st.borrow().rt.spawn(async move {
                { let mut rs = c.state.write().await; rs.recent_events.clear(); }
                c.broadcast(WsMessage::EventsCleared);
            });
        });
    }
    // Stream Reports (Today / 7d / 30d)
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_set_report_range(move |idx| {
            if let Some(w) = ww.upgrade() {
                w.global::<Bridge>().set_report_range_idx(idx.clamp(0, 2));
                let s = st.borrow();
                s.sync_reports_to_ui(&w);
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_reset_report_today(move || {
            let c = st.borrow().ctx_core.clone();
            st.borrow().rt.spawn(async move {
                let summary = {
                    let mut rep = c.reports.write().await;
                    rep.reset_today();
                    rep.save_to_dir(&c.data_dir);
                    rep.summary()
                };
                c.broadcast(WsMessage::Reports(summary));
            });
            if let Some(w) = ww.upgrade() {
                let mut s = st.borrow_mut();
                let msg = s.tr("Laporan hari ini direset", "Today's report reset").to_string();
                s.notify(&w, msg, false);
            }
        });
    }
    // Event Log Filter & Click-Through PiP Popup
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_set_event_filter(move |idx| {
            if let Some(w) = ww.upgrade() {
                let filter = EVENT_FILTERS.get(idx.max(0) as usize).copied().unwrap_or("all").to_string();
                let mut s = st.borrow_mut();
                if filter == "all" {
                    s.config.pip_log.filter = "all".to_string();
                    s.config.pip_log.filter_mode = "all".to_string();
                    s.config.pip_log.filter_kinds.clear();
                } else {
                    s.config.pip_log.filter = "all".to_string();
                    s.config.pip_log.filter_mode = "include".to_string();
                    s.config.pip_log.filter_kinds = vec![filter];
                }
                s.sync_pip_state_to_ui(&w);
                s.sync_logs_model(&w);
                let next = s.config.pip_log.clone();
                let c = s.ctx_core.clone();
                s.rt.spawn(async move {
                    let mut cfg = c.config.write().await;
                    cfg.pip_log = next.clone();
                    let _ = cfg.save_to_dir(&c.data_dir);
                    drop(cfg);
                    c.broadcast(WsMessage::PipLogUpdated(next));
                });
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_set_event_filter_mode(move |idx| {
            if let Some(w) = ww.upgrade() {
                let mut s = st.borrow_mut();
                s.config.pip_log.filter = "all".to_string();
                match idx {
                    1 => s.config.pip_log.filter_mode = "include".to_string(),
                    2 => s.config.pip_log.filter_mode = "exclude".to_string(),
                    _ => {
                        s.config.pip_log.filter_mode = "all".to_string();
                        s.config.pip_log.filter_kinds.clear();
                    }
                }
                s.sync_pip_state_to_ui(&w);
                s.sync_logs_model(&w);
                let next = s.config.pip_log.clone();
                let c = s.ctx_core.clone();
                s.rt.spawn(async move {
                    let mut cfg = c.config.write().await;
                    cfg.pip_log = next.clone();
                    let _ = cfg.save_to_dir(&c.data_dir);
                    drop(cfg);
                    c.broadcast(WsMessage::PipLogUpdated(next));
                });
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_toggle_event_filter_kind(move |kind| {
            if let Some(w) = ww.upgrade() {
                let k = kind.as_str().trim().to_ascii_lowercase();
                if !forminge_core::config::VALID_EVENT_KINDS.contains(&k.as_str()) {
                    return;
                }
                let mut s = st.borrow_mut();
                s.config.pip_log.filter = "all".to_string();
                if s.config.pip_log.filter_mode == "all" {
                    s.config.pip_log.filter_mode = "include".to_string();
                    s.config.pip_log.filter_kinds = vec![k];
                } else {
                    if let Some(pos) = s.config.pip_log.filter_kinds.iter().position(|x| x == &k) {
                        s.config.pip_log.filter_kinds.remove(pos);
                    } else {
                        s.config.pip_log.filter_kinds.push(k);
                    }
                    if s.config.pip_log.filter_kinds.is_empty() {
                        s.config.pip_log.filter_mode = "all".to_string();
                    }
                }
                s.sync_pip_state_to_ui(&w);
                s.sync_logs_model(&w);
                let next = s.config.pip_log.clone();
                let c = s.ctx_core.clone();
                s.rt.spawn(async move {
                    let mut cfg = c.config.write().await;
                    cfg.pip_log = next.clone();
                    let _ = cfg.save_to_dir(&c.data_dir);
                    drop(cfg);
                    c.broadcast(WsMessage::PipLogUpdated(next));
                });
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_pip_toggle_open(move || {
            if let Some(w) = ww.upgrade() {
                let mut s = st.borrow_mut();
                s.config.pip_log.open = !s.config.pip_log.open;
                if !s.config.pip_log.open {
                    s.config.pip_log.pinned = false;
                }
                s.open_or_update_pip_window(&w);
                let next = s.config.pip_log.clone();
                let c = s.ctx_core.clone();
                s.rt.spawn(async move {
                    let mut cfg = c.config.write().await;
                    cfg.pip_log = next;
                    let _ = cfg.save_to_dir(&c.data_dir);
                });
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_pip_set_pinned(move |pinned| {
            if let Some(w) = ww.upgrade() {
                let mut s = st.borrow_mut();
                if let Some(ref pw) = s.pip_win {
                    if let Some((x, y, rw, rh)) = win_pip::get_pip_window_rect(pw.window()) {
                        s.config.pip_log.x = x;
                        s.config.pip_log.y = y;
                        s.config.pip_log.width = rw;
                        s.config.pip_log.height = rh;
                    }
                }
                s.config.pip_log.pinned = pinned;
                s.open_or_update_pip_window(&w);
                let msg = if pinned {
                    s.tr("PiP dikunci (klik tembus aktif). Buka kunci dari Dashboard atau Tray.", "PiP pinned (click-through active). Unlock from Dashboard or Tray.").to_string()
                } else {
                    s.tr("PiP dibuka kuncinya (bisa digeser/resize).", "PiP unlocked (drag/resize enabled).").to_string()
                };
                s.notify(&w, msg, false);
                let next = s.config.pip_log.clone();
                let c = s.ctx_core.clone();
                s.rt.spawn(async move {
                    let mut cfg = c.config.write().await;
                    cfg.pip_log = next;
                    let _ = cfg.save_to_dir(&c.data_dir);
                });
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_pip_set_opacity(move |val| {
            if let Some(w) = ww.upgrade() {
                let mut s = st.borrow_mut();
                s.config.pip_log.opacity = val.clamp(0.0, 1.0);
                w.global::<Bridge>().set_pip_opacity(s.config.pip_log.opacity);
                if let Some(ref pw) = s.pip_win {
                    win_pip::apply_pip_window_style(
                        pw.window(),
                        s.config.pip_log.pinned,
                        s.config.pip_log.opacity,
                        s.config.pip_log.transparent_bg,
                    );
                }
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_pip_set_transparent(move |val| {
            if let Some(w) = ww.upgrade() {
                let mut s = st.borrow_mut();
                s.config.pip_log.transparent_bg = val;
                s.sync_pip_state_to_ui(&w);
                if let Some(ref pw) = s.pip_win {
                    win_pip::apply_pip_window_style(
                        pw.window(),
                        s.config.pip_log.pinned,
                        s.config.pip_log.opacity,
                        s.config.pip_log.transparent_bg,
                    );
                }
                let next = s.config.pip_log.clone();
                let c = s.ctx_core.clone();
                s.rt.spawn(async move {
                    let mut cfg = c.config.write().await;
                    cfg.pip_log = next;
                    let _ = cfg.save_to_dir(&c.data_dir);
                });
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_pip_set_font_size(move |val| {
            if let Some(w) = ww.upgrade() {
                let mut s = st.borrow_mut();
                let sz = val.clamp(10, 24) as u32;
                s.config.pip_log.font_size = sz;
                w.global::<Bridge>().set_pip_font_size(sz as i32);
                let next = s.config.pip_log.clone();
                let c = s.ctx_core.clone();
                s.rt.spawn(async move {
                    let mut cfg = c.config.write().await;
                    cfg.pip_log = next;
                    let _ = cfg.save_to_dir(&c.data_dir);
                });
            }
        });
    }
    {
        let st = store.clone();
        b.on_pip_drag_delta(move |dx, dy| {
            let mut s = st.borrow_mut();
            if s.config.pip_log.pinned { return; }
            let nx = s.config.pip_log.x.saturating_add(dx.round() as i32);
            let ny = s.config.pip_log.y.saturating_add(dy.round() as i32);
            s.config.pip_log.x = nx;
            s.config.pip_log.y = ny;
            if let Some(ref pw) = s.pip_win {
                #[cfg(windows)]
                win_pip::set_pip_window_rect(pw.window(), nx, ny, s.config.pip_log.width, s.config.pip_log.height);
                #[cfg(not(windows))]
                pw.window().set_position(slint::PhysicalPosition::new(nx, ny));
            }
        });
    }
    {
        let st = store.clone();
        b.on_pip_drag_end(move || {
            let s = st.borrow();
            let next = s.config.pip_log.clone();
            let c = s.ctx_core.clone();
            s.rt.spawn(async move {
                let mut cfg = c.config.write().await;
                cfg.pip_log = next;
                let _ = cfg.save_to_dir(&c.data_dir);
            });
        });
    }
    {
        let st = store.clone();
        b.on_pip_resize_delta(move |dw, dh| {
            let mut s = st.borrow_mut();
            if s.config.pip_log.pinned { return; }
            let nw = (s.config.pip_log.width as i32 + dw.round() as i32).clamp(220, 1200) as u32;
            let nh = (s.config.pip_log.height as i32 + dh.round() as i32).clamp(160, 1080) as u32;
            s.config.pip_log.width = nw;
            s.config.pip_log.height = nh;
            if let Some(ref pw) = s.pip_win {
                #[cfg(windows)]
                win_pip::set_pip_window_rect(pw.window(), s.config.pip_log.x, s.config.pip_log.y, nw, nh);
                #[cfg(not(windows))]
                pw.window().set_size(slint::PhysicalSize::new(nw, nh));
            }
        });
    }
    {
        let st = store.clone();
        b.on_pip_resize_end(move || {
            let s = st.borrow();
            let next = s.config.pip_log.clone();
            let c = s.ctx_core.clone();
            s.rt.spawn(async move {
                let mut cfg = c.config.write().await;
                cfg.pip_log = next;
                let _ = cfg.save_to_dir(&c.data_dir);
            });
        });
    }
    // TikTok
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_tiktok_connect(move |user| {
            let username = user.trim().to_string();
            if let Some(w) = ww.upgrade() {
                let mut s = st.borrow_mut();
                if username.is_empty() { s.notify(&w, "Masukkan @username TikTok", true); return; }
                s.config.tiktok.username = username.clone();
                s.tiktok_connect_started = Some(Instant::now());
                s.save_config(&w, false);
                let c = s.ctx_core.clone();
                s.rt.spawn(async move { let _ = forminge_core::tiktok::connect(c, username).await; });
            }
        });
    }
    {
        let st = store.clone();
        b.on_tiktok_disconnect(move || {
            let mut s = st.borrow_mut();
            s.tiktok_connect_started = None;
            let c = s.ctx_core.clone();
            s.rt.spawn(async move { forminge_core::tiktok::disconnect(&c).await; });
        });
    }
    // Themes
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_apply_theme_global(move |id| {
            if let Some(w) = ww.upgrade() {
                let mut s = st.borrow_mut();
                let t = find_theme_meta(&id);
                s.config.themes.global = t.id.to_string();
                s.config.themes.likes = "inherit".to_string();
                s.config.themes.alerts = "inherit".to_string();
                s.config.themes.avatar = "inherit".to_string();
                s.config.themes.valorant = "inherit".to_string();
                s.config.themes.mlbb = "inherit".to_string();
                s.config.themes.music = "inherit".to_string();
                s.config.themes.gifters = "inherit".to_string();
                apply_palette_to_config(&mut s.config, t);
                s.save_config(&w, true);
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_save_theme_overrides(move || {
            if let Some(w) = ww.upgrade() {
                let br = w.global::<Bridge>();
                let pick = |idx: i32| if idx <= 0 { "inherit".to_string() } else { THEME_IDS.get((idx - 1) as usize).copied().unwrap_or("flork-mono").to_string() };
                let mut s = st.borrow_mut();
                s.config.themes.likes = pick(br.get_ov_likes_idx());
                s.config.themes.alerts = pick(br.get_ov_alerts_idx());
                s.config.themes.avatar = pick(br.get_ov_avatar_idx());
                s.config.themes.valorant = pick(br.get_ov_valorant_idx());
                s.config.themes.mlbb = pick(br.get_ov_mlbb_idx());
                s.config.themes.music = pick(br.get_ov_music_idx());
                s.config.themes.gifters = pick(br.get_ov_gifters_idx());
                s.save_config(&w, true);
            }
        });
    }
    // Likes
    {
        let st = store.clone();
        b.on_likes_adjust(move |delta| {
            let c = st.borrow().ctx_core.clone();
            st.borrow().rt.spawn(async move {
                let (total, goal, recent_liker, viewers, top_likers) = {
                    let cfg = c.config.read().await;
                    let mut rs = c.state.write().await;
                    rs.like_count = (rs.like_count as i64 + delta as i64).max(0) as u64;
                    (rs.like_count, cfg.likes.goal, rs.recent_liker.clone(), rs.viewer_count, rs.top_likers.clone())
                };
                c.broadcast(WsMessage::Likes { total, delta: delta.max(0) as u64, goal, recent_liker, top_likers, viewer_count: viewers });
                c.persist_session().await;
            });
        });
    }
    {
        let st = store.clone();
        b.on_likes_reset(move || {
            let c = st.borrow().ctx_core.clone();
            st.borrow().rt.spawn(async move {
                let (goal, viewers) = { let cfg = c.config.read().await; let mut rs = c.state.write().await; rs.like_count = 0; rs.last_tiktok_total_likes = 0; rs.clear_all_likers(); (cfg.likes.goal, rs.viewer_count) };
                c.broadcast(WsMessage::Likes { total: 0, delta: 0, goal, recent_liker: None, top_likers: Vec::new(), viewer_count: viewers });
                c.persist_session().await;
            });
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_likes_simulate_multi(move || {
            if let Some(w) = ww.upgrade() {
                let br = w.global::<Bridge>();
                let n = br.get_multi_like_users().parse::<usize>().unwrap_or(5);
                let lo = br.get_multi_like_min().parse::<u64>().unwrap_or(30);
                let hi = br.get_multi_like_max().parse::<u64>().unwrap_or(350).max(lo);
                let c = st.borrow().ctx_core.clone();
                st.borrow().rt.spawn(async move { let _ = forminge_core::simulator::simulate_multi_likes(&c, n, lo, hi).await; });
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_save_likes(move || {
            if let Some(w) = ww.upgrade() {
                let br = w.global::<Bridge>();
                let mut s = st.borrow_mut();
                s.config.likes.title = br.get_likes_title().to_string();
                s.config.likes.goal = br.get_likes_goal().parse().unwrap_or(10_000);
                s.config.likes.top_likers_count = br.get_likes_top_n() as u32;
                s.config.likes.show_goal_bar = br.get_likes_show_bar();
                s.config.likes.show_viewer_count = br.get_likes_show_viewers();
                s.config.likes.show_recent_liker = br.get_likes_show_recent();
                s.config.likes.show_top_likers = br.get_likes_show_top();
                s.config.likes.heart_particles = br.get_likes_particles();
                s.config.likes.accent_color = br.get_likes_accent().to_string();
                s.config.likes.bg_color = br.get_likes_bg().to_string();
                s.config.likes.text_color = br.get_likes_text().to_string();
                s.config.likes.bg_opacity = br.get_likes_opacity();
                s.config.likes.font_size = br.get_likes_font_size() as u32;
                s.config.likes.border_radius = br.get_likes_radius() as u32;
                s.save_config(&w, true);
            }
        });
    }
    // Goals Hub (6 live goal cards)
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_goal_select(move |key| {
            if let Some(w) = ww.upgrade() {
                let br = w.global::<Bridge>();
                let k = key.to_string();
                br.set_goal_sel_key(key);
                if k.is_empty() {
                    return;
                }
                let s = st.borrow();
                if let Some(it) = s.config.goals.item(&k) {
                    let lbl = match k.as_str() {
                        "likes" => "Likes",
                        "followers" => "New Followers",
                        "shares" => "Shares",
                        "subscribers" => "New Subscribers",
                        "coins" => "Coins",
                        "viewers" => "Viewer Count",
                        _ => "Goal",
                    };
                    br.set_goal_sel_label(SharedString::from(lbl));
                    br.set_goal_sel_title(SharedString::from(it.title.clone()));
                    br.set_goal_sel_target(SharedString::from(it.target.to_string()));
                    br.set_goal_sel_unit(SharedString::from(it.unit.clone()));
                    br.set_goal_sel_accent(SharedString::from(it.accent_color.clone()));
                    br.set_goal_sel_bar_h(it.bar_height as i32);
                    br.set_goal_sel_use_theme(it.use_theme_color);
                    br.set_goal_sel_show_pct(it.show_percent);
                }
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_goal_save(move || {
            if let Some(w) = ww.upgrade() {
                let br = w.global::<Bridge>();
                let k = br.get_goal_sel_key().to_string();
                let mut s = st.borrow_mut();
                if let Some(it) = s.config.goals.item_mut(&k) {
                    it.title = br.get_goal_sel_title().to_string();
                    it.target = br.get_goal_sel_target().trim().parse::<u64>().unwrap_or(it.target).max(1);
                    it.unit = br.get_goal_sel_unit().to_string();
                    it.accent_color = br.get_goal_sel_accent().to_string();
                    it.bar_height = br.get_goal_sel_bar_h().clamp(14, 48) as u32;
                    it.use_theme_color = br.get_goal_sel_use_theme();
                    it.show_percent = br.get_goal_sel_show_pct();
                }
                s.save_config(&w, true);
                s.sync_goals_to_ui(&w);
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_goal_toggle_enabled(move |key, enabled| {
            if let Some(w) = ww.upgrade() {
                let k = key.to_string();
                let mut s = st.borrow_mut();
                if let Some(it) = s.config.goals.item_mut(&k) {
                    it.enabled = enabled;
                }
                let g = &s.config.goals;
                let active_n = [
                    g.followers.enabled,
                    g.shares.enabled,
                    g.subscribers.enabled,
                    g.coins.enabled,
                    g.viewers.enabled,
                ]
                .into_iter()
                .filter(|v| *v)
                .count();
                s.config.canvas.goals.h = if active_n == 0 {
                    44.0
                } else {
                    (active_n as f32) * 82.0 + ((active_n - 1) as f32) * 10.0
                };
                s.save_config(&w, false);
                s.sync_goals_to_ui(&w);
                s.sync_canvas_to_ui(&w);
            }
        });
    }
    {
        let st = store.clone();
        b.on_goal_adjust(move |key, delta| {
            let k = key.to_string();
            let d = delta as i64;
            let c = st.borrow().ctx_core.clone();
            st.borrow().rt.spawn(async move {
                let (msg_opt, likes_msg) = {
                    let cfg = c.config.read().await;
                    let mut s = c.state.write().await;
                    match k.as_str() {
                        "likes" => {
                            let next = (s.like_count as i64).saturating_add(d).max(0) as u64;
                            s.like_count = next;
                            (None, Some(WsMessage::Likes {
                                total: next,
                                delta: if d > 0 { d as u64 } else { 0 },
                                goal: cfg.likes.goal,
                                recent_liker: s.recent_liker.clone(),
                                top_likers: s.top_likers.clone(),
                                viewer_count: s.viewer_count,
                            }))
                        }
                        "followers" => {
                            let next = (s.counters.follows as i64).saturating_add(d).max(0) as u64;
                            s.counters.follows = next;
                            (Some(WsMessage::Counters(s.counters.clone())), None)
                        }
                        "shares" => {
                            let next = (s.counters.shares as i64).saturating_add(d).max(0) as u64;
                            s.counters.shares = next;
                            (Some(WsMessage::Counters(s.counters.clone())), None)
                        }
                        "subscribers" => {
                            let next = (s.counters.subscribes as i64).saturating_add(d).max(0) as u64;
                            s.counters.subscribes = next;
                            (Some(WsMessage::Counters(s.counters.clone())), None)
                        }
                        "coins" => {
                            let next = (s.counters.diamonds as i64).saturating_add(d).max(0) as u64;
                            s.counters.diamonds = next;
                            (Some(WsMessage::Counters(s.counters.clone())), None)
                        }
                        "viewers" => {
                            let next = (s.viewer_count as i64).saturating_add(d).max(0) as u64;
                            s.viewer_count = next;
                            (None, Some(WsMessage::Likes {
                                total: s.like_count,
                                delta: 0,
                                goal: cfg.likes.goal,
                                recent_liker: s.recent_liker.clone(),
                                top_likers: s.top_likers.clone(),
                                viewer_count: next,
                            }))
                        }
                        _ => (None, None),
                    }
                };
                if let Some(m) = msg_opt { c.broadcast(m); }
                if let Some(m) = likes_msg { c.broadcast(m); }
                c.persist_session().await;
            });
        });
    }
    {
        let st = store.clone();
        b.on_goal_reset(move |key| {
            let k = key.to_string();
            let c = st.borrow().ctx_core.clone();
            st.borrow().rt.spawn(async move {
                let (msg_opt, likes_msg) = {
                    let cfg = c.config.read().await;
                    let mut s = c.state.write().await;
                    match k.as_str() {
                        "likes" => {
                            s.like_count = 0;
                            s.last_tiktok_total_likes = 0;
                            s.clear_all_likers();
                            (None, Some(WsMessage::Likes {
                                total: 0,
                                delta: 0,
                                goal: cfg.likes.goal,
                                recent_liker: None,
                                top_likers: Vec::new(),
                                viewer_count: s.viewer_count,
                            }))
                        }
                        "followers" => { s.counters.follows = 0; (Some(WsMessage::Counters(s.counters.clone())), None) }
                        "shares" => { s.counters.shares = 0; (Some(WsMessage::Counters(s.counters.clone())), None) }
                        "subscribers" => { s.counters.subscribes = 0; (Some(WsMessage::Counters(s.counters.clone())), None) }
                        "coins" => { s.counters.diamonds = 0; (Some(WsMessage::Counters(s.counters.clone())), None) }
                        "viewers" => {
                            s.viewer_count = 0;
                            (None, Some(WsMessage::Likes {
                                total: s.like_count,
                                delta: 0,
                                goal: cfg.likes.goal,
                                recent_liker: s.recent_liker.clone(),
                                top_likers: s.top_likers.clone(),
                                viewer_count: 0,
                            }))
                        }
                        _ => (None, None),
                    }
                };
                if let Some(m) = msg_opt { c.broadcast(m); }
                if let Some(m) = likes_msg { c.broadcast(m); }
                c.persist_session().await;
            });
        });
    }
    // Alerts
    {
        let st = store.clone();
        b.on_alerts_skip(move || { let tx = st.borrow().ctx_core.alert_tx.clone(); st.borrow().rt.spawn(async move { let _ = tx.send(AlertQueueCommand::SkipCurrent).await; }); });
    }
    {
        let st = store.clone();
        b.on_alerts_clear(move || { let tx = st.borrow().ctx_core.alert_tx.clone(); st.borrow().rt.spawn(async move { let _ = tx.send(AlertQueueCommand::ClearAll).await; }); });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_alert_rule_changed(move |key, enabled, tpl, dur, acc, snd, vol, tts, tts_tpl, min_d| {
            let mut s = st.borrow_mut();
            let en = s.is_en();
            let (row_idx, title) = match key.as_str() {
                "join" => (0usize, if en { "Joined Live" } else { "Bergabung (Join)" }),
                "follow" => (1usize, if en { "New Follow" } else { "Follow Baru" }),
                "share" => (2usize, "Share Live"),
                _ => (3usize, if en { "General Gift" } else { "Gift Umum" }),
            };
            let rule = match key.as_str() {
                "join" => &mut s.config.alerts.join,
                "follow" => &mut s.config.alerts.follow,
                "share" => &mut s.config.alerts.share,
                _ => &mut s.config.alerts.gift,
            };
            rule.enabled = enabled;
            rule.template = tpl.to_string();
            rule.duration_ms = dur.parse().unwrap_or(4200);
            rule.accent_color = acc.to_string();
            rule.sound_enabled = snd;
            rule.sound_volume = vol;
            rule.tts_enabled = tts;
            rule.tts_template = tts_tpl.to_string();
            rule.min_diamonds = min_d.parse().unwrap_or(0);
            let has_custom_sound = rule.sound_file.is_some();
            if let Some(w) = ww.upgrade() {
                let model = w.global::<Bridge>().get_alert_rules();
                if row_idx < model.row_count() {
                    model.set_row_data(row_idx, AlertRuleData {
                        key: key.clone(),
                        title: SharedString::from(title),
                        enabled,
                        template: tpl,
                        duration_ms: dur,
                        accent: acc,
                        sound_enabled: snd,
                        sound_volume: vol,
                        has_custom_sound,
                        tts_enabled: tts,
                        tts_template: tts_tpl,
                        min_diamonds: min_d,
                    });
                }
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_alert_pick_sound(move |key| {
            if let Some(path) = rfd::FileDialog::new().add_filter("Audio", &["mp3", "wav", "ogg", "m4a"]).pick_file() {
                if let Ok(bytes) = std::fs::read(&path) {
                    let fname = path.file_name().and_then(|x| x.to_str()).unwrap_or("sound.mp3");
                    let mut s = st.borrow_mut();
                    match validate_and_save_asset(&s.data_dir, AssetKind::Sound, fname, &bytes) {
                        Ok(saved) => {
                            match key.as_str() {
                                "join" => s.config.alerts.join.sound_file = Some(saved),
                                "follow" => s.config.alerts.follow.sound_file = Some(saved),
                                "share" => s.config.alerts.share.sound_file = Some(saved),
                                _ => s.config.alerts.gift.sound_file = Some(saved),
                            }
                            if let Some(w) = ww.upgrade() { s.save_config(&w, true); }
                        }
                        Err(e) => if let Some(w) = ww.upgrade() { s.notify(&w, e, true); },
                    }
                }
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_alert_reset_sound(move |key| {
            let mut s = st.borrow_mut();
            match key.as_str() {
                "join" => s.config.alerts.join.sound_file = None,
                "follow" => s.config.alerts.follow.sound_file = None,
                "share" => s.config.alerts.share.sound_file = None,
                _ => s.config.alerts.gift.sound_file = None,
            }
            if let Some(w) = ww.upgrade() { s.save_config(&w, true); }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_save_alerts(move || {
            if let Some(w) = ww.upgrade() {
                let br = w.global::<Bridge>();
                let mut s = st.borrow_mut();
                s.config.alerts.enabled = br.get_alerts_enabled();
                s.config.alerts.show_avatar = br.get_alerts_show_avatar();
                s.config.alerts.delay_between_ms = br.get_alerts_delay_ms().parse().unwrap_or(450);
                s.config.alerts.font_size = br.get_alerts_font_size() as u32;
                s.config.alerts.bg_opacity = br.get_alerts_opacity();
                s.config.alerts.border_radius = br.get_alerts_radius() as u32;
                s.config.alerts.bg_color = br.get_alerts_bg().to_string();
                s.config.alerts.text_color = br.get_alerts_text().to_string();
                s.save_config(&w, true);
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_gift_search_changed(move |_| { if let Some(w) = ww.upgrade() { st.borrow_mut().sync_gift_dropdown(&w); } });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_refresh_gifts(move || {
            let (c, rt, tx) = { let s = st.borrow(); (s.ctx_core.clone(), s.rt.handle().clone(), s.ui_tx.clone()) };
            if let Some(w) = ww.upgrade() { w.global::<Bridge>().set_gift_refreshing(true); }
            rt.spawn(async move {
                let room_id = c.state.read().await.tiktok_room_id.clone();
                let res = gifts::refresh_catalog(&c.http_client, &c.data_dir, room_id.as_deref()).await;
                let _ = tx.send(UiEvent::GiftsRefreshed(res.map_err(|e| e.to_string())));
            });
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_add_custom_gift(move || {
            if let Some(w) = ww.upgrade() {
                let br = w.global::<Bridge>();
                let mut s = st.borrow_mut();
                let idx = br.get_new_cg_gift_idx().max(0) as usize;
                let gname = s.filtered_gift_names.get(idx).cloned().unwrap_or_else(|| br.get_new_cg_gift_name().to_string());
                if gname.trim().is_empty() { return; }
                s.config.alerts.custom_gifts.push(CustomGiftRule {
                    gift_name: gname,
                    template: br.get_new_cg_template().to_string(),
                    tts_template: br.get_new_cg_tts().to_string(),
                    ..Default::default()
                });
                s.save_config(&w, true);
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_toggle_custom_gift(move |idx, en| {
            let mut s = st.borrow_mut();
            if let Some(cg) = s.config.alerts.custom_gifts.get_mut(idx as usize) { cg.enabled = en; }
            if let Some(w) = ww.upgrade() { s.save_config(&w, false); }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_delete_custom_gift(move |idx| {
            let mut s = st.borrow_mut();
            if (idx as usize) < s.config.alerts.custom_gifts.len() {
                s.config.alerts.custom_gifts.remove(idx as usize);
            }
            if let Some(w) = ww.upgrade() { s.save_config(&w, true); }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_pick_custom_gift_sound(move |idx| {
            if let Some(path) = rfd::FileDialog::new().add_filter("Audio", &["mp3", "wav", "ogg", "m4a"]).pick_file() {
                if let Ok(bytes) = std::fs::read(&path) {
                    let fname = path.file_name().and_then(|x| x.to_str()).unwrap_or("gift.mp3");
                    let mut s = st.borrow_mut();
                    if let Ok(saved) = validate_and_save_asset(&s.data_dir, AssetKind::Sound, fname, &bytes) {
                        if let Some(cg) = s.config.alerts.custom_gifts.get_mut(idx as usize) { cg.sound_file = Some(saved); }
                        if let Some(w) = ww.upgrade() { s.save_config(&w, true); }
                    }
                }
            }
        });
    }
    // Avatar
    {
        let st = store.clone();
        b.on_avatar_test_talk(move || { let c = st.borrow().ctx_core.clone(); st.borrow().rt.spawn(async move { forminge_core::audio::trigger_test_talk(c, 2000).await; }); });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_refresh_audio_devices(move || {
            let mut s = st.borrow_mut();
            s.mic_devices = forminge_core::audio::list_input_devices();
            let (outs, _) = forminge_core::audio::list_output_devices();
            s.output_devices = outs;
            if let Some(w) = ww.upgrade() { s.sync_device_models(&w); s.notify(&w, "Perangkat audio diperbarui", false); }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_avatar_pick_idle(move || {
            if let Some(path) = rfd::FileDialog::new().add_filter("Images", &["png", "jpg", "jpeg", "webp", "gif"]).pick_file() {
                if let Ok(bytes) = std::fs::read(&path) {
                    let fname = path.file_name().and_then(|x| x.to_str()).unwrap_or("idle.png");
                    let mut s = st.borrow_mut();
                    if let Ok(saved) = validate_and_save_asset(&s.data_dir, AssetKind::Image, fname, &bytes) {
                        s.custom_avatar_cache.remove(&saved);
                        s.config.avatar.idle_image = Some(saved);
                        if let Some(w) = ww.upgrade() { s.save_config(&w, true); }
                    }
                }
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_avatar_pick_talking(move || {
            if let Some(path) = rfd::FileDialog::new().add_filter("Images", &["png", "jpg", "jpeg", "webp", "gif"]).pick_file() {
                if let Ok(bytes) = std::fs::read(&path) {
                    let fname = path.file_name().and_then(|x| x.to_str()).unwrap_or("talk.png");
                    let mut s = st.borrow_mut();
                    if let Ok(saved) = validate_and_save_asset(&s.data_dir, AssetKind::Image, fname, &bytes) {
                        s.custom_avatar_cache.remove(&saved);
                        s.config.avatar.talking_image = Some(saved);
                        if let Some(w) = ww.upgrade() { s.save_config(&w, true); }
                    }
                }
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_avatar_reset_images(move || {
            let mut s = st.borrow_mut();
            s.config.avatar.idle_image = None;
            s.config.avatar.talking_image = None;
            if let Some(w) = ww.upgrade() { s.save_config(&w, true); }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_save_avatar(move || {
            if let Some(w) = ww.upgrade() {
                let br = w.global::<Bridge>();
                let mut s = st.borrow_mut();
                let mi = br.get_avatar_mic_idx();
                s.config.avatar.mic_device = if mi <= 0 { None } else { s.mic_devices.get((mi - 1) as usize).cloned() };
                s.config.avatar.threshold = br.get_avatar_threshold();
                s.config.avatar.gain = br.get_avatar_gain();
                s.config.avatar.bounce_px = br.get_avatar_bounce_px() as u32;
                s.config.avatar.bounce_enabled = br.get_avatar_bounce_enabled();
                s.config.avatar.glow_enabled = br.get_avatar_glow_enabled();
                s.config.avatar.dim_when_idle = br.get_avatar_dim_idle();
                s.config.avatar.flip_x = br.get_avatar_flip_x();
                s.config.avatar.show_name_tag = br.get_avatar_show_name();
                s.config.avatar.name_tag = br.get_avatar_name_tag().to_string();
                s.save_config(&w, true);
            }
        });
    }
    // Valorant
    {
        let st = store.clone();
        b.on_val_match(move |act| {
            let c = st.borrow().ctx_core.clone();
            let a = act.to_string();
            st.borrow().rt.spawn(async move {
                let out = {
                    let mut rs = c.state.write().await;
                    match a.as_str() {
                        "win" => { rs.valorant.session_wins += 1; rs.valorant.session_rr_delta += 18; rs.valorant.rr = (rs.valorant.rr + 18).clamp(0, 999); rs.valorant.status = "ok".into(); }
                        "loss" => { rs.valorant.session_losses += 1; rs.valorant.session_rr_delta -= 16; rs.valorant.rr = (rs.valorant.rr - 16).max(0); rs.valorant.status = "ok".into(); }
                        _ => { rs.valorant.session_wins = 0; rs.valorant.session_losses = 0; rs.valorant.session_rr_delta = 0; }
                    }
                    rs.valorant.clone()
                };
                c.broadcast(WsMessage::Valorant(out));
                c.persist_session().await;
            });
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_val_apply_manual(move || {
            if let Some(w) = ww.upgrade() {
                let br = w.global::<Bridge>();
                let (tid, tname) = VAL_TIERS.get(br.get_val_edit_tier_idx().max(0) as usize).copied().unwrap_or((0, "Unranked"));
                let rr = br.get_val_edit_rr().parse().unwrap_or(0);
                let c = st.borrow().ctx_core.clone();
                st.borrow().rt.spawn(async move {
                    let out = {
                        let mut rs = c.state.write().await;
                        rs.valorant.tier_id = tid; rs.valorant.tier_name = tname.to_string(); rs.valorant.rr = rr;
                        rs.valorant.icon_url = format!("/api/valorant/badge/{tid}"); rs.valorant.status = "ok".into();
                        rs.valorant.clone()
                    };
                    c.broadcast(WsMessage::Valorant(out));
                    c.persist_session().await;
                });
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_val_refresh_api(move || {
            if let Some(w) = ww.upgrade() {
                let c = st.borrow().ctx_core.clone();
                st.borrow().rt.spawn(async move { let _ = forminge_core::valorant::fetch_and_update_valorant(&c).await; });
                st.borrow_mut().notify(&w, "Menyinkronkan rank Valorant...", false);
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_save_valorant(move || {
            if let Some(w) = ww.upgrade() {
                let br = w.global::<Bridge>();
                let mut s = st.borrow_mut();
                s.config.valorant.riot_name = br.get_val_riot_name().to_string();
                s.config.valorant.riot_tag = br.get_val_riot_tag().to_string();
                s.config.valorant.region = REGIONS.get(br.get_val_region_idx().max(0) as usize).copied().unwrap_or("ap").to_string();
                s.config.valorant.api_key = br.get_val_api_key().to_string();
                s.config.valorant.auto_poll = br.get_val_auto_poll();
                s.config.valorant.accent_color = br.get_val_accent().to_string();
                s.config.valorant.bg_color = br.get_val_bg().to_string();
                s.config.valorant.text_color = br.get_val_text().to_string();
                s.config.valorant.bg_opacity = br.get_val_opacity();
                s.save_config(&w, true);
            }
        });
    }
    // MLBB
    {
        let st = store.clone();
        b.on_mlbb_match(move |act| {
            let c = st.borrow().ctx_core.clone();
            let a = act.to_string();
            st.borrow().rt.spawn(async move {
                let out = {
                    let mut rs = c.state.write().await;
                    match a.as_str() {
                        "win1" => apply_match_result(&mut rs.mlbb, true, 1),
                        "win2" => apply_match_result(&mut rs.mlbb, true, 2),
                        "loss1" => apply_match_result(&mut rs.mlbb, false, 1),
                        "undo_win" => rs.mlbb.session_wins = rs.mlbb.session_wins.saturating_sub(1),
                        "undo_loss" => rs.mlbb.session_losses = rs.mlbb.session_losses.saturating_sub(1),
                        _ => { rs.mlbb.session_wins = 0; rs.mlbb.session_losses = 0; rs.mlbb.session_star_delta = 0; }
                    }
                    rs.mlbb.clone()
                };
                c.broadcast(WsMessage::Mlbb(out));
                c.persist_session().await;
            });
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_mlbb_apply_manual(move || {
            if let Some(w) = ww.upgrade() {
                let br = w.global::<Bridge>();
                let tier = br.get_mlbb_edit_tier_idx().clamp(0, 9) as u32;
                let div = if tier >= 6 { None } else { DIVISIONS.get(br.get_mlbb_edit_div_idx().max(0) as usize).map(|d| (*d).to_string()) };
                let stars: i32 = br.get_mlbb_edit_stars().parse().unwrap_or(0);
                let target: i32 = br.get_mlbb_edit_target().parse().unwrap_or(1000).clamp(1, 100_000);
                let wins: u32 = br.get_mlbb_edit_wins().parse().unwrap_or(0);
                let losses: u32 = br.get_mlbb_edit_losses().parse().unwrap_or(0);
                let peak = Some(br.get_mlbb_edit_peak().to_string());
                let mut s = st.borrow_mut();
                s.config.mlbb.target_stars = target;
                set_manual_rank(&mut s.state.mlbb, tier, div.clone(), stars, peak.clone());
                set_manual_wl(&mut s.state.mlbb, Some(wins), Some(losses), None);
                s.sync_mlbb_to_ui(&w, true);
                let c = s.ctx_core.clone();
                s.rt.spawn(async move {
                    let out = {
                        let mut rs = c.state.write().await;
                        set_manual_rank(&mut rs.mlbb, tier, div, stars, peak);
                        set_manual_wl(&mut rs.mlbb, Some(wins), Some(losses), None);
                        rs.mlbb.clone()
                    };
                    c.broadcast(WsMessage::Mlbb(out));
                    c.persist_session().await;
                });
                s.save_config(&w, true);
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_mlbb_load_sample(move || {
            if let Some(w) = ww.upgrade() {
                let mut s = st.borrow_mut();
                s.config.mlbb.target_stars = 1000;
                set_manual_rank(&mut s.state.mlbb, 9, None, 500, Some("Mythical Immortal".into()));
                set_manual_wl(&mut s.state.mlbb, Some(128), Some(72), Some(56));
                let c = s.ctx_core.clone();
                s.rt.spawn(async move {
                    let out = {
                        let mut rs = c.state.write().await;
                        set_manual_rank(&mut rs.mlbb, 9, None, 500, Some("Mythical Immortal".into()));
                        set_manual_wl(&mut rs.mlbb, Some(128), Some(72), Some(56));
                        rs.mlbb.clone()
                    };
                    c.broadcast(WsMessage::Mlbb(out));
                    c.persist_session().await;
                });
                s.save_config(&w, true);
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_mlbb_preset_gold(move || {
            if let Some(w) = ww.upgrade() {
                let mut s = st.borrow_mut();
                s.config.themes.mlbb = "flork-mono".into();
                s.config.mlbb.bg_color = "#0e1526".into();
                s.config.mlbb.accent_color = "#f5c84b".into();
                s.config.mlbb.text_color = "#ffffff".into();
                s.config.mlbb.bg_opacity = 0.96;
                s.config.mlbb.border_radius = 18;
                s.save_config(&w, true);
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_mlbb_preset_transparent(move || {
            if let Some(w) = ww.upgrade() {
                let mut s = st.borrow_mut();
                s.config.themes.mlbb = "transparent-minimal".into();
                s.config.mlbb.bg_opacity = 0.0;
                s.save_config(&w, true);
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_mlbb_move_to_canvas(move || {
            if let Some(w) = ww.upgrade() {
                let mut s = st.borrow_mut();
                s.config.canvas.mlbb.visible = true;
                w.global::<Bridge>().set_canvas_selected(SharedString::from("mlbb"));
                w.global::<Bridge>().set_active_page(7);
                s.save_config(&w, false);
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_mlbb_sync_now(move || {
            if let Some(w) = ww.upgrade() {
                let br = w.global::<Bridge>();
                br.set_mlbb_syncing(true);
                let mut s = st.borrow_mut();
                s.config.mlbb.nickname = br.get_mlbb_nickname().to_string();
                s.config.mlbb.role_id = br.get_mlbb_role_id().to_string();
                s.config.mlbb.server_id = br.get_mlbb_server_id().to_string();
                s.config.mlbb.sync_url = br.get_mlbb_sync_url().to_string();
                s.save_config(&w, false);
                let c = s.ctx_core.clone();
                let tx = s.ui_tx.clone();
                s.rt.spawn(async move {
                    let out = forminge_core::mlbb::sync_mlbb(&c).await;
                    let _ = tx.send(UiEvent::MlbbSynced(out));
                });
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_mlbb_send_otp(move || {
            if let Some(w) = ww.upgrade() {
                let br = w.global::<Bridge>();
                let rid = br.get_mlbb_role_id().to_string();
                let zid = br.get_mlbb_server_id().to_string();
                br.set_mlbb_syncing(true);
                let mut s = st.borrow_mut();
                s.config.mlbb.role_id = rid.clone();
                s.config.mlbb.server_id = zid.clone();
                s.save_config(&w, false);
                let c = s.ctx_core.clone();
                let tx = s.ui_tx.clone();
                s.rt.spawn(async move {
                    let res = forminge_core::mlbb::send_otp_code(&c, &rid, &zid).await;
                    let _ = tx.send(UiEvent::MlbbOtpSent(res));
                });
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_mlbb_login_otp(move || {
            if let Some(w) = ww.upgrade() {
                let br = w.global::<Bridge>();
                let rid = br.get_mlbb_role_id().to_string();
                let zid = br.get_mlbb_server_id().to_string();
                let code = br.get_mlbb_otp_code().to_string();
                br.set_mlbb_syncing(true);
                let s = st.borrow();
                let c = s.ctx_core.clone();
                let tx = s.ui_tx.clone();
                s.rt.spawn(async move {
                    let res = forminge_core::mlbb::login_with_otp(&c, &rid, &zid, &code).await;
                    let _ = tx.send(UiEvent::MlbbAuthDone(res));
                });
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_mlbb_logout_otp(move || {
            if let Some(w) = ww.upgrade() {
                w.global::<Bridge>().set_mlbb_syncing(true);
                let mut s = st.borrow_mut();
                s.config.mlbb.auth_jwt.clear();
                s.state.mlbb.auth_logged_in = false;
                let c = s.ctx_core.clone();
                let tx = s.ui_tx.clone();
                s.rt.spawn(async move {
                    let out = forminge_core::mlbb::logout_mlbb(&c).await;
                    let _ = tx.send(UiEvent::MlbbSynced(out));
                });
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_save_mlbb(move || {
            if let Some(w) = ww.upgrade() {
                let br = w.global::<Bridge>();
                let mut s = st.borrow_mut();
                s.config.mlbb.nickname = br.get_mlbb_nickname().to_string();
                s.config.mlbb.role_id = br.get_mlbb_role_id().to_string();
                s.config.mlbb.server_id = br.get_mlbb_server_id().to_string();
                s.config.mlbb.sync_url = br.get_mlbb_sync_url().to_string();
                s.config.mlbb.target_stars = br.get_mlbb_edit_target().parse().unwrap_or(1000);
                s.config.mlbb.font_family = FONTS.get(br.get_mlbb_font_idx().max(0) as usize).copied().unwrap_or("default").to_string();
                s.config.mlbb.layout = LAYOUTS.get(br.get_mlbb_layout_idx().max(0) as usize).copied().unwrap_or("card").to_string();
                s.config.mlbb.scale = br.get_mlbb_scale();
                s.config.mlbb.font_size = br.get_mlbb_font_size() as u32;
                s.config.mlbb.border_radius = br.get_mlbb_radius() as u32;
                s.config.mlbb.bg_opacity = br.get_mlbb_opacity();
                s.config.mlbb.accent_color = br.get_mlbb_accent().to_string();
                s.config.mlbb.bg_color = br.get_mlbb_bg().to_string();
                s.config.mlbb.text_color = br.get_mlbb_text().to_string();
                s.config.mlbb.show_rank_icon = br.get_mlbb_show_icon();
                s.config.mlbb.show_stars = br.get_mlbb_show_stars();
                s.config.mlbb.show_star_target = br.get_mlbb_show_target();
                s.config.mlbb.show_star_bar = br.get_mlbb_show_bar();
                s.config.mlbb.show_wl = br.get_mlbb_show_wl();
                s.config.canvas.mlbb.visible = br.get_mlbb_in_canvas();
                s.save_config(&w, true);
            }
        });
    }
    // Canvas Studio
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_canvas_set_res(move |idx| {
            if let Some(w) = ww.upgrade() {
                let (cw, ch, ori) = match idx {
                    1 => (1280, 720, "landscape"), 2 => (1080, 1920, "portrait"),
                    3 => (720, 1280, "portrait"), _ => (1920, 1080, "landscape"),
                };
                let mut s = st.borrow_mut();
                s.config.canvas.width = cw; s.config.canvas.height = ch; s.config.canvas.orientation = ori.into();
                w.global::<Bridge>().set_canvas_dirty(true);
                s.sync_canvas_to_ui(&w);
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_canvas_fit(move || {
            if let Some(w) = ww.upgrade() {
                let s = st.borrow();
                let z = (960.0 / s.config.canvas.width.max(320) as f32).min(470.0 / s.config.canvas.height.max(320) as f32).clamp(0.2, 0.75);
                w.global::<Bridge>().set_canvas_zoom(z);
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_canvas_select(move |key| {
            if let Some(w) = ww.upgrade() {
                w.global::<Bridge>().set_canvas_selected(key);
                st.borrow().sync_canvas_to_ui(&w);
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_canvas_drag_move(move |key, nx_raw, ny_raw| {
            if let Some(w) = ww.upgrade() {
                let mut s = st.borrow_mut();
                let cw = s.config.canvas.width as f32;
                let ch = s.config.canvas.height as f32;
                let it = canvas_item_ref(&s.config.canvas, &key).clone();
                let ww_px = it.w * it.scale;
                let wh_px = it.h * it.scale;
                let mut nx = nx_raw.clamp(-cw * 0.25, cw);
                let mut ny = ny_raw.clamp(-ch * 0.25, ch);
                let mut sx = None; let mut sy = None;
                for (cand, off) in [(cw * 0.5, ww_px * 0.5), (0.0, 0.0), (cw, ww_px), (32.0, 0.0), (cw - 32.0, ww_px)] {
                    if ((nx + off) - cand).abs() <= 14.0 { nx = cand - off; sx = Some(cand); break; }
                }
                for (cand, off) in [(ch * 0.5, wh_px * 0.5), (0.0, 0.0), (ch, wh_px), (32.0, 0.0), (ch - 32.0, wh_px)] {
                    if ((ny + off) - cand).abs() <= 14.0 { ny = cand - off; sy = Some(cand); break; }
                }
                let m = canvas_item_mut(&mut s.config.canvas, &key);
                m.x = nx.round(); m.y = ny.round();
                s.snap_x = sx; s.snap_y = sy;
                w.global::<Bridge>().set_canvas_dirty(true);
                s.sync_canvas_to_ui(&w);
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_canvas_drag_end(move || {
            let mut s = st.borrow_mut();
            s.snap_x = None; s.snap_y = None;
            if let Some(w) = ww.upgrade() { s.sync_canvas_to_ui(&w); }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_canvas_resize(move |key, nw, nh| {
            if let Some(w) = ww.upgrade() {
                let mut s = st.borrow_mut();
                let cw = s.config.canvas.width as f32; let ch = s.config.canvas.height as f32;
                let m = canvas_item_mut(&mut s.config.canvas, &key);
                m.w = nw.clamp(120.0, cw).round(); m.h = nh.clamp(60.0, ch).round();
                w.global::<Bridge>().set_canvas_dirty(true);
                s.sync_canvas_to_ui(&w);
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_canvas_apply_inspector(move || {
            if let Some(w) = ww.upgrade() {
                let br = w.global::<Bridge>();
                let key = br.get_canvas_selected().to_string();
                let mut s = st.borrow_mut();
                let m = canvas_item_mut(&mut s.config.canvas, &key);
                m.x = br.get_cv_sel_x().parse().unwrap_or(m.x);
                m.y = br.get_cv_sel_y().parse().unwrap_or(m.y);
                m.w = br.get_cv_sel_w().parse().unwrap_or(m.w);
                m.h = br.get_cv_sel_h().parse().unwrap_or(m.h);
                m.scale = br.get_cv_sel_scale();
                if let Ok(deg) = br.get_cv_sel_rot_text().trim().parse::<f32>() {
                    if deg.is_finite() {
                        m.rotation = deg.rem_euclid(360.0);
                    }
                }
                br.set_canvas_dirty(true);
                s.sync_canvas_to_ui(&w);
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_canvas_apply_res(move || {
            if let Some(w) = ww.upgrade() {
                let br = w.global::<Bridge>();
                let mut s = st.borrow_mut();
                let cw = br.get_canvas_w_input().trim().parse::<u32>().unwrap_or(s.config.canvas.width).clamp(320, 3840);
                let ch = br.get_canvas_h_input().trim().parse::<u32>().unwrap_or(s.config.canvas.height).clamp(320, 3840);
                s.config.canvas.width = cw;
                s.config.canvas.height = ch;
                s.config.canvas.orientation = if cw >= ch { "landscape".into() } else { "portrait".into() };
                br.set_canvas_dirty(true);
                s.sync_canvas_to_ui(&w);
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_canvas_toggle_flip_x(move || {
            if let Some(w) = ww.upgrade() {
                let br = w.global::<Bridge>();
                let key = br.get_canvas_selected().to_string();
                let mut s = st.borrow_mut();
                let m = canvas_item_mut(&mut s.config.canvas, &key);
                m.flip_x = !m.flip_x;
                br.set_canvas_dirty(true);
                s.sync_canvas_to_ui(&w);
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_canvas_toggle_flip_y(move || {
            if let Some(w) = ww.upgrade() {
                let br = w.global::<Bridge>();
                let key = br.get_canvas_selected().to_string();
                let mut s = st.borrow_mut();
                let m = canvas_item_mut(&mut s.config.canvas, &key);
                m.flip_y = !m.flip_y;
                br.set_canvas_dirty(true);
                s.sync_canvas_to_ui(&w);
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_canvas_rotate_by(move |delta| {
            if let Some(w) = ww.upgrade() {
                let br = w.global::<Bridge>();
                let key = br.get_canvas_selected().to_string();
                let mut s = st.borrow_mut();
                let m = canvas_item_mut(&mut s.config.canvas, &key);
                let cur = if m.rotation.is_finite() { m.rotation } else { 0.0 };
                let d = if delta.is_finite() { delta } else { 0.0 };
                m.rotation = (cur + d).rem_euclid(360.0);
                br.set_canvas_dirty(true);
                s.sync_canvas_to_ui(&w);
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_canvas_set_rot(move |deg| {
            if let Some(w) = ww.upgrade() {
                let br = w.global::<Bridge>();
                let key = br.get_canvas_selected().to_string();
                let mut s = st.borrow_mut();
                let m = canvas_item_mut(&mut s.config.canvas, &key);
                m.rotation = if deg.is_finite() { deg.rem_euclid(360.0) } else { 0.0 };
                br.set_canvas_dirty(true);
                s.sync_canvas_to_ui(&w);
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_canvas_reset_transform(move || {
            if let Some(w) = ww.upgrade() {
                let br = w.global::<Bridge>();
                let key = br.get_canvas_selected().to_string();
                let mut s = st.borrow_mut();
                let m = canvas_item_mut(&mut s.config.canvas, &key);
                m.flip_x = false;
                m.flip_y = false;
                m.rotation = 0.0;
                br.set_canvas_dirty(true);
                s.sync_canvas_to_ui(&w);
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_canvas_center_selected(move || {
            if let Some(w) = ww.upgrade() {
                let br = w.global::<Bridge>();
                let key = br.get_canvas_selected().to_string();
                let mut s = st.borrow_mut();
                let cw = s.config.canvas.width as f32;
                let ch = s.config.canvas.height as f32;
                let m = canvas_item_mut(&mut s.config.canvas, &key);
                m.x = ((cw - m.w * m.scale) * 0.5).round();
                m.y = ((ch - m.h * m.scale) * 0.5).round();
                br.set_canvas_dirty(true);
                s.sync_canvas_to_ui(&w);
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_canvas_hide_selected(move || {
            if let Some(w) = ww.upgrade() {
                let br = w.global::<Bridge>();
                let key = br.get_canvas_selected().to_string();
                let mut s = st.borrow_mut();
                canvas_item_mut(&mut s.config.canvas, &key).visible = false;
                br.set_canvas_dirty(true);
                s.sync_canvas_to_ui(&w);
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_canvas_save_profile(move || {
            if let Some(w) = ww.upgrade() {
                let br = w.global::<Bridge>();
                let mut s = st.borrow_mut();
                sync_canvas_vis_from_bridge(&mut s.config.canvas, &br);
                if s.config.canvas_profiles.len() >= 24 {
                    br.set_toast_text(SharedString::from("Maksimal 24 profil layout"));
                    br.set_toast_is_error(true);
                    br.set_toast_visible(true);
                    return;
                }
                let raw_name = br.get_canvas_profile_name_input().trim().to_string();
                let name = if raw_name.is_empty() {
                    format!("Profil {} ({}×{})", s.config.canvas_profiles.len() + 1, s.config.canvas.width, s.config.canvas.height)
                } else {
                    raw_name.chars().take(48).collect()
                };
                let prof = CanvasProfile {
                    id: format!("prof-{}", Utc::now().timestamp_millis()),
                    name: name.clone(),
                    canvas: s.config.canvas.clone(),
                };
                s.config.canvas_profiles.push(prof);
                let new_idx = s.config.canvas_profiles.len() as i32;
                br.set_canvas_profile_idx(new_idx);
                br.set_canvas_profile_name_input(SharedString::from(name));
                br.set_canvas_dirty(false);
                s.sync_canvas_to_ui(&w);
                s.save_config(&w, true);
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_canvas_load_profile(move |idx| {
            if idx <= 0 {
                return;
            }
            if let Some(w) = ww.upgrade() {
                let br = w.global::<Bridge>();
                let mut s = st.borrow_mut();
                if let Some(prof) = s.config.canvas_profiles.get((idx - 1) as usize).cloned() {
                    s.config.canvas = prof.canvas;
                    br.set_canvas_profile_idx(idx);
                    br.set_canvas_profile_name_input(SharedString::from(prof.name));
                    br.set_canvas_dirty(false);
                    s.sync_canvas_to_ui(&w);
                    s.save_config(&w, true);
                }
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_canvas_update_profile(move || {
            if let Some(w) = ww.upgrade() {
                let br = w.global::<Bridge>();
                let idx = br.get_canvas_profile_idx();
                let mut s = st.borrow_mut();
                sync_canvas_vis_from_bridge(&mut s.config.canvas, &br);
                if idx >= 1 && ((idx - 1) as usize) < s.config.canvas_profiles.len() {
                    let canvas_snapshot = s.config.canvas.clone();
                    let raw_name = br.get_canvas_profile_name_input().trim().to_string();
                    let prof = &mut s.config.canvas_profiles[(idx - 1) as usize];
                    prof.canvas = canvas_snapshot;
                    if !raw_name.is_empty() {
                        prof.name = raw_name.chars().take(48).collect();
                    }
                    let final_name = prof.name.clone();
                    br.set_canvas_profile_name_input(SharedString::from(final_name));
                    br.set_canvas_dirty(false);
                    s.sync_canvas_to_ui(&w);
                    s.save_config(&w, true);
                } else {
                    if s.config.canvas_profiles.len() >= 24 {
                        br.set_toast_text(SharedString::from("Maksimal 24 profil layout"));
                    br.set_toast_is_error(true);
                        br.set_toast_visible(true);
                        return;
                    }
                    let raw_name = br.get_canvas_profile_name_input().trim().to_string();
                    let name = if raw_name.is_empty() {
                        format!("Profil {} ({}×{})", s.config.canvas_profiles.len() + 1, s.config.canvas.width, s.config.canvas.height)
                    } else {
                        raw_name.chars().take(48).collect()
                    };
                    let prof = CanvasProfile {
                        id: format!("prof-{}", Utc::now().timestamp_millis()),
                        name: name.clone(),
                        canvas: s.config.canvas.clone(),
                    };
                    s.config.canvas_profiles.push(prof);
                    br.set_canvas_profile_idx(s.config.canvas_profiles.len() as i32);
                    br.set_canvas_profile_name_input(SharedString::from(name));
                    br.set_canvas_dirty(false);
                    s.sync_canvas_to_ui(&w);
                    s.save_config(&w, true);
                }
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_canvas_delete_profile(move || {
            if let Some(w) = ww.upgrade() {
                let br = w.global::<Bridge>();
                let idx = br.get_canvas_profile_idx();
                if idx <= 0 {
                    return;
                }
                let mut s = st.borrow_mut();
                if ((idx - 1) as usize) < s.config.canvas_profiles.len() {
                    s.config.canvas_profiles.remove((idx - 1) as usize);
                    br.set_canvas_profile_idx(0);
                    br.set_canvas_profile_name_input(SharedString::default());
                    s.sync_canvas_to_ui(&w);
                    s.save_config(&w, true);
                }
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_save_canvas(move || {
            if let Some(w) = ww.upgrade() {
                let br = w.global::<Bridge>();
                let mut s = st.borrow_mut();
                sync_canvas_vis_from_bridge(&mut s.config.canvas, &br);
                br.set_canvas_dirty(false);
                s.save_config(&w, true);
            }
        });
    }
    // Music & Song Request (Built-in Player + Aeri Auto-Sync)
    {
        let st = store.clone();
        b.on_music_reconnect(move || {
            let c = st.borrow().ctx_core.clone();
            let v = *c.aeri_reload_tx.borrow();
            let _ = c.aeri_reload_tx.send(v.wrapping_add(1));
        });
    }
    {
        let st = store.clone();
        b.on_music_control(move |act| {
            let c = st.borrow().ctx_core.clone();
            let action = act.to_string();
            st.borrow().rt.spawn(async move {
                let connected = c.state.read().await.music.aeri_connected;
                if !connected {
                    let _ = forminge_core::aeri::handle_builtin_control(&c, &action, None).await;
                    return;
                }
                use forminge_core::aeri::AeriCommand;
                let cmd = match action.as_str() {
                    "toggle" => AeriCommand::Toggle,
                    "next" => AeriCommand::Next,
                    "prev" => AeriCommand::Prev,
                    "shuffle" => AeriCommand::Shuffle,
                    "repeat" => AeriCommand::Repeat,
                    "like" => AeriCommand::Like,
                    "dislike" => AeriCommand::Dislike,
                    _ => return,
                };
                let _ = c.aeri_cmd_tx.send(cmd).await;
            });
        });
    }
    {
        let st = store.clone();
        b.on_music_set_volume(move |vol| {
            let c = st.borrow().ctx_core.clone();
            let v = vol.clamp(0.0, 1.0);
            st.borrow().rt.spawn(async move {
                let connected = c.state.read().await.music.aeri_connected;
                if connected {
                    let _ = c.aeri_cmd_tx.send(forminge_core::aeri::AeriCommand::SetVolume(v)).await;
                } else {
                    let _ = forminge_core::aeri::handle_builtin_control(&c, "volume", Some(v as f64)).await;
                }
            });
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_music_search_songs(move || {
            if let Some(w) = ww.upgrade() {
                let q = w.global::<Bridge>().get_music_req_input().to_string();
                if q.trim().is_empty() { return; }
                w.global::<Bridge>().set_music_searching(true);
                let (c, tx) = { let s = st.borrow(); (s.ctx_core.clone(), s.ui_tx.clone()) };
                st.borrow().rt.spawn(async move {
                    let max_dur = c.config.read().await.music.max_duration_secs;
                    let res = if forminge_core::music_resolver::extract_youtube_video_id(&q).is_some()
                        || forminge_core::music_resolver::extract_spotify_track_id(&q).is_some()
                    {
                        let cache = forminge_core::music_resolver::SearchCache::default();
                        forminge_core::music_resolver::resolve_request_query(&c.http_client, &cache, &q, max_dur)
                            .await
                            .map(|t| vec![t])
                    } else {
                        forminge_core::music_resolver::search_youtube_candidates(&c.http_client, &q, max_dur, 8).await
                    };
                    let _ = tx.send(UiEvent::MusicSearchLoaded(res));
                });
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_music_add_search_result(move |vid, title, artist, dur_secs, cover, as_request| {
            let (c, tx) = { let s = st.borrow(); (s.ctx_core.clone(), s.ui_tx.clone()) };
            let vid_s = vid.to_string();
            let title_s = title.to_string();
            let artist_s = artist.to_string();
            let cover_opt = (!cover.is_empty()).then(|| cover.to_string());
            let dur = dur_secs.max(0) as u64;
            st.borrow().rt.spawn(async move {
                if as_request {
                    let url = format!("https://www.youtube.com/watch?v={vid_s}");
                    let roles = forminge_core::music::ViewerRoles::from_role_key("host");
                    let res = forminge_core::aeri::handle_song_request(&c, "Host", &roles, &url, false, true).await;
                    let _ = tx.send(UiEvent::MusicActionResult(res));
                } else {
                    let track = forminge_core::music::MusicTrack {
                        id: vid_s, index: None, title: title_s.clone(), artist: artist_s,
                        album: None, cover_url: cover_opt, duration_secs: dur,
                        requested_by: None, requester_role: None, from_gift: false,
                        is_request: false, boosted: false,
                    };
                    c.music_tracker.write().await.push_local_playlist(track);
                    let (aeri_conn, playing) = {
                        let s = c.state.read().await;
                        (s.music.aeri_connected, s.music.current.is_some() && s.music.playing)
                    };
                    if !aeri_conn && !playing && c.config.read().await.music.builtin_player_enabled {
                        let _ = forminge_core::aeri::advance_builtin_queue(&c).await;
                    } else {
                        forminge_core::aeri::sync_local_queues_to_state(&c).await;
                    }
                    let _ = tx.send(UiEvent::MusicActionResult(Ok(format!("\"{title_s}\" ditambah ke Playlist"))));
                }
            });
            if let Some(w) = ww.upgrade() {
                w.global::<Bridge>().set_music_search_results(ModelRc::new(VecModel::from(Vec::<MusicSearchItemData>::new())));
            }
        });
    }
    {
        let st = store.clone();
        b.on_music_queue_jump(move |idx, id| {
            let c = st.borrow().ctx_core.clone();
            let vid = (!id.is_empty()).then(|| id.to_string());
            st.borrow().rt.spawn(async move {
                if c.state.read().await.music.aeri_connected {
                    let _ = c.aeri_cmd_tx.send(forminge_core::aeri::AeriCommand::Jump { index: idx.max(0) as usize, id: vid }).await;
                } else if let Some(t) = c.music_tracker.write().await.remove_local_request(idx.max(0) as usize) {
                    let _ = forminge_core::aeri::play_track_builtin(&c, t).await;
                }
            });
        });
    }
    {
        let st = store.clone();
        b.on_music_queue_remove(move |idx, id| {
            let c = st.borrow().ctx_core.clone();
            let vid = (!id.is_empty()).then(|| id.to_string());
            st.borrow().rt.spawn(async move {
                if c.state.read().await.music.aeri_connected {
                    if let Some(ref v) = vid { c.music_tracker.write().await.remove_requester_for(v); }
                    let _ = c.aeri_cmd_tx.send(forminge_core::aeri::AeriCommand::Remove { index: idx.max(0) as usize, id: vid }).await;
                } else {
                    let mut t = c.music_tracker.write().await;
                    if let Some(rem) = t.remove_local_request(idx.max(0) as usize) {
                        t.remove_requester_for(&rem.id);
                    }
                    drop(t);
                    forminge_core::aeri::sync_local_queues_to_state(&c).await;
                }
            });
        });
    }
    {
        let st = store.clone();
        b.on_music_queue_move(move |from, to| {
            let c = st.borrow().ctx_core.clone();
            st.borrow().rt.spawn(async move {
                let _ = forminge_core::aeri::handle_reorder_queue(&c, from.max(0) as usize, to.max(0) as usize).await;
            });
        });
    }
    {
        let st = store.clone();
        b.on_music_queue_up(move |idx| {
            let (c, tx) = { let s = st.borrow(); (s.ctx_core.clone(), s.ui_tx.clone()) };
            st.borrow().rt.spawn(async move {
                let roles = forminge_core::music::ViewerRoles::from_role_key("host");
                let res = forminge_core::aeri::handle_up_command(&c, "Host", &roles, Some(idx.max(0) as usize + 1), false, true).await;
                let _ = tx.send(UiEvent::MusicActionResult(res));
            });
        });
    }
    {
        let st = store.clone();
        b.on_music_playlist_remove(move |idx| {
            let c = st.borrow().ctx_core.clone();
            st.borrow().rt.spawn(async move {
                c.music_tracker.write().await.remove_local_playlist(idx.max(0) as usize);
                forminge_core::aeri::sync_local_queues_to_state(&c).await;
            });
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_music_download_ytdlp(move || {
            if let Some(w) = ww.upgrade() {
                w.global::<Bridge>().set_music_ytdlp_status(SharedString::from("downloading"));
                let (c, tx) = { let s = st.borrow(); (s.ctx_core.clone(), s.ui_tx.clone()) };
                st.borrow().rt.spawn(async move {
                    c.music_player.set_ytdlp_status(false, "downloading", None);
                    let res = forminge_core::music_player::download_ytdlp(&c.http_client, &c.data_dir).await;
                    match &res {
                        Ok(_) => c.music_player.set_ytdlp_status(true, "ready", None),
                        Err(e) => c.music_player.set_ytdlp_status(false, "error", Some(e.clone())),
                    }
                    let _ = tx.send(UiEvent::YtdlpDownloaded(res));
                });
            }
        });
    }
    {
        let st = store.clone();
        b.on_music_open_web_player(move || {
            let port = st.borrow().config.server_port;
            let _ = open::that(format!("http://127.0.0.1:{port}/player"));
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_music_submit_request(move |bypass| {
            if let Some(w) = ww.upgrade() {
                let br = w.global::<Bridge>();
                let query = br.get_music_req_input().to_string();
                let user = if bypass { "Host".to_string() } else { br.get_music_sim_user().to_string() };
                let role_key = if bypass {
                    "host"
                } else {
                    SIM_ROLE_KEYS.get(br.get_music_sim_role_idx().max(0) as usize).copied().unwrap_or("everyone")
                };
                let (c, tx, max_rank) = {
                    let s = st.borrow();
                    (s.ctx_core.clone(), s.ui_tx.clone(), s.config.music.top_gifter_max_rank.clamp(1, 20) as usize)
                };
                st.borrow().rt.spawn(async move {
                    let mut roles = forminge_core::music::ViewerRoles::from_role_key(role_key);
                    if c.gifters.read().await.is_top_gifter_in_rank(&user, max_rank) {
                        roles.is_top_gifter = true;
                    }
                    let res = forminge_core::aeri::handle_song_request(&c, &user, &roles, &query, !bypass, bypass).await;
                    let _ = tx.send(UiEvent::MusicActionResult(res));
                });
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_save_music(move || {
            if let Some(w) = ww.upgrade() {
                let br = w.global::<Bridge>();
                let mut s = st.borrow_mut();
                let mout_idx = br.get_music_out_idx();
                let next_out_dev = if mout_idx <= 0 {
                    String::new()
                } else {
                    s.output_devices.get((mout_idx - 1) as usize).cloned().unwrap_or_default()
                };
                let mc = &mut s.config.music;
                mc.enabled = br.get_music_enabled();
                mc.builtin_player_enabled = br.get_music_builtin_enabled();
                mc.requests_enabled = br.get_music_requests_enabled();
                let out_dev_changed = mc.output_device.trim() != next_out_dev.trim();
                mc.output_device = next_out_dev.clone();
                mc.aeri_ws_url = br.get_music_aeri_url().to_string();
                mc.builtin_volume = br.get_music_volume().clamp(0.0, 1.0);
                mc.req_prefix = br.get_music_req_prefix().to_string();
                mc.skip_prefix = br.get_music_skip_prefix().to_string();
                mc.remove_prefix = br.get_music_remove_prefix().to_string();
                mc.up_prefix = br.get_music_up_prefix().to_string();
                mc.allow_everyone = br.get_music_allow_everyone();
                mc.allow_follower = br.get_music_allow_follower();
                mc.allow_friend = br.get_music_allow_friend();
                mc.allow_subscriber = br.get_music_allow_subscriber();
                mc.allow_moderator = br.get_music_allow_moderator();
                mc.allow_top_gifter = br.get_music_allow_top_gifter();
                mc.skip_allow_everyone = br.get_music_skip_everyone();
                mc.skip_allow_follower = br.get_music_skip_follower();
                mc.skip_allow_friend = br.get_music_skip_friend();
                mc.skip_allow_subscriber = br.get_music_skip_subscriber();
                mc.skip_allow_moderator = br.get_music_skip_moderator();
                mc.skip_allow_top_gifter = br.get_music_skip_top_gifter();
                mc.skip_allow_requester = br.get_music_skip_requester();
                mc.revoke_allow_everyone = br.get_music_revoke_everyone();
                mc.revoke_allow_follower = br.get_music_revoke_follower();
                mc.revoke_allow_friend = br.get_music_revoke_friend();
                mc.revoke_allow_subscriber = br.get_music_revoke_subscriber();
                mc.revoke_allow_moderator = br.get_music_revoke_moderator();
                mc.revoke_allow_top_gifter = br.get_music_revoke_top_gifter();
                mc.revoke_allow_requester = br.get_music_revoke_requester();
                mc.up_enabled = br.get_music_up_enabled();
                mc.up_mode = if br.get_music_up_mode_idx() == 1 { "step".to_string() } else { "top".to_string() };
                let rank_val: u32 = br.get_music_top_gifter_rank().parse().unwrap_or(1).clamp(1, 20);
                mc.top_gifter_max_rank = rank_val;
                br.set_music_top_gifter_rank(SharedString::from(rank_val.to_string()));
                mc.cooldown_secs = br.get_music_cooldown().parse().unwrap_or(15);
                mc.max_queue_size = br.get_music_max_queue().parse().unwrap_or(20);
                mc.max_duration_secs = br.get_music_max_duration().parse().unwrap_or(600);
                mc.anti_duplicate = br.get_music_anti_dup();
                mc.show_cover = br.get_music_show_cover();
                mc.show_progress = br.get_music_show_progress();
                mc.show_requester = br.get_music_show_requester();
                mc.show_queue = br.get_music_show_queue();
                mc.queue_visible_count = br.get_music_queue_visible().clamp(1, 10) as u32;
                let next_layout = LAYOUTS.get(br.get_music_layout_idx().max(0) as usize).copied().unwrap_or("card").to_string();
                let layout_changed = mc.layout != next_layout;
                mc.layout = next_layout.clone();
                mc.font_size = br.get_music_font_size().clamp(12, 40) as u32;
                mc.border_radius = br.get_music_radius().clamp(0, 64) as u32;
                mc.bg_opacity = br.get_music_opacity();
                mc.accent_color = br.get_music_accent().to_string();
                mc.bg_color = br.get_music_bg().to_string();
                mc.text_color = br.get_music_text().to_string();
                if layout_changed {
                    match next_layout.as_str() {
                        "compact" => {
                            s.config.canvas.music.w = 340.0;
                            s.config.canvas.music.h = 88.0;
                        }
                        "pill" => {
                            s.config.canvas.music.w = 290.0;
                            s.config.canvas.music.h = 46.0;
                        }
                        _ => {
                            s.config.canvas.music.w = 440.0;
                            s.config.canvas.music.h = 248.0;
                        }
                    }
                    br.set_cv_music_w(s.config.canvas.music.w);
                    br.set_cv_music_h(s.config.canvas.music.h);
                }
                if out_dev_changed {
                    let dev = {
                        let t = next_out_dev.trim();
                        if t.is_empty() { None } else { Some(t.to_string()) }
                    };
                    s.ctx_core.music_player.set_output_device(dev);
                }
                s.save_config(&w, true);
            }
        });
    }
    // Record Gifter callbacks
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_gifters_select_gift(move |idx| {
            if let Some(w) = ww.upgrade() {
                let s = st.borrow();
                if let Some(name) = s.filtered_gift_names.get(idx.max(0) as usize) {
                    if let Some(g) = s.gift_catalog.gifts.iter().find(|x| x.name.eq_ignore_ascii_case(name)) {
                        let br = w.global::<Bridge>();
                        br.set_gifters_add_gift(SharedString::from(g.name.clone()));
                        br.set_gifters_add_coins(SharedString::from(g.diamond_count.max(1).to_string()));
                    }
                }
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_gifters_add_manual(move || {
            if let Some(w) = ww.upgrade() {
                let br = w.global::<Bridge>();
                let user = br.get_gifters_add_user().trim().to_string();
                if user.is_empty() { return; }
                let coins: u64 = br.get_gifters_add_coins().parse().unwrap_or(100).max(1);
                let gname = br.get_gifters_add_gift().trim().to_string();
                let c = st.borrow().ctx_core.clone();
                st.borrow().rt.spawn(async move {
                    let (snap, top) = {
                        let mut g = c.gifters.write().await;
                        g.record_gift(&user, (!gname.is_empty()).then_some(gname.as_str()), coins, 1, false);
                        g.save_to_dir(&c.data_dir);
                        let snap = g.snapshot(100);
                        let top = snap.top_gifter_no1.as_ref().map(|r| r.user.clone());
                        (snap, top)
                    };
                    c.broadcast(WsMessage::Gifters(snap));
                    let ms = { let mut s = c.state.write().await; s.music.top_gifter_name = top; s.music.clone() };
                    c.broadcast(WsMessage::Music(ms));
                });
                st.borrow_mut().notify(&w, "Record gifter diperbarui!", false);
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_gifters_simulate(move || {
            let c = st.borrow().ctx_core.clone();
            st.borrow().rt.spawn(async move {
                let (snap, top) = {
                    let mut g = c.gifters.write().await;
                    g.simulate_batch();
                    let snap = g.snapshot(100);
                    let top = snap.top_gifter_no1.as_ref().map(|r| r.user.clone());
                    (snap, top)
                };
                c.broadcast(WsMessage::Gifters(snap));
                let ms = { let mut s = c.state.write().await; s.music.top_gifter_name = top; s.music.clone() };
                c.broadcast(WsMessage::Music(ms));
            });
            if let Some(w) = ww.upgrade() { st.borrow_mut().notify(&w, "Simulasi 6 gifter ditambahkan (SIM)", false); }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_gifters_clear_sim(move || {
            let c = st.borrow().ctx_core.clone();
            st.borrow().rt.spawn(async move {
                let (snap, top) = {
                    let mut g = c.gifters.write().await;
                    g.clear_simulated();
                    let snap = g.snapshot(100);
                    let top = snap.top_gifter_no1.as_ref().map(|r| r.user.clone());
                    (snap, top)
                };
                c.broadcast(WsMessage::Gifters(snap));
                let ms = { let mut s = c.state.write().await; s.music.top_gifter_name = top; s.music.clone() };
                c.broadcast(WsMessage::Music(ms));
            });
            if let Some(w) = ww.upgrade() { st.borrow_mut().notify(&w, "Data simulasi gifter dihapus", false); }
        });
    }
    {
        let st = store.clone();
        b.on_gifters_remove(move |user| {
            let c = st.borrow().ctx_core.clone();
            let u = user.to_string();
            st.borrow().rt.spawn(async move {
                let (snap, top) = {
                    let mut g = c.gifters.write().await;
                    g.remove_user(&u);
                    g.save_to_dir(&c.data_dir);
                    let snap = g.snapshot(100);
                    let top = snap.top_gifter_no1.as_ref().map(|r| r.user.clone());
                    (snap, top)
                };
                c.broadcast(WsMessage::Gifters(snap));
                let ms = { let mut s = c.state.write().await; s.music.top_gifter_name = top; s.music.clone() };
                c.broadcast(WsMessage::Music(ms));
            });
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_gifters_reset(move || {
            let c = st.borrow().ctx_core.clone();
            st.borrow().rt.spawn(async move {
                let snap = {
                    let mut g = c.gifters.write().await;
                    g.clear_all();
                    g.save_to_dir(&c.data_dir);
                    g.snapshot(100)
                };
                c.broadcast(WsMessage::Gifters(snap));
                let ms = { let mut s = c.state.write().await; s.music.top_gifter_name = None; s.music.clone() };
                c.broadcast(WsMessage::Music(ms));
            });
            if let Some(w) = ww.upgrade() { st.borrow_mut().notify(&w, "Record gifter direset", false); }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_save_gifters(move || {
            if let Some(w) = ww.upgrade() {
                let br = w.global::<Bridge>();
                let mut s = st.borrow_mut();
                let gc = &mut s.config.gifters;
                gc.title = br.get_gifters_title().to_string();
                gc.mode = if br.get_gifters_mode_idx() == 1 { "marquee".to_string() } else { "leaderboard".to_string() };
                gc.visible_count = br.get_gifters_visible_count().clamp(1, 20) as u32;
                gc.marquee_speed_secs = br.get_gifters_speed().clamp(10, 60) as u32;
                gc.show_gift_count = br.get_gifters_show_count();
                gc.show_last_gift = br.get_gifters_show_last();
                s.save_config(&w, true);
            }
        });
    }
    // Voice / TTS
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_tts_test_speak(move || {
            if let Some(w) = ww.upgrade() {
                let br = w.global::<Bridge>();
                let s = st.borrow();
                let out_idx = br.get_tts_out_idx();
                let out_dev = if out_idx <= 0 { String::new() } else { s.output_devices.get((out_idx - 1) as usize).cloned().unwrap_or_default() };
                let job = TtsSpeakJob {
                    text: br.get_tts_test_text().to_string(),
                    lang: LANG_KEYS.get(br.get_tts_comment_lang_idx().max(0) as usize).copied().unwrap_or("id").into(),
                    voice: VOICE_KEYS.get(br.get_tts_comment_voice_idx().max(0) as usize).copied().unwrap_or("default").into(),
                    volume: br.get_tts_comment_vol(),
                    rate: br.get_tts_comment_rate(),
                    output_device: Some(out_dev),
                    bypass_pause: true,
                };
                let _ = s.ctx_core.tts_player.enqueue(job, 0);
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_tts_toggle_pause(move || {
            if let Some(w) = ww.upgrade() {
                let p = w.global::<Bridge>().get_tts_paused();
                st.borrow().ctx_core.tts_player.set_paused(!p);
            }
        });
    }
    {
        let st = store.clone();
        b.on_tts_clear_queue(move || { st.borrow().ctx_core.tts_player.clear(); });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_save_voice(move || {
            if let Some(w) = ww.upgrade() {
                let br = w.global::<Bridge>();
                let mut s = st.borrow_mut();
                let oi = br.get_tts_out_idx();
                s.config.tts.comment_tts_output_device = if oi <= 0 { String::new() } else { s.output_devices.get((oi - 1) as usize).cloned().unwrap_or_default() };
                s.config.tts.alert_tts_enabled = br.get_tts_alert_enabled();
                s.config.tts.alert_tts_private = br.get_tts_alert_private();
                s.config.tts.alert_tts_lang = LANG_KEYS.get(br.get_tts_alert_lang_idx().max(0) as usize).copied().unwrap_or("id").into();
                s.config.tts.alert_tts_voice = VOICE_KEYS.get(br.get_tts_alert_voice_idx().max(0) as usize).copied().unwrap_or("default").into();
                s.config.tts.alert_tts_volume = br.get_tts_alert_vol();
                s.config.tts.alert_tts_rate = br.get_tts_alert_rate();
                s.config.tts.comment_tts_enabled = br.get_tts_comment_enabled();
                s.config.tts.comment_tts_ignore_commands = br.get_tts_comment_ignore_cmd();
                s.config.tts.comment_tts_lang = LANG_KEYS.get(br.get_tts_comment_lang_idx().max(0) as usize).copied().unwrap_or("id").into();
                s.config.tts.comment_tts_voice = VOICE_KEYS.get(br.get_tts_comment_voice_idx().max(0) as usize).copied().unwrap_or("default").into();
                s.config.tts.comment_tts_volume = br.get_tts_comment_vol();
                s.config.tts.comment_tts_rate = br.get_tts_comment_rate();
                s.config.tts.comment_tts_template = br.get_tts_comment_template().to_string();
                s.config.tts.comment_tts_min_len = br.get_tts_comment_min_len().parse().unwrap_or(2);
                s.config.tts.comment_tts_cooldown_ms = br.get_tts_comment_cooldown().parse().unwrap_or(1200);
                s.save_config(&w, true);
            }
        });
    }
    // Simulator
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_sim_fire(move |ev| {
            if let Some(w) = ww.upgrade() {
                let br = w.global::<Bridge>();
                let ev_s = ev.to_string();
                let user = Some(br.get_sim_user().to_string());
                let (goc, cnt, dia) = match ev_s.as_str() {
                    "gift" => (Some(br.get_sim_gift().to_string()), br.get_sim_gift_count().parse().ok(), br.get_sim_gift_diamonds().parse().ok()),
                    "like" => (None, br.get_sim_like_burst().parse().ok(), None),
                    "chat" => (Some(br.get_sim_chat().to_string()), None, None),
                    _ => (None, None, None),
                };
                let c = st.borrow().ctx_core.clone();
                st.borrow().rt.spawn(async move { let _ = forminge_core::simulator::trigger_simulated_event(&c, &ev_s, user, goc, cnt, dia, None).await; });
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_sim_toggle_auto(move || {
            if let Some(w) = ww.upgrade() {
                let br = w.global::<Bridge>();
                let running = br.get_sim_auto_running();
                let iv = br.get_sim_auto_interval().parse().unwrap_or(2400);
                let c = st.borrow().ctx_core.clone();
                st.borrow().rt.spawn(async move {
                    if running { forminge_core::simulator::stop_auto_sim(&c).await; }
                    else { forminge_core::simulator::start_auto_sim(c, iv).await; }
                });
            }
        });
    }
    // Settings & Updater
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_save_settings(move || {
            if let Some(w) = ww.upgrade() {
                let br = w.global::<Bridge>();
                let mut s = st.borrow_mut();
                s.config.server_port = br.get_server_port().parse().unwrap_or(3847);
                s.config.updater.github_repo = br.get_github_repo().to_string();
                s.config.updater.auto_check = br.get_auto_check_updates();
                s.save_config(&w, true);
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_check_updates(move || {
            if let Some(w) = ww.upgrade() {
                w.global::<Bridge>().set_update_checking(true);
                let (c, tx) = { let s = st.borrow(); (s.ctx_core.clone(), s.ui_tx.clone()) };
                st.borrow().rt.spawn(async move {
                    let res = forminge_core::updater::check_github_release_for(&c, "slint").await;
                    let _ = tx.send(UiEvent::UpdateChecked(res));
                });
            }
        });
    }
    {
        let st = store.clone(); let ww = win.as_weak();
        b.on_download_update(move || {
            if let Some(w) = ww.upgrade() {
                let (url, name, sha, client, rt, tx) = {
                    let s = st.borrow();
                    let Some(ref r) = s.update_result else { return; };
                    let (Some(u), Some(n)) = (r.installer_url.clone(), r.installer_name.clone()) else { return; };
                    (u, n, r.installer_sha256.clone(), s.ctx_core.http_client.clone(), s.rt.handle().clone(), s.ui_tx.clone())
                };
                w.global::<Bridge>().set_update_downloading(true);
                rt.spawn(async move {
                    let res = forminge_core::updater::download_installer_verified(
                        &client,
                        &url,
                        &name,
                        sha.as_deref(),
                    ).await;
                    let _ = tx.send(UiEvent::UpdateDownloaded(res));
                });
            }
        });
    }
    {
        let st = store.clone();
        b.on_open_release_page(move || {
            if let Some(ref r) = st.borrow().update_result {
                if let Some(ref u) = r.release_url { let _ = open::that(u); }
            }
        });
    }
}
