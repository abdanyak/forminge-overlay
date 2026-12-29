use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::time::{Duration, Instant};

use crate::config::MusicOverlayConfig;

pub const DEFAULT_AERI_WS_URL: &str = "ws://127.0.0.1:26540";
const MAX_TRACKED_USERS: usize = 500;
const MAX_REQUESTER_TRACKS: usize = 100;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ViewerRoles {
    pub is_follower: bool,
    pub is_friend: bool,
    pub is_subscriber: bool,
    pub is_moderator: bool,
    pub is_anchor: bool,
}

impl ViewerRoles {
    pub fn everyone() -> Self {
        Self::default()
    }

    pub fn from_role_key(key: &str) -> Self {
        match key.trim().to_ascii_lowercase().as_str() {
            "follower" => Self { is_follower: true, ..Default::default() },
            "friend" | "teman" => Self { is_follower: true, is_friend: true, ..Default::default() },
            "subscriber" | "superfan" | "sub" => Self { is_follower: true, is_subscriber: true, ..Default::default() },
            "moderator" | "mod" => Self { is_follower: true, is_moderator: true, ..Default::default() },
            "host" | "anchor" => Self { is_follower: true, is_friend: true, is_subscriber: true, is_moderator: true, is_anchor: true },
            _ => Self::default(),
        }
    }

    pub fn badge_label(&self) -> &'static str {
        if self.is_anchor {
            "Host"
        } else if self.is_moderator {
            "Mod"
        } else if self.is_subscriber {
            "Sub/SF"
        } else if self.is_friend {
            "Teman"
        } else if self.is_follower {
            "Follower"
        } else {
            "Viewer"
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MusicTrack {
    pub id: String,
    pub index: Option<usize>,
    pub title: String,
    pub artist: String,
    pub album: Option<String>,
    pub cover_url: Option<String>,
    pub duration_secs: u64,
    pub requested_by: Option<String>,
    pub requester_role: Option<String>,
    pub from_gift: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MusicState {
    pub aeri_connected: bool,
    pub aeri_status: String, // "disabled" | "connecting" | "connected" | "error"
    pub aeri_error: Option<String>,
    pub aeri_url: String,
    pub playing: bool,
    pub liked: bool,
    pub disliked: bool,
    pub repeat: String,
    pub shuffle: bool,
    pub volume: f32,
    pub position_secs: u64,
    pub duration_secs: u64,
    pub current: Option<MusicTrack>,
    pub up_next: Vec<MusicTrack>,
    pub last_feedback: Option<String>,
    pub last_feedback_err: bool,
    pub total_requests: u64,
    pub gift_credit_users: usize,
    pub updated_at: Option<DateTime<Utc>>,
}

impl Default for MusicState {
    fn default() -> Self {
        Self {
            aeri_connected: false,
            aeri_status: "disabled".to_string(),
            aeri_error: None,
            aeri_url: DEFAULT_AERI_WS_URL.to_string(),
            playing: false,
            liked: false,
            disliked: false,
            repeat: "off".to_string(),
            shuffle: false,
            volume: 1.0,
            position_secs: 0,
            duration_secs: 0,
            current: None,
            up_next: Vec::new(),
            last_feedback: None,
            last_feedback_err: false,
            total_requests: 0,
            gift_credit_users: 0,
            updated_at: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct RequesterMeta {
    pub user: String,
    pub user_key: String,
    pub role: String,
    pub from_gift: bool,
}

#[derive(Debug, Clone, Default)]
pub struct ViewerGiftCredit {
    pub coins: u64,
    pub gift_credits: u32,
    pub last_gift_at: Option<Instant>,
}

#[derive(Default)]
pub struct MusicTracker {
    /// FIFO queue per video_id so requester badge survives Aeri snapshot syncs.
    requesters: HashMap<String, VecDeque<RequesterMeta>>,
    /// Per-user gift coins/credits (bounded map).
    gift_credits: HashMap<String, ViewerGiftCredit>,
    /// Per-user command cooldown timestamps (bounded map).
    cooldowns: HashMap<String, Instant>,
    /// Total accepted song requests this session.
    pub total_requests: u64,
    /// Search TTL cache.
    pub search_cache: crate::music_resolver::SearchCache,
}

impl MusicTracker {
    fn user_key(name: &str) -> String {
        name.trim().to_ascii_lowercase()
    }

    pub fn record_requester(&mut self, video_id: &str, user: &str, role: &str, from_gift: bool) {
        if self.requesters.len() >= MAX_REQUESTER_TRACKS && !self.requesters.contains_key(video_id) {
            if let Some(first_key) = self.requesters.keys().next().cloned() {
                self.requesters.remove(&first_key);
            }
        }
        let q = self.requesters.entry(video_id.to_string()).or_default();
        if q.len() >= 8 {
            q.pop_front();
        }
        q.push_back(RequesterMeta {
            user: user.trim().to_string(),
            user_key: Self::user_key(user),
            role: role.to_string(),
            from_gift,
        });
        self.total_requests = self.total_requests.saturating_add(1);
    }

    pub fn lookup_requester(&self, video_id: &str, occ_index: usize) -> Option<&RequesterMeta> {
        self.requesters.get(video_id).and_then(|q| q.get(occ_index))
    }

    pub fn remove_requester_for(&mut self, video_id: &str) {
        if let Some(q) = self.requesters.get_mut(video_id) {
            q.pop_front();
            if q.is_empty() {
                self.requesters.remove(video_id);
            }
        }
    }

    pub fn add_gift_credit(
        &mut self,
        user: &str,
        gift_name: Option<&str>,
        diamonds: u64,
        count: u64,
        cfg: &MusicOverlayConfig,
    ) {
        let key = Self::user_key(user);
        if key.is_empty() {
            return;
        }
        if self.gift_credits.len() >= MAX_TRACKED_USERS && !self.gift_credits.contains_key(&key) {
            if let Some(oldest) = self
                .gift_credits
                .iter()
                .min_by_key(|(_, v)| v.last_gift_at)
                .map(|(k, _)| k.clone())
            {
                self.gift_credits.remove(&oldest);
            }
        }
        let entry = self.gift_credits.entry(key).or_default();
        entry.coins = entry.coins.saturating_add(diamonds);
        entry.last_gift_at = Some(Instant::now());

        let req_gift = cfg.gift_required_name.trim().to_ascii_lowercase();
        if !req_gift.is_empty() {
            let sent = gift_name.unwrap_or("").trim().to_ascii_lowercase();
            if sent == req_gift || sent.contains(&req_gift) {
                entry.gift_credits = entry.gift_credits.saturating_add(count.max(1).min(50) as u32);
            }
        }
    }

    pub fn gift_credit_users_count(&self) -> usize {
        self.gift_credits.values().filter(|v| v.coins > 0 || v.gift_credits > 0).count()
    }

    pub fn clear_gift_credits(&mut self) {
        self.gift_credits.clear();
    }

    pub fn check_cooldown(&self, user: &str, cooldown_secs: u64) -> Result<(), u64> {
        if cooldown_secs == 0 {
            return Ok(());
        }
        let key = Self::user_key(user);
        if let Some(last) = self.cooldowns.get(&key) {
            let elapsed = last.elapsed();
            let req = Duration::from_secs(cooldown_secs);
            if elapsed < req {
                return Err((req - elapsed).as_secs().max(1));
            }
        }
        Ok(())
    }

    pub fn mark_cooldown(&mut self, user: &str) {
        let key = Self::user_key(user);
        if self.cooldowns.len() >= MAX_TRACKED_USERS && !self.cooldowns.contains_key(&key) {
            self.cooldowns.retain(|_, ts| ts.elapsed() < Duration::from_secs(600));
            if self.cooldowns.len() >= MAX_TRACKED_USERS {
                if let Some(oldest) = self
                    .cooldowns
                    .iter()
                    .min_by_key(|(_, ts)| *ts)
                    .map(|(k, _)| k.clone())
                {
                    self.cooldowns.remove(&oldest);
                }
            }
        }
        self.cooldowns.insert(key, Instant::now());
    }

    pub fn has_gift_access(&self, user: &str, cfg: &MusicOverlayConfig) -> bool {
        if !cfg.allow_gift {
            return false;
        }
        let key = Self::user_key(user);
        let Some(credit) = self.gift_credits.get(&key) else {
            return false;
        };
        if !cfg.gift_required_name.trim().is_empty() {
            return credit.gift_credits > 0 || (cfg.gift_min_coins > 0 && credit.coins >= cfg.gift_min_coins);
        }
        credit.coins >= cfg.gift_min_coins.max(1)
    }

    pub fn consume_gift_access(&mut self, user: &str, cfg: &MusicOverlayConfig) {
        if !cfg.gift_consume_credit {
            return;
        }
        let key = Self::user_key(user);
        if let Some(credit) = self.gift_credits.get_mut(&key) {
            if !cfg.gift_required_name.trim().is_empty() && credit.gift_credits > 0 {
                credit.gift_credits -= 1;
            } else {
                let cost = cfg.gift_min_coins.max(1);
                credit.coins = credit.coins.saturating_sub(cost);
            }
        }
    }

    pub fn check_request_permission(
        &self,
        user: &str,
        roles: &ViewerRoles,
        cfg: &MusicOverlayConfig,
    ) -> Result<bool, String> {
        if roles.is_anchor {
            return Ok(false);
        }
        if cfg.allow_everyone {
            return Ok(false);
        }
        if cfg.allow_moderator && roles.is_moderator {
            return Ok(false);
        }
        if cfg.allow_subscriber && roles.is_subscriber {
            return Ok(false);
        }
        if cfg.allow_friend && roles.is_friend {
            return Ok(false);
        }
        if cfg.allow_follower && roles.is_follower {
            return Ok(false);
        }
        if self.has_gift_access(user, cfg) {
            return Ok(true);
        }
        if cfg.allow_gift {
            let need = if !cfg.gift_required_name.trim().is_empty() {
                format!("gift {} atau {} koin", cfg.gift_required_name.trim(), cfg.gift_min_coins.max(1))
            } else {
                format!("minimal {} koin gift", cfg.gift_min_coins.max(1))
            };
            return Err(format!("@{user} belum memenuhi syarat request lagu (perlu {need})."));
        }
        Err(format!("@{user} tidak memiliki izin untuk request lagu."))
    }

    pub fn check_skip_permission(
        user: &str,
        roles: &ViewerRoles,
        current_requester: Option<&str>,
        cfg: &MusicOverlayConfig,
    ) -> Result<(), String> {
        if roles.is_anchor || cfg.skip_allow_everyone {
            return Ok(());
        }
        if cfg.skip_allow_moderator && roles.is_moderator {
            return Ok(());
        }
        if cfg.skip_allow_subscriber && roles.is_subscriber {
            return Ok(());
        }
        if cfg.skip_allow_requester {
            if let Some(req) = current_requester {
                if Self::user_key(req) == Self::user_key(user) {
                    return Ok(());
                }
            }
        }
        Err(format!("@{user} tidak punya izin untuk !skip lagu ini."))
    }

    pub fn grant_simulated_gift(&mut self, user: &str, gift_name: &str, coins: u64, cfg: &MusicOverlayConfig) {
        self.add_gift_credit(user, Some(gift_name), coins, 1, cfg);
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MusicChatCommand {
    Play { query: String },
    Skip,
    Remove { index: Option<usize> },
}

fn match_cmd_prefix<'a>(text: &'a str, prefixes: &[String]) -> Option<&'a str> {
    let trimmed = text.trim();
    let (head, tail) = match trimmed.find(char::is_whitespace) {
        Some(idx) => (&trimmed[..idx], trimmed[idx..].trim()),
        None => (trimmed, ""),
    };
    let head_low = head.to_ascii_lowercase();
    for p in prefixes {
        let p_low = p.trim().to_ascii_lowercase();
        if !p_low.is_empty() && head_low == p_low {
            return Some(tail);
        }
    }
    None
}

pub fn parse_music_command(comment: &str, cfg: &MusicOverlayConfig) -> Option<MusicChatCommand> {
    let text = comment.trim();
    if !text.starts_with('!') {
        return None;
    }

    let mut req_prefixes = vec!["!play".to_string(), "!req".to_string()];
    if !cfg.req_prefix.trim().is_empty() {
        req_prefixes.push(cfg.req_prefix.trim().to_string());
    }
    if let Some(arg) = match_cmd_prefix(text, &req_prefixes) {
        if !arg.is_empty() {
            return Some(MusicChatCommand::Play {
                query: arg.to_string(),
            });
        }
        return None;
    }

    let mut skip_prefixes = vec!["!skip".to_string()];
    if !cfg.skip_prefix.trim().is_empty() {
        skip_prefixes.push(cfg.skip_prefix.trim().to_string());
    }
    if match_cmd_prefix(text, &skip_prefixes).is_some() {
        return Some(MusicChatCommand::Skip);
    }

    let mut rm_prefixes = vec!["!remove".to_string(), "!cancel".to_string()];
    if !cfg.remove_prefix.trim().is_empty() {
        rm_prefixes.push(cfg.remove_prefix.trim().to_string());
    }
    if let Some(arg) = match_cmd_prefix(text, &rm_prefixes) {
        let idx = if arg.is_empty() {
            None
        } else {
            arg.split_whitespace()
                .next()
                .and_then(|tok| tok.parse::<usize>().ok())
                .filter(|n| *n >= 1)
        };
        return Some(MusicChatCommand::Remove { index: idx });
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_play_req_skip_remove_cancel() {
        let cfg = MusicOverlayConfig::default();
        assert_eq!(
            parse_music_command("!play Hindia Evaluasi", &cfg),
            Some(MusicChatCommand::Play { query: "Hindia Evaluasi".into() })
        );
        assert_eq!(
            parse_music_command("!REQ https://open.spotify.com/track/4cOdK2wGLETKBW3PvgPWqT", &cfg),
            Some(MusicChatCommand::Play { query: "https://open.spotify.com/track/4cOdK2wGLETKBW3PvgPWqT".into() })
        );
        assert_eq!(parse_music_command("!skip", &cfg), Some(MusicChatCommand::Skip));
        assert_eq!(parse_music_command("!cancel", &cfg), Some(MusicChatCommand::Remove { index: None }));
        assert_eq!(parse_music_command("!remove 2", &cfg), Some(MusicChatCommand::Remove { index: Some(2) }));
        assert_eq!(parse_music_command("halo bang!", &cfg), None);
    }

    #[test]
    fn enforces_viewer_tiers_and_gift_credits() {
        let mut cfg = MusicOverlayConfig::default();
        cfg.allow_everyone = false;
        cfg.allow_follower = false;
        cfg.allow_friend = false;
        cfg.allow_subscriber = true;
        cfg.allow_moderator = true;
        cfg.allow_gift = true;
        cfg.gift_min_coins = 10;
        cfg.gift_consume_credit = true;

        let mut tracker = MusicTracker::default();
        assert!(tracker.check_request_permission("andi", &ViewerRoles::everyone(), &cfg).is_err());
        assert_eq!(
            tracker.check_request_permission("budi", &ViewerRoles::from_role_key("subscriber"), &cfg),
            Ok(false)
        );
        assert_eq!(
            tracker.check_request_permission("mod1", &ViewerRoles::from_role_key("moderator"), &cfg),
            Ok(false)
        );

        tracker.add_gift_credit("sari", Some("Doughnut"), 30, 1, &cfg);
        assert_eq!(
            tracker.check_request_permission("sari", &ViewerRoles::everyone(), &cfg),
            Ok(true)
        );
        tracker.consume_gift_access("sari", &cfg);
        assert_eq!(tracker.check_request_permission("sari", &ViewerRoles::everyone(), &cfg), Ok(true));
        tracker.consume_gift_access("sari", &cfg);
        tracker.consume_gift_access("sari", &cfg);
        assert!(tracker.check_request_permission("sari", &ViewerRoles::everyone(), &cfg).is_err());
    }
}
