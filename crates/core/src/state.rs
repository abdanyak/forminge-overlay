use crate::config::AppConfig;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::{broadcast, mpsc, watch, RwLock};

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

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
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersistedSession {
    pub like_count: u64,
    pub counters: SessionCounters,
    pub valorant: ValorantState,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeState {
    pub like_count: u64,
    pub last_tiktok_total_likes: u64,
    pub viewer_count: u64,
    pub recent_liker: Option<String>,
    pub tiktok_status: TikTokStatus,
    pub tiktok_username: Option<String>,
    pub tiktok_room_id: Option<String>,
    pub tiktok_error: Option<String>,
    pub counters: SessionCounters,
    pub valorant: ValorantState,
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
            tiktok_status: TikTokStatus::Disconnected,
            tiktok_username: None,
            tiktok_room_id: None,
            tiktok_error: None,
            counters: SessionCounters::default(),
            valorant: ValorantState::default(),
            audio: AudioState::default(),
            auto_sim_running: false,
            recent_events: VecDeque::new(),
        }
    }
}

impl RuntimeState {
    pub fn push_log(&mut self, kind: impl Into<String>, user: impl Into<String>, detail: impl Into<String>, simulated: bool) -> EventLogEntry {
        let entry = EventLogEntry {
            id: uuid::Uuid::new_v4().to_string(),
            kind: kind.into(),
            user: user.into(),
            detail: detail.into(),
            simulated,
            timestamp: Utc::now(),
        };
        if self.recent_events.len() >= 100 {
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
            }
        }
        state
    }

    pub fn save_session(&self, data_dir: &Path) {
        let saved = PersistedSession {
            like_count: self.like_count,
            counters: self.counters.clone(),
            valorant: self.valorant.clone(),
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
        viewer_count: u64,
    },
    Alert(AlertPayload),
    AlertClear,
    Avatar {
        level: f32,
        speaking: bool,
    },
    Valorant(ValorantState),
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
    pub ws_tx: broadcast::Sender<WsMessage>,
    pub alert_tx: mpsc::Sender<AlertQueueCommand>,
    pub tiktok_stop_tx: Arc<RwLock<Option<watch::Sender<bool>>>>,
    pub audio_reload_tx: watch::Sender<u64>,
    pub sim_stop_tx: Arc<RwLock<Option<watch::Sender<bool>>>>,
    pub valorant_refresh_tx: mpsc::Sender<()>,
    pub http_client: reqwest::Client,
    session_dirty: Arc<std::sync::atomic::AtomicBool>,
}

impl AppContext {
    pub fn new(
        data_dir: PathBuf,
        config: AppConfig,
        alert_tx: mpsc::Sender<AlertQueueCommand>,
        audio_reload_tx: watch::Sender<u64>,
        valorant_refresh_tx: mpsc::Sender<()>,
    ) -> Self {
        let state = RuntimeState::load_session(&data_dir);
        let (ws_tx, _) = broadcast::channel(512);
        let http_client = reqwest::Client::builder()
            .user_agent(format!("FormingeOverlay/{}", APP_VERSION))
            .timeout(std::time::Duration::from_secs(12))
            .build()
            .unwrap_or_default();

        Self {
            data_dir,
            config: Arc::new(RwLock::new(config)),
            state: Arc::new(RwLock::new(state)),
            ws_tx,
            alert_tx,
            tiktok_stop_tx: Arc::new(RwLock::new(None)),
            audio_reload_tx,
            sim_stop_tx: Arc::new(RwLock::new(None)),
            valorant_refresh_tx,
            http_client,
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
        let (total, actual_delta, goal, viewers, broadcast_liker) = {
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
            // Only track recent_liker from real TikTok Live events so Simulator tests
            // never leave dummy viewer names stuck on the live overlay.
            let broadcast_liker = if !simulated {
                if let Some(ref u) = user {
                    if !u.is_empty() {
                        state.recent_liker = Some(u.clone());
                    }
                }
                user.clone()
            } else {
                None
            };
            let entry = state.push_log(
                "like",
                user.clone().unwrap_or_else(|| "Viewer".to_string()),
                format!("+{actual_delta} likes"),
                simulated,
            );
            let _ = self.ws_tx.send(WsMessage::EventLog(entry));
            (state.like_count, actual_delta, cfg.likes.goal, state.viewer_count, broadcast_liker)
        };

        self.broadcast(WsMessage::Likes {
            total,
            delta: actual_delta,
            goal,
            recent_liker: broadcast_liker,
            viewer_count: viewers,
        });
        if !simulated {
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
            let entry = state.push_log(kind_str, display_user.clone(), detail, simulated);
            (state.counters.clone(), entry)
        };

        self.broadcast(WsMessage::Counters(counters));
        self.broadcast(WsMessage::EventLog(log_entry));
        self.persist_session().await;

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
            tts_text,
            tts_lang: tts_cfg.alert_tts_lang,
            tts_volume: tts_cfg.alert_tts_volume,
            tts_rate: tts_cfg.alert_tts_rate,
            tts_private: tts_cfg.alert_tts_private,
            custom_rule_name,
            simulated,
            timestamp: Utc::now(),
        };

        let _ = self.alert_tx.send(AlertQueueCommand::Enqueue(payload)).await;
    }

    pub async fn handle_chat(
        &self,
        user: String,
        comment: String,
        avatar_url: Option<String>,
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
        let entry = {
            let mut state = self.state.write().await;
            state.push_log("chat", display_user.clone(), clean_comment.clone(), simulated)
        };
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
