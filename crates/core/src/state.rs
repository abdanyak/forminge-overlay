use crate::config::AppConfig;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::{broadcast, mpsc, watch, RwLock};

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LikerStat {
    pub user: String,
    pub likes: u64,
}

#[derive(Debug, Clone)]
struct LikerEntry {
    likes: u64,
    simulated: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum AlertKind {
    Join,
    Follow,
    Subscribe,
    Share,
    Gift,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertPayload {
    pub id: String,
    pub kind: AlertKind,
    pub user: String,
    pub message: String,
    pub gift_name: Option<String>,
    pub count: u64,
    pub diamonds: u64,
    pub months: u64,
    pub avatar_url: Option<String>,
    pub accent_color: String,
    pub duration_ms: u64,
    pub animation: String,
    pub sound_url: Option<String>,
    pub sound_volume: f32,
    pub tts_text: Option<String>,
    pub tts_lang: String,
    pub tts_volume: f32,
    pub tts_rate: f32,
    pub tts_private: bool,
    pub custom_rule_name: Option<String>,
    pub simulated: bool,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum TikTokStatus {
    Disconnected,
    Connecting,
    Connected,
    Reconnecting,
    Error,
}

impl Default for TikTokStatus {
    fn default() -> Self {
        Self::Disconnected
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SessionCounters {
    pub joins: u64,
    pub follows: u64,
    pub subscribes: u64,
    pub shares: u64,
    pub gifts: u64,
    pub diamonds: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValorantState {
    pub status: String, // "idle" | "ok" | "error" | "no_key"
    pub tier_id: u32,
    pub tier_name: String,
    pub rr: i32,
    pub last_change: i32,
    pub elo: i64,
    pub peak_tier_id: u32,
    pub peak_tier_name: String,
    pub act_wins: u32,
    pub act_games: u32,
    pub session_wins: u32,
    pub session_losses: u32,
    pub session_rr_delta: i32,
    pub icon_url: String,
    pub last_updated: Option<DateTime<Utc>>,
    pub last_error: Option<String>,
}

impl Default for ValorantState {
    fn default() -> Self {
        Self {
            status: "idle".to_string(),
            tier_id: 0,
            tier_name: "Unranked".to_string(),
            rr: 0,
            last_change: 0,
            elo: 0,
            peak_tier_id: 0,
            peak_tier_name: "Unranked".to_string(),
            act_wins: 0,
            act_games: 0,
            session_wins: 0,
            session_losses: 0,
            session_rr_delta: 0,
            icon_url: "/api/valorant/badge/0".to_string(),
            last_updated: None,
            last_error: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AudioState {
    pub level: f32,
    pub speaking: bool,
    pub device_active: bool,
    pub active_device: Option<String>,
    pub devices: Vec<String>,
    pub error: Option<String>,
    pub test_talking: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventLogEntry {
    pub id: String,
    pub kind: String,
    pub user: String,
    pub detail: String,
    pub simulated: bool,
    #[serde(default)]
    pub viewer_role: Option<String>,
    #[serde(default)]
    pub avatar_url: Option<String>,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersistedSession {
    pub like_count: u64,
    pub counters: SessionCounters,
    pub valorant: ValorantState,
    #[serde(default)]
    pub mlbb: crate::mlbb::MlbbState,
    #[serde(default)]
    pub real_likers: Vec<LikerStat>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeState {
    pub like_count: u64,
    pub last_tiktok_total_likes: u64,
    pub viewer_count: u64,
    pub recent_liker: Option<String>,
    #[serde(default)]
    pub top_likers: Vec<LikerStat>,
    #[serde(skip)]
    liker_totals: HashMap<String, LikerEntry>,
    pub tiktok_status: TikTokStatus,
    pub tiktok_username: Option<String>,
    pub tiktok_room_id: Option<String>,
    pub tiktok_error: Option<String>,
    pub counters: SessionCounters,
    pub valorant: ValorantState,
    #[serde(default)]
    pub mlbb: crate::mlbb::MlbbState,
    #[serde(default)]
    pub music: crate::music::MusicState,
    pub audio: AudioState,
    pub auto_sim_running: bool,
    pub recent_events: VecDeque<EventLogEntry>,
}

impl Default for RuntimeState {
    fn default() -> Self {
        Self {
            like_count: 0,
            last_tiktok_total_likes: 0,
            viewer_count: 0,
            recent_liker: None,
            top_likers: Vec::new(),
            liker_totals: HashMap::new(),
            tiktok_status: TikTokStatus::Disconnected,
            tiktok_username: None,
            tiktok_room_id: None,
            tiktok_error: None,
            counters: SessionCounters::default(),
            valorant: ValorantState::default(),
            mlbb: crate::mlbb::MlbbState::default(),
            music: crate::music::MusicState::default(),
            audio: AudioState::default(),
            auto_sim_running: false,
            recent_events: VecDeque::new(),
        }
    }
}

impl RuntimeState {
    pub fn record_liker(&mut self, user: &str, delta: u64, simulated: bool) {
        let name = user.trim();
        if name.is_empty() || delta == 0 {
            return;
        }
        // Keep map bounded so long streams never grow unboundedly.
        if self.liker_totals.len() >= 500 && !self.liker_totals.contains_key(name) {
            if let Some(min_key) = self
                .liker_totals
                .iter()
                .min_by_key(|(_, v)| v.likes)
                .map(|(k, _)| k.clone())
            {
                self.liker_totals.remove(&min_key);
            }
        }
        let entry = self.liker_totals.entry(name.to_string()).or_insert(LikerEntry {
            likes: 0,
            simulated,
        });
        entry.likes = entry.likes.saturating_add(delta);
        if !simulated {
            entry.simulated = false;
        }
        self.recompute_top_likers();
    }

    pub fn recompute_top_likers(&mut self) {
        let mut items: Vec<LikerStat> = self
            .liker_totals
            .iter()
            .map(|(user, entry)| LikerStat {
                user: user.clone(),
                likes: entry.likes,
            })
            .collect();
        items.sort_by(|a, b| b.likes.cmp(&a.likes).then_with(|| a.user.cmp(&b.user)));
        items.truncate(10);
        self.top_likers = items;
    }

    pub fn clear_all_likers(&mut self) {
        self.liker_totals.clear();
        self.top_likers.clear();
        self.recent_liker = None;
    }

    pub fn clear_simulated_likers(&mut self) {
        self.liker_totals.retain(|_, v| !v.simulated);
        self.recompute_top_likers();
        if self.top_likers.is_empty() {
            self.recent_liker = None;
        }
    }

    pub fn push_log(
        &mut self,
        kind: impl Into<String>,
        user: impl Into<String>,
        detail: impl Into<String>,
        simulated: bool,
    ) -> EventLogEntry {
        self.push_log_rich(kind, user, detail, simulated, None, None)
    }

    pub fn push_log_rich(
        &mut self,
        kind: impl Into<String>,
        user: impl Into<String>,
        detail: impl Into<String>,
        simulated: bool,
        viewer_role: Option<String>,
        avatar_url: Option<String>,
    ) -> EventLogEntry {
        let entry = EventLogEntry {
            id: uuid::Uuid::new_v4().to_string(),
            kind: kind.into(),
            user: user.into(),
            detail: detail.into(),
            simulated,
            viewer_role,
            avatar_url,
            timestamp: Utc::now(),
        };
        if self.recent_events.len() >= 60 {
            self.recent_events.pop_back();
        }
        self.recent_events.push_front(entry.clone());
        entry
    }

    pub fn load_session(data_dir: &Path) -> Self {
        let mut state = Self::default();
        let path = session_file_path(data_dir);
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(saved) = serde_json::from_str::<PersistedSession>(&raw) {
                state.like_count = saved.like_count;
                state.counters = saved.counters;
                state.valorant = saved.valorant;
                state.mlbb = saved.mlbb;
                for liker in saved.real_likers {
                    if !liker.user.trim().is_empty() && liker.likes > 0 {
                        state.liker_totals.insert(
                            liker.user,
                            LikerEntry {
                                likes: liker.likes,
                                simulated: false,
                            },
                        );
                    }
                }
                state.recompute_top_likers();
            }
        }
        state
    }

    pub fn save_session(&self, data_dir: &Path) {
        let mut real_likers: Vec<LikerStat> = self
            .liker_totals
            .iter()
            .filter(|(_, v)| !v.simulated)
            .map(|(user, v)| LikerStat {
                user: user.clone(),
                likes: v.likes,
            })
            .collect();
        real_likers.sort_by(|a, b| b.likes.cmp(&a.likes).then_with(|| a.user.cmp(&b.user)));
        real_likers.truncate(50);

        let saved = PersistedSession {
            like_count: self.like_count,
            counters: self.counters.clone(),
            valorant: self.valorant.clone(),
            mlbb: self.mlbb.clone(),
            real_likers,
        };
        if fs::create_dir_all(data_dir).is_ok() {
            let path = session_file_path(data_dir);
            let tmp = path.with_extension("json.tmp");
            if let Ok(json) = serde_json::to_string_pretty(&saved) {
                if fs::write(&tmp, json).is_ok() {
                    let _ = fs::rename(tmp, path);
                }
            }
        }
    }
}

fn session_file_path(data_dir: &Path) -> PathBuf {
    data_dir.join("session.json")
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
pub enum WsMessage {
    Snapshot {
        version: String,
        config: serde_json::Value,
        state: RuntimeState,
    },
    ConfigUpdated(serde_json::Value),
    #[serde(rename = "tiktok_status")]
    TikTokStatus {
        status: TikTokStatus,
        username: Option<String>,
        room_id: Option<String>,
        error: Option<String>,
    },
    Likes {
        total: u64,
        delta: u64,
        goal: u64,
        recent_liker: Option<String>,
        top_likers: Vec<LikerStat>,
        viewer_count: u64,
    },
    Alert(AlertPayload),
    AlertClear,
    Avatar {
        level: f32,
        speaking: bool,
    },
    Valorant(ValorantState),
    Mlbb(crate::mlbb::MlbbState),
    Music(crate::music::MusicState),
    EventLog(EventLogEntry),
    EventsCleared,
    Chat {
        id: String,
        user: String,
        comment: String,
        avatar_url: Option<String>,
        simulated: bool,
        timestamp: DateTime<Utc>,
    },
    Counters(SessionCounters),
    Reports(crate::reports::ReportsSummary),
    Gifters(crate::gifters::GiftersSnapshot),
    PipLogUpdated(crate::config::PipLogConfig),
    SimStatus {
        running: bool,
    },
}

#[derive(Debug)]
pub enum AlertQueueCommand {
    Enqueue(AlertPayload),
    SkipCurrent,
    ClearAll,
}

#[derive(Clone)]
pub struct AppContext {
    pub data_dir: PathBuf,
    pub config: Arc<RwLock<AppConfig>>,
    pub state: Arc<RwLock<RuntimeState>>,
    pub reports: Arc<RwLock<crate::reports::ReportsStore>>,
    pub gifters: Arc<RwLock<crate::gifters::GiftersStore>>,
    pub ws_tx: broadcast::Sender<WsMessage>,
    pub alert_tx: mpsc::Sender<AlertQueueCommand>,
    pub tiktok_stop_tx: Arc<RwLock<Option<watch::Sender<bool>>>>,
    pub tiktok_task: Arc<RwLock<Option<tokio::task::JoinHandle<()>>>>,
    pub tiktok_gen: Arc<std::sync::atomic::AtomicU64>,
    pub audio_reload_tx: watch::Sender<u64>,
    pub sim_stop_tx: Arc<RwLock<Option<watch::Sender<bool>>>>,
    pub valorant_refresh_tx: mpsc::Sender<()>,
    pub aeri_cmd_tx: mpsc::Sender<crate::aeri::AeriCommand>,
    pub aeri_reload_tx: watch::Sender<u64>,
    pub music_tracker: Arc<RwLock<crate::music::MusicTracker>>,
    pub music_player: crate::music_player::MusicPlayerHandle,
    pub http_client: reqwest::Client,
    pub tts_player: crate::tts_player::TtsPlayerHandle,
    session_dirty: Arc<std::sync::atomic::AtomicBool>,
}

impl AppContext {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        data_dir: PathBuf,
        config: AppConfig,
        alert_tx: mpsc::Sender<AlertQueueCommand>,
        audio_reload_tx: watch::Sender<u64>,
        valorant_refresh_tx: mpsc::Sender<()>,
        aeri_cmd_tx: mpsc::Sender<crate::aeri::AeriCommand>,
        aeri_reload_tx: watch::Sender<u64>,
    ) -> Self {
        let mut state = RuntimeState::load_session(&data_dir);
        let reports = crate::reports::ReportsStore::load_from_dir(&data_dir);
        let gifters = crate::gifters::GiftersStore::load_from_dir(&data_dir);
        let music_player = crate::music_player::MusicPlayerHandle::new(data_dir.clone());
        let ps = music_player.snapshot();
        state.music.ytdlp_available = ps.ytdlp_available;
        state.music.ytdlp_status = ps.ytdlp_status;
        state.music.top_gifter_name = gifters.top_gifter_no1().map(|g| g.user);
        let (ws_tx, _) = broadcast::channel(512);
        let http_client = reqwest::Client::builder()
            .user_agent(format!("FormingeOverlay/{}", APP_VERSION))
            .pool_max_idle_per_host(2)
            .pool_idle_timeout(std::time::Duration::from_secs(30))
            .timeout(std::time::Duration::from_secs(12))
            .build()
            .unwrap_or_default();
        let tts_player = crate::tts_player::TtsPlayerHandle::new(http_client.clone());

        Self {
            data_dir,
            config: Arc::new(RwLock::new(config)),
            state: Arc::new(RwLock::new(state)),
            reports: Arc::new(RwLock::new(reports)),
            gifters: Arc::new(RwLock::new(gifters)),
            ws_tx,
            alert_tx,
            tiktok_stop_tx: Arc::new(RwLock::new(None)),
            tiktok_task: Arc::new(RwLock::new(None)),
            tiktok_gen: Arc::new(std::sync::atomic::AtomicU64::new(0)),
            audio_reload_tx,
            sim_stop_tx: Arc::new(RwLock::new(None)),
            valorant_refresh_tx,
            aeri_cmd_tx,
            aeri_reload_tx,
            music_tracker: Arc::new(RwLock::new(crate::music::MusicTracker::default())),
            music_player,
            http_client,
            tts_player,
            session_dirty: Arc::new(std::sync::atomic::AtomicBool::new(false)),
        }
    }

    pub fn broadcast(&self, msg: WsMessage) {
        let _ = self.ws_tx.send(msg);
    }

    /// Marks session state dirty so the background flusher writes session.json at most once
    /// every 10 seconds (prevents Windows Defender real-time scan thrashing during bursts).
    pub async fn persist_session(&self) {
        self.session_dirty
            .store(true, std::sync::atomic::Ordering::Release);
    }

    pub fn spawn_session_flusher(&self) {
        let ctx = self.clone();
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(std::time::Duration::from_secs(10));
            loop {
                interval.tick().await;
                if ctx
                    .session_dirty
                    .swap(false, std::sync::atomic::Ordering::AcqRel)
                {
                    let state = ctx.state.read().await;
                    state.save_session(&ctx.data_dir);
                }
                let report_summary = {
                    let mut rep = ctx.reports.write().await;
                    let accrued = rep.accrue_live_duration();
                    if rep.is_dirty() {
                        rep.save_to_dir(&ctx.data_dir);
                        Some(rep.summary())
                    } else if accrued > 0 {
                        Some(rep.summary())
                    } else {
                        None
                    }
                };
                if let Some(summary) = report_summary {
                    ctx.broadcast(WsMessage::Reports(summary));
                }
                let gifters_dirty = {
                    let mut g = ctx.gifters.write().await;
                    if g.is_dirty() {
                        g.save_to_dir(&ctx.data_dir);
                        true
                    } else {
                        false
                    }
                };
                let _ = gifters_dirty;
            }
        });
    }

    pub async fn snapshot_message(&self) -> WsMessage {
        let cfg = self.config.read().await;
        let state = self.state.read().await;
        WsMessage::Snapshot {
            version: APP_VERSION.to_string(),
            config: cfg.to_public_overlay_json(),
            state: state.clone(),
        }
    }

    pub async fn handle_like(&self, delta: u64, authoritative_total: Option<u64>, user: Option<String>, simulated: bool) {
        self.handle_like_with_meta(
            delta,
            authoritative_total,
            user,
            None,
            crate::music::ViewerRoles::default(),
            simulated,
        )
        .await;
    }

    pub async fn handle_like_with_meta(
        &self,
        delta: u64,
        authoritative_total: Option<u64>,
        user: Option<String>,
        avatar_url: Option<String>,
        mut roles: crate::music::ViewerRoles,
        simulated: bool,
    ) {
        let log_user = user.clone().unwrap_or_else(|| "Viewer".to_string());
        if self.gifters.read().await.is_top_gifter_in_rank(&log_user, 1) {
            roles.is_top_gifter = true;
        }
        let role_key = Some(roles.role_key().to_string());
        let (total, actual_delta, goal, viewers, broadcast_liker, top_likers) = {
            let cfg = self.config.read().await;
            let mut state = self.state.write().await;
            let actual_delta = if let Some(auth_total) = authoritative_total {
                if state.last_tiktok_total_likes == 0 {
                    state.last_tiktok_total_likes = auth_total;
                    let d = delta.max(1);
                    state.like_count = state.like_count.saturating_add(d);
                    d
                } else if auth_total > state.last_tiktok_total_likes {
                    let diff = auth_total - state.last_tiktok_total_likes;
                    state.last_tiktok_total_likes = auth_total;
                    state.like_count = state.like_count.saturating_add(diff);
                    diff
                } else {
                    delta
                }
            } else {
                state.like_count = state.like_count.saturating_add(delta);
                delta
            };
            // Track recent_liker and top_likers for real live streams and explicit user simulations.
            // Simulated entries are flagged so they never persist across restarts or leak into live connects.
            let broadcast_liker = if let Some(ref u) = user {
                let clean = u.trim();
                if !clean.is_empty() {
                    state.record_liker(clean, actual_delta, simulated);
                    state.recent_liker = Some(clean.to_string());
                    Some(clean.to_string())
                } else {
                    None
                }
            } else {
                None
            };
            let entry = state.push_log_rich(
                "like",
                log_user,
                format!("+{actual_delta} likes"),
                simulated,
                role_key,
                avatar_url,
            );
            let _ = self.ws_tx.send(WsMessage::EventLog(entry));
            (
                state.like_count,
                actual_delta,
                cfg.likes.goal,
                state.viewer_count,
                broadcast_liker,
                state.top_likers.clone(),
            )
        };

        self.broadcast(WsMessage::Likes {
            total,
            delta: actual_delta,
            goal,
            recent_liker: broadcast_liker,
            top_likers,
            viewer_count: viewers,
        });
        if !simulated {
            self.reports.write().await.record_likes(actual_delta);
            self.persist_session().await;
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn handle_social_event(
        &self,
        kind: AlertKind,
        user: String,
        gift_name: Option<String>,
        count: u64,
        diamonds: u64,
        months: u64,
        avatar_url: Option<String>,
        simulated: bool,
    ) {
        self.handle_social_event_with_roles(
            kind,
            user,
            gift_name,
            count,
            diamonds,
            months,
            avatar_url,
            crate::music::ViewerRoles::default(),
            simulated,
        )
        .await;
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn handle_social_event_with_roles(
        &self,
        kind: AlertKind,
        user: String,
        gift_name: Option<String>,
        count: u64,
        diamonds: u64,
        months: u64,
        avatar_url: Option<String>,
        mut roles: crate::music::ViewerRoles,
        simulated: bool,
    ) {
        let display_user = if user.trim().is_empty() {
            "TikTok Viewer".to_string()
        } else {
            user.trim().to_string()
        };

        let (rule, custom_rule, alerts_enabled, tts_cfg) = {
            let cfg = self.config.read().await;
            let rule = match kind {
                AlertKind::Join => cfg.alerts.join.clone(),
                AlertKind::Follow => cfg.alerts.follow.clone(),
                AlertKind::Subscribe => cfg.alerts.subscribe.clone(),
                AlertKind::Share => cfg.alerts.share.clone(),
                AlertKind::Gift => cfg.alerts.gift.clone(),
            };
            let matched = if kind == AlertKind::Gift {
                let target = gift_name.as_deref().unwrap_or("").trim().to_ascii_lowercase();
                if target.is_empty() {
                    None
                } else {
                    cfg.alerts
                        .custom_gifts
                        .iter()
                        .find(|cg| {
                            cg.enabled && !cg.gift_name.trim().is_empty() && {
                                let needle = cg.gift_name.trim().to_ascii_lowercase();
                                if cg.match_mode == "contains" {
                                    target.contains(&needle)
                                } else {
                                    target == needle
                                }
                            }
                        })
                        .cloned()
                }
            } else {
                None
            };
            (rule, matched, cfg.alerts.enabled, cfg.tts.clone())
        };

        if self.gifters.read().await.is_top_gifter_in_rank(&display_user, 1) {
            roles.is_top_gifter = true;
        }
        let role_key = Some(roles.role_key().to_string());

        let (counters, log_entry) = {
            let mut state = self.state.write().await;
            let detail = match kind {
                AlertKind::Join => {
                    state.counters.joins += 1;
                    "joined live".to_string()
                }
                AlertKind::Follow => {
                    state.counters.follows += 1;
                    "followed".to_string()
                }
                AlertKind::Subscribe => {
                    state.counters.subscribes += 1;
                    format!("subscribed ({months}m)")
                }
                AlertKind::Share => {
                    state.counters.shares += 1;
                    "shared live".to_string()
                }
                AlertKind::Gift => {
                    state.counters.gifts += count.max(1);
                    state.counters.diamonds += diamonds;
                    format!(
                        "{}× {} ({}💎)",
                        count.max(1),
                        gift_name.as_deref().unwrap_or("Gift"),
                        diamonds
                    )
                }
            };
            let kind_str = format!("{kind:?}").to_lowercase();
            let entry = state.push_log_rich(
                kind_str,
                display_user.clone(),
                detail,
                simulated,
                role_key,
                avatar_url.clone(),
            );
            (state.counters.clone(), entry)
        };

        self.broadcast(WsMessage::Counters(counters));
        self.broadcast(WsMessage::EventLog(log_entry));
        if !simulated {
            let mut rep = self.reports.write().await;
            match kind {
                AlertKind::Join => rep.record_join(),
                AlertKind::Follow => rep.record_follow(),
                AlertKind::Share => rep.record_share(),
                AlertKind::Gift => rep.record_gift(count.max(1), diamonds),
                AlertKind::Subscribe => {}
            }
            drop(rep);
        }
        self.persist_session().await;

        if kind == AlertKind::Gift {
            let (gifters_snap, top_name) = {
                let mut g = self.gifters.write().await;
                g.record_gift(&display_user, gift_name.as_deref(), diamonds, count, simulated);
                let snap = g.snapshot(50);
                let top = snap.top_gifter_no1.as_ref().map(|r| r.user.clone());
                (snap, top)
            };
            self.broadcast(WsMessage::Gifters(gifters_snap));
            let music_snap = {
                let mut s = self.state.write().await;
                s.music.top_gifter_name = top_name;
                s.music.clone()
            };
            self.broadcast(WsMessage::Music(music_snap));
        }

        if !alerts_enabled {
            return;
        }
        // Subscribe alerts are hidden/disabled while focusing on TikTok core events
        if kind == AlertKind::Subscribe {
            return;
        }
        if custom_rule.is_none() {
            if !rule.enabled {
                return;
            }
            if kind == AlertKind::Gift && diamonds < rule.min_diamonds {
                return;
            }
        }

        let gift_label = gift_name.as_deref().unwrap_or("Gift");
        let render_tpl = |tpl: &str| {
            tpl.replace("{user}", &display_user)
                .replace("{gift}", gift_label)
                .replace("{count}", &count.max(1).to_string())
                .replace("{diamonds}", &diamonds.to_string())
                .replace("{months}", &months.max(1).to_string())
        };

        let (template, accent_color, duration_ms, animation, sound_enabled, sound_volume, sound_file, rule_tts_enabled, rule_tts_tpl, custom_rule_name) =
            if let Some(cg) = custom_rule {
                (
                    cg.template,
                    cg.accent_color,
                    cg.duration_ms,
                    cg.animation,
                    cg.sound_enabled,
                    cg.sound_volume,
                    cg.sound_file,
                    cg.tts_enabled,
                    cg.tts_template,
                    Some(cg.gift_name),
                )
            } else {
                (
                    rule.template,
                    rule.accent_color,
                    rule.duration_ms,
                    rule.animation,
                    rule.sound_enabled,
                    rule.sound_volume,
                    rule.sound_file,
                    rule.tts_enabled,
                    rule.tts_template,
                    None,
                )
            };

        let message = render_tpl(&template);

        let sound_url = if sound_enabled {
            match sound_file {
                Some(ref f) if !f.is_empty() => Some(format!("/api/assets/{f}")),
                _ => {
                    let event_name = format!("{kind:?}").to_lowercase();
                    Some(format!("/api/sounds/default/{event_name}"))
                }
            }
        } else {
            None
        };

        let tts_text = if tts_cfg.alert_tts_enabled && rule_tts_enabled {
            let tpl = if rule_tts_tpl.trim().is_empty() {
                &message
            } else {
                &rule_tts_tpl
            };
            let rendered = render_tpl(tpl);
            let trimmed = rendered.trim().to_string();
            (!trimmed.is_empty()).then_some(trimmed)
        } else {
            None
        };

        let payload = AlertPayload {
            id: uuid::Uuid::new_v4().to_string(),
            kind,
            user: display_user,
            message,
            gift_name,
            count: count.max(1),
            diamonds,
            months: months.max(1),
            avatar_url,
            accent_color,
            duration_ms,
            animation,
            sound_url,
            sound_volume,
            tts_text: tts_text.clone(),
            tts_lang: tts_cfg.alert_tts_lang.clone(),
            tts_volume: tts_cfg.alert_tts_volume,
            tts_rate: tts_cfg.alert_tts_rate,
            tts_private: tts_cfg.alert_tts_private,
            custom_rule_name,
            simulated,
            timestamp: Utc::now(),
        };

        if tts_cfg.alert_tts_private {
            if let Some(speech) = tts_text {
                let _ = self.tts_player.enqueue(
                    crate::tts_player::TtsSpeakJob {
                        text: speech,
                        lang: tts_cfg.alert_tts_lang,
                        voice: tts_cfg.alert_tts_voice,
                        volume: tts_cfg.alert_tts_volume,
                        rate: tts_cfg.alert_tts_rate,
                        output_device: Some(tts_cfg.comment_tts_output_device),
                        bypass_pause: false,
                    },
                    0,
                );
            }
        }

        let _ = self.alert_tx.send(AlertQueueCommand::Enqueue(payload)).await;
    }

    pub async fn handle_chat(
        &self,
        user: String,
        comment: String,
        avatar_url: Option<String>,
        simulated: bool,
    ) {
        self.handle_chat_with_roles(
            user,
            comment,
            avatar_url,
            crate::music::ViewerRoles::everyone(),
            simulated,
        )
        .await;
    }

    pub async fn handle_chat_with_roles(
        &self,
        user: String,
        comment: String,
        avatar_url: Option<String>,
        roles: crate::music::ViewerRoles,
        simulated: bool,
    ) {
        let display_user = if user.trim().is_empty() {
            "TikTok Viewer".to_string()
        } else {
            user.trim().to_string()
        };
        let clean_comment = comment.trim().to_string();
        if clean_comment.is_empty() {
            return;
        }
        let now = Utc::now();
        let (tts_cfg, music_cfg) = {
            let cfg = self.config.read().await;
            (cfg.tts.clone(), cfg.music.clone())
        };
        let mut effective_roles = roles.clone();
        if self.gifters.read().await.is_top_gifter_in_rank(&display_user, 1) {
            effective_roles.is_top_gifter = true;
        }
        let chat_role_key = Some(effective_roles.role_key().to_string());
        let entry = {
            let mut state = self.state.write().await;
            state.push_log_rich(
                "chat",
                display_user.clone(),
                clean_comment.clone(),
                simulated,
                chat_role_key,
                avatar_url.clone(),
            )
        };

        if let Some(cmd) = crate::music::parse_music_command(&clean_comment, &music_cfg) {
            if music_cfg.enabled || music_cfg.builtin_player_enabled || simulated {
                let c = self.clone();
                let u = display_user.clone();
                let mut r = roles.clone();
                let max_rank = music_cfg.top_gifter_max_rank.clamp(1, 20) as usize;
                if self.gifters.read().await.is_top_gifter_in_rank(&u, max_rank) {
                    r.is_top_gifter = true;
                }
                tokio::spawn(async move {
                    match cmd {
                        crate::music::MusicChatCommand::Play { query } => {
                            let _ = crate::aeri::handle_song_request(&c, &u, &r, &query, simulated, false).await;
                        }
                        crate::music::MusicChatCommand::Skip => {
                            let _ = crate::aeri::handle_skip_command(&c, &u, &r, simulated, false).await;
                        }
                        crate::music::MusicChatCommand::Remove { index } => {
                            let _ = crate::aeri::handle_remove_command(&c, &u, &r, index, simulated, false).await;
                        }
                        crate::music::MusicChatCommand::Up { index } => {
                            let _ = crate::aeri::handle_up_command(&c, &u, &r, index, simulated, false).await;
                        }
                    }
                });
            }
        }

        if tts_cfg.comment_tts_enabled {
            let min_len = tts_cfg.comment_tts_min_len.max(1) as usize;
            let pass_len = clean_comment.chars().count() >= min_len;
            let pass_cmd = !tts_cfg.comment_tts_ignore_commands
                || (!clean_comment.starts_with('!') && !clean_comment.starts_with(';'));
            if pass_len && pass_cmd {
                let tpl = if tts_cfg.comment_tts_template.trim().is_empty() {
                    "{user} bilang: {comment}"
                } else {
                    tts_cfg.comment_tts_template.as_str()
                };
                let rendered = tpl
                    .replace("{user}", &display_user)
                    .replace("{comment}", &clean_comment);
                let _ = self.tts_player.enqueue(
                    crate::tts_player::TtsSpeakJob {
                        text: rendered,
                        lang: tts_cfg.comment_tts_lang,
                        voice: tts_cfg.comment_tts_voice,
                        volume: tts_cfg.comment_tts_volume,
                        rate: tts_cfg.comment_tts_rate,
                        output_device: Some(tts_cfg.comment_tts_output_device),
                        bypass_pause: false,
                    },
                    tts_cfg.comment_tts_cooldown_ms,
                );
            }
        }
        self.broadcast(WsMessage::EventLog(entry));
        self.broadcast(WsMessage::Chat {
            id: uuid::Uuid::new_v4().to_string(),
            user: display_user,
            comment: clean_comment,
            avatar_url,
            simulated,
            timestamp: now,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn top_likers_ranks_and_clears_simulated_only() {
        let mut s = RuntimeState::default();
        s.record_liker("Alice", 50, false);
        s.record_liker("Bob", 120, true);
        s.record_liker("Alice", 30, false);
        s.record_liker("Cara", 200, true);
        assert_eq!(s.top_likers.len(), 3);
        assert_eq!(s.top_likers[0].user, "Cara");
        assert_eq!(s.top_likers[0].likes, 200);
        assert_eq!(s.top_likers[1].user, "Bob");
        assert_eq!(s.top_likers[2].user, "Alice");
        assert_eq!(s.top_likers[2].likes, 80);

        s.clear_simulated_likers();
        assert_eq!(s.top_likers.len(), 1);
        assert_eq!(s.top_likers[0].user, "Alice");
        assert_eq!(s.top_likers[0].likes, 80);
    }

    #[test]
    fn ws_message_type_names_match_frontend() {
        let msg = WsMessage::TikTokStatus {
            status: TikTokStatus::Connected,
            username: Some(".forminge".to_string()),
            room_id: Some("123".to_string()),
            error: None,
        };
        let v = serde_json::to_value(&msg).unwrap();
        assert_eq!(v["type"], "tiktok_status");
        assert_eq!(v["data"]["status"], "connected");
        assert_eq!(v["data"]["username"], ".forminge");
        assert_eq!(v["data"]["room_id"], "123");

        assert_eq!(serde_json::to_value(WsMessage::AlertClear).unwrap()["type"], "alert_clear");
        assert_eq!(serde_json::to_value(WsMessage::EventsCleared).unwrap()["type"], "events_cleared");
        assert_eq!(serde_json::to_value(WsMessage::SimStatus { running: true }).unwrap()["type"], "sim_status");
        assert_eq!(serde_json::to_value(WsMessage::ConfigUpdated(serde_json::json!({}))).unwrap()["type"], "config_updated");
    }
}
