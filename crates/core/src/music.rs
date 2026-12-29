use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::time::{Duration, Instant};

use crate::config::MusicOverlayConfig;

pub const DEFAULT_AERI_WS_URL: &str = "ws://127.0.0.1:26540";
const MAX_TRACKED_USERS: usize = 500;
const MAX_REQUESTER_TRACKS: usize = 100;
const MAX_LOCAL_QUEUE: usize = 100;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ViewerRoles {
    pub is_follower: bool,
    pub is_friend: bool,
    pub is_subscriber: bool,
    pub is_moderator: bool,
    pub is_top_gifter: bool,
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
            "top_gifter" | "topgift" | "top1" => Self { is_follower: true, is_top_gifter: true, ..Default::default() },
            "host" | "anchor" => Self {
                is_follower: true,
                is_friend: true,
                is_subscriber: true,
                is_moderator: true,
                is_top_gifter: true,
                is_anchor: true,
            },
            _ => Self::default(),
        }
    }

    pub fn badge_label(&self) -> &'static str {
        if self.is_anchor {
            "Host"
        } else if self.is_top_gifter {
            "Top #1"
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

    pub fn role_key(&self) -> &'static str {
        if self.is_anchor {
            "host"
        } else if self.is_top_gifter {
            "top_gifter"
        } else if self.is_moderator {
            "moderator"
        } else if self.is_subscriber {
            "subscriber"
        } else if self.is_friend {
            "friend"
        } else if self.is_follower {
            "follower"
        } else {
            "viewer"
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
    #[serde(default)]
    pub from_gift: bool,
    #[serde(default)]
    pub is_request: bool,
    #[serde(default)]
    pub boosted: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct MusicState {
    pub aeri_connected: bool,
    pub aeri_status: String, // "disabled" | "connecting" | "connected" | "error"
    pub aeri_error: Option<String>,
    pub aeri_url: String,
    pub player_source: String, // "idle" | "aeri" | "builtin" | "web"
    pub ytdlp_available: bool,
    pub ytdlp_status: String, // "ready" | "missing" | "downloading" | "error"
    pub playing: bool,
    pub liked: bool,
    pub disliked: bool,
    pub repeat: String,
    pub shuffle: bool,
    pub volume: f32,
    pub position_secs: u64,
    pub duration_secs: u64,
    pub current: Option<MusicTrack>,
    /// Priority queue: viewer song requests always play BEFORE playlist_queue.
    pub request_queue: Vec<MusicTrack>,
    /// Background playlist / recommendation queue.
    pub playlist_queue: Vec<MusicTrack>,
    /// Combined queue view (`request_queue ++ playlist_queue`) kept for overlays/backward compat.
    pub up_next: Vec<MusicTrack>,
    pub last_feedback: Option<String>,
    pub last_feedback_err: bool,
    pub total_requests: u64,
    pub top_gifter_name: Option<String>,
    pub updated_at: Option<DateTime<Utc>>,
}

impl Default for MusicState {
    fn default() -> Self {
        Self {
            aeri_connected: false,
            aeri_status: "disabled".to_string(),
            aeri_error: None,
            aeri_url: DEFAULT_AERI_WS_URL.to_string(),
            player_source: "idle".to_string(),
            ytdlp_available: false,
            ytdlp_status: "missing".to_string(),
            playing: false,
            liked: false,
            disliked: false,
            repeat: "off".to_string(),
            shuffle: false,
            volume: 0.8,
            position_secs: 0,
            duration_secs: 0,
            current: None,
            request_queue: Vec::new(),
            playlist_queue: Vec::new(),
            up_next: Vec::new(),
            last_feedback: None,
            last_feedback_err: false,
            total_requests: 0,
            top_gifter_name: None,
            updated_at: None,
        }
    }
}

impl MusicState {
    pub fn recompute_up_next(&mut self) {
        let mut combined = Vec::with_capacity(self.request_queue.len() + self.playlist_queue.len());
        combined.extend(self.request_queue.iter().cloned());
        combined.extend(self.playlist_queue.iter().cloned());
        self.up_next = combined;
    }
}

#[derive(Debug, Clone)]
pub struct RequesterMeta {
    pub user: String,
    pub user_key: String,
    pub role: String,
    pub boosted: bool,
}

#[derive(Default)]
pub struct MusicTracker {
    /// FIFO queue per video_id so requester badge survives Aeri snapshot syncs.
    requesters: HashMap<String, VecDeque<RequesterMeta>>,
    /// Local priority request queue (used by built-in/web player and to track Aeri priority).
    pub local_requests: Vec<MusicTrack>,
    /// Local background playlist / recommendation queue.
    pub local_playlist: Vec<MusicTrack>,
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

    pub fn record_requester(&mut self, video_id: &str, user: &str, role: &str, boosted: bool) {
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
            boosted,
        });
        self.total_requests = self.total_requests.saturating_add(1);
    }

    pub fn lookup_requester(&self, video_id: &str, occ_index: usize) -> Option<&RequesterMeta> {
        self.requesters.get(video_id).and_then(|q| q.get(occ_index))
    }

    pub fn has_requester(&self, video_id: &str) -> bool {
        self.requesters.get(video_id).is_some_and(|q| !q.is_empty())
    }

    pub fn remove_requester_for(&mut self, video_id: &str) {
        if let Some(q) = self.requesters.get_mut(video_id) {
            q.pop_front();
            if q.is_empty() {
                self.requesters.remove(video_id);
            }
        }
    }

    pub fn mark_requester_boosted(&mut self, video_id: &str, boosted: bool) {
        if let Some(q) = self.requesters.get_mut(video_id) {
            if let Some(meta) = q.front_mut() {
                meta.boosted = boosted;
            }
        }
    }

    pub fn push_local_request(&mut self, mut track: MusicTrack) {
        track.is_request = true;
        if self.local_requests.len() >= MAX_LOCAL_QUEUE {
            self.local_requests.remove(0);
        }
        self.local_requests.push(track);
        self.reindex_local_queues();
    }

    pub fn push_local_playlist(&mut self, mut track: MusicTrack) {
        track.is_request = false;
        track.boosted = false;
        if self.local_playlist.len() >= MAX_LOCAL_QUEUE {
            self.local_playlist.remove(0);
        }
        self.local_playlist.push(track);
        self.reindex_local_queues();
    }

    pub fn remove_local_playlist(&mut self, idx: usize) -> Option<MusicTrack> {
        if idx < self.local_playlist.len() {
            let removed = self.local_playlist.remove(idx);
            self.reindex_local_queues();
            Some(removed)
        } else {
            None
        }
    }

    pub fn remove_local_request(&mut self, idx: usize) -> Option<MusicTrack> {
        if idx < self.local_requests.len() {
            let removed = self.local_requests.remove(idx);
            self.reindex_local_queues();
            Some(removed)
        } else {
            None
        }
    }

    /// Reorders `local_requests` when Host drags or clicks ▲/▼.
    pub fn reorder_request(&mut self, from: usize, to: usize) -> bool {
        if from >= self.local_requests.len() || to >= self.local_requests.len() || from == to {
            return false;
        }
        let item = self.local_requests.remove(from);
        self.local_requests.insert(to, item);
        self.reindex_local_queues();
        true
    }

    /// Moves a request item up in priority (`"top"` -> index 0, `"step"` -> index - 1).
    pub fn boost_request(&mut self, from: usize, mode: &str) -> Option<usize> {
        if from >= self.local_requests.len() {
            return None;
        }
        let target = if mode == "step" {
            from.saturating_sub(1)
        } else {
            0
        };
        let mut item = self.local_requests.remove(from);
        item.boosted = true;
        self.local_requests.insert(target, item);
        self.reindex_local_queues();
        Some(target)
    }

    /// Pops the next song to play for the built-in/web player:
    /// ALWAYS drains `local_requests` (priority) first before falling back to `local_playlist`.
    pub fn pop_next_local_track(&mut self) -> Option<MusicTrack> {
        let next = if !self.local_requests.is_empty() {
            Some(self.local_requests.remove(0))
        } else if !self.local_playlist.is_empty() {
            Some(self.local_playlist.remove(0))
        } else {
            None
        };
        self.reindex_local_queues();
        next
    }

    pub fn reindex_local_queues(&mut self) {
        for (i, t) in self.local_requests.iter_mut().enumerate() {
            t.index = Some(i);
            t.is_request = true;
        }
        for (i, t) in self.local_playlist.iter_mut().enumerate() {
            t.index = Some(i);
            t.is_request = false;
        }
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

    /// Checks `!req`/`!play` permission across the 6 allowed categories (NO gift/coin credits).
    pub fn check_request_permission(
        &self,
        user: &str,
        roles: &ViewerRoles,
        cfg: &MusicOverlayConfig,
    ) -> Result<(), String> {
        if roles.is_anchor || cfg.allow_everyone {
            return Ok(());
        }
        if cfg.allow_moderator && roles.is_moderator {
            return Ok(());
        }
        if cfg.allow_top_gifter && roles.is_top_gifter {
            return Ok(());
        }
        if cfg.allow_subscriber && roles.is_subscriber {
            return Ok(());
        }
        if cfg.allow_friend && roles.is_friend {
            return Ok(());
        }
        if cfg.allow_follower && roles.is_follower {
            return Ok(());
        }
        Err(format!("@{user} tidak memiliki izin untuk request lagu."))
    }

    /// Checks `!skip` permission across the same 6 categories + optional current requester.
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
        if cfg.skip_allow_top_gifter && roles.is_top_gifter {
            return Ok(());
        }
        if cfg.skip_allow_subscriber && roles.is_subscriber {
            return Ok(());
        }
        if cfg.skip_allow_friend && roles.is_friend {
            return Ok(());
        }
        if cfg.skip_allow_follower && roles.is_follower {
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

    /// Checks `!revoke`/`!remove`/`!cancel` & `;revoke`/`;remove`/`;cancel` permissions.
    pub fn check_revoke_permission(
        user: &str,
        roles: &ViewerRoles,
        target_requester: Option<&str>,
        cfg: &MusicOverlayConfig,
    ) -> Result<(), String> {
        if roles.is_anchor || cfg.revoke_allow_everyone {
            return Ok(());
        }
        if cfg.revoke_allow_moderator && roles.is_moderator {
            return Ok(());
        }
        if cfg.revoke_allow_top_gifter && roles.is_top_gifter {
            return Ok(());
        }
        if cfg.revoke_allow_subscriber && roles.is_subscriber {
            return Ok(());
        }
        if cfg.revoke_allow_friend && roles.is_friend {
            return Ok(());
        }
        if cfg.revoke_allow_follower && roles.is_follower {
            return Ok(());
        }
        if cfg.revoke_allow_requester {
            if let Some(req) = target_requester {
                if Self::user_key(req) == Self::user_key(user) {
                    return Ok(());
                }
            }
        }
        Err(format!("@{user} tidak punya izin untuk menghapus lagu dari antrean."))
    }

    /// Checks `!up`/`;up` permission: STRICTLY Top Gift 1..=N (or Host/Anchor).
    pub fn check_up_permission(
        user: &str,
        roles: &ViewerRoles,
        cfg: &MusicOverlayConfig,
    ) -> Result<(), String> {
        if roles.is_anchor {
            return Ok(());
        }
        if !cfg.up_enabled {
            return Err("Command !up sedang dinonaktifkan.".to_string());
        }
        if roles.is_top_gifter {
            return Ok(());
        }
        let max_r = cfg.top_gifter_max_rank.clamp(1, 20);
        if max_r <= 1 {
            Err(format!("@{user} — command !up/;up khusus Top Gift No.1."))
        } else {
            Err(format!("@{user} — command !up/;up khusus Top Gift 1–{max_r}."))
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MusicChatCommand {
    Play { query: String },
    Skip,
    Remove { index: Option<usize> },
    Up { index: Option<usize> },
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

fn parse_optional_pos(arg: &str) -> Option<usize> {
    if arg.is_empty() {
        None
    } else {
        arg.split_whitespace()
            .next()
            .and_then(|tok| tok.trim_start_matches('#').parse::<usize>().ok())
            .filter(|n| *n >= 1)
    }
}

pub fn parse_music_command(comment: &str, cfg: &MusicOverlayConfig) -> Option<MusicChatCommand> {
    let text = comment.trim();
    if !text.starts_with('!') && !text.starts_with(';') {
        return None;
    }

    if text.starts_with('!') {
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
    }

    let mut rm_prefixes = vec![
        "!revoke".to_string(),
        "!remove".to_string(),
        "!cancel".to_string(),
        ";revoke".to_string(),
        ";remove".to_string(),
        ";cancel".to_string(),
    ];
    if !cfg.remove_prefix.trim().is_empty() {
        rm_prefixes.push(cfg.remove_prefix.trim().to_string());
    }
    if let Some(arg) = match_cmd_prefix(text, &rm_prefixes) {
        return Some(MusicChatCommand::Remove {
            index: parse_optional_pos(arg),
        });
    }

    let mut up_prefixes = vec!["!up".to_string(), ";up".to_string()];
    if !cfg.up_prefix.trim().is_empty() {
        up_prefixes.push(cfg.up_prefix.trim().to_string());
    }
    if let Some(arg) = match_cmd_prefix(text, &up_prefixes) {
        return Some(MusicChatCommand::Up {
            index: parse_optional_pos(arg),
        });
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk_track(id: &str, title: &str, is_req: bool) -> MusicTrack {
        MusicTrack {
            id: id.into(),
            index: None,
            title: title.into(),
            artist: "Artist".into(),
            album: None,
            cover_url: None,
            duration_secs: 180,
            requested_by: if is_req { Some("user".into()) } else { None },
            requester_role: None,
            from_gift: false,
            is_request: is_req,
            boosted: false,
        }
    }

    #[test]
    fn parses_all_music_command_aliases_including_semicolon() {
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
        assert_eq!(parse_music_command("!revoke", &cfg), Some(MusicChatCommand::Remove { index: None }));
        assert_eq!(parse_music_command(";revoke 2", &cfg), Some(MusicChatCommand::Remove { index: Some(2) }));
        assert_eq!(parse_music_command(";remove #3", &cfg), Some(MusicChatCommand::Remove { index: Some(3) }));
        assert_eq!(parse_music_command(";cancel", &cfg), Some(MusicChatCommand::Remove { index: None }));
        assert_eq!(parse_music_command("!up", &cfg), Some(MusicChatCommand::Up { index: None }));
        assert_eq!(parse_music_command(";up 4", &cfg), Some(MusicChatCommand::Up { index: Some(4) }));
        assert_eq!(parse_music_command("halo bang!", &cfg), None);
    }

    #[test]
    fn enforces_top_gifter_no1_and_six_categories() {
        let mut cfg = MusicOverlayConfig::default();
        cfg.allow_everyone = false;
        cfg.allow_follower = false;
        cfg.allow_friend = false;
        cfg.allow_subscriber = false;
        cfg.allow_moderator = false;
        cfg.allow_top_gifter = true;
        cfg.skip_allow_everyone = false;
        cfg.skip_allow_follower = true;
        cfg.skip_allow_top_gifter = true;
        cfg.revoke_allow_everyone = false;
        cfg.revoke_allow_top_gifter = true;
        cfg.revoke_allow_requester = true;

        let tracker = MusicTracker::default();
        let top1 = ViewerRoles { is_top_gifter: true, ..Default::default() };
        let mod_user = ViewerRoles::from_role_key("moderator");
        let follower = ViewerRoles::from_role_key("follower");

        // !req restricted strictly to Top Gift No.1
        assert!(tracker.check_request_permission("andi", &ViewerRoles::everyone(), &cfg).is_err());
        assert!(tracker.check_request_permission("mod1", &mod_user, &cfg).is_err());
        assert!(tracker.check_request_permission("sultan", &top1, &cfg).is_ok());

        // !skip allows follower and top gifter #1
        assert!(MusicTracker::check_skip_permission("andi", &ViewerRoles::everyone(), Some("other"), &cfg).is_err());
        assert!(MusicTracker::check_skip_permission("fol", &follower, Some("other"), &cfg).is_ok());
        assert!(MusicTracker::check_skip_permission("sultan", &top1, Some("other"), &cfg).is_ok());

        // !revoke allows owner and top gifter #1
        assert!(MusicTracker::check_revoke_permission("andi", &ViewerRoles::everyone(), Some("owner"), &cfg).is_err());
        assert!(MusicTracker::check_revoke_permission("owner", &ViewerRoles::everyone(), Some("owner"), &cfg).is_ok());
        assert!(MusicTracker::check_revoke_permission("sultan", &top1, Some("owner"), &cfg).is_ok());

        // !up strictly Top Gift No.1 or Host
        assert!(MusicTracker::check_up_permission("mod1", &mod_user, &cfg).is_err());
        assert!(MusicTracker::check_up_permission("fol", &follower, &cfg).is_err());
        assert!(MusicTracker::check_up_permission("sultan", &top1, &cfg).is_ok());
        assert!(MusicTracker::check_up_permission("host", &ViewerRoles::from_role_key("host"), &cfg).is_ok());
    }

    #[test]
    fn drains_request_queue_before_playlist_and_supports_boost_and_reorder() {
        let mut tracker = MusicTracker::default();
        tracker.push_local_playlist(mk_track("p1", "Playlist 1", false));
        tracker.push_local_playlist(mk_track("p2", "Playlist 2", false));
        tracker.push_local_request(mk_track("r1", "Req 1", true));
        tracker.push_local_request(mk_track("r2", "Req 2", true));
        tracker.push_local_request(mk_track("r3", "Req 3", true));

        assert!(tracker.reorder_request(2, 1));
        assert_eq!(tracker.local_requests[1].id, "r3");

        let boosted_to = tracker.boost_request(1, "top").unwrap();
        assert_eq!(boosted_to, 0);
        assert_eq!(tracker.local_requests[0].id, "r3");
        assert!(tracker.local_requests[0].boosted);

        // Priority order: r3 -> r1 -> r2 -> p1 -> p2
        assert_eq!(tracker.pop_next_local_track().unwrap().id, "r3");
        assert_eq!(tracker.pop_next_local_track().unwrap().id, "r1");
        assert_eq!(tracker.pop_next_local_track().unwrap().id, "r2");
        assert_eq!(tracker.pop_next_local_track().unwrap().id, "p1");
        assert_eq!(tracker.pop_next_local_track().unwrap().id, "p2");
        assert!(tracker.pop_next_local_track().is_none());
    }
}
