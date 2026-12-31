use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    Id,
    En,
}

impl Default for Language {
    fn default() -> Self {
        Self::Id
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct TikTokConfig {
    pub username: String,
    pub auto_connect: bool,
    pub proxy: Option<String>,
}

impl Default for TikTokConfig {
    fn default() -> Self {
        Self {
            username: String::new(),
            auto_connect: false,
            proxy: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LikesOverlayConfig {
    pub goal: u64,
    pub title: String,
    pub show_goal_bar: bool,
    pub show_viewer_count: bool,
    pub show_recent_liker: bool,
    pub show_top_likers: bool,
    pub top_likers_count: u32,
    pub heart_particles: bool,
    pub accent_color: String,
    pub bg_color: String,
    pub bg_opacity: f32,
    pub text_color: String,
    pub font_size: u32,
    pub border_radius: u32,
    pub bar_height: u32,
    pub position: String, // "top" | "center" | "top-left" | "top-right" | "bottom-left" | "bottom-right"
}

impl Default for LikesOverlayConfig {
    fn default() -> Self {
        Self {
            goal: 10_000,
            title: "LIKE GOAL".to_string(),
            show_goal_bar: true,
            show_viewer_count: true,
            show_recent_liker: true,
            show_top_likers: true,
            top_likers_count: 5,
            heart_particles: true,
            accent_color: "#111111".to_string(),
            bg_color: "#ffffff".to_string(),
            bg_opacity: 0.96,
            text_color: "#111111".to_string(),
            font_size: 22,
            border_radius: 18,
            bar_height: 12,
            position: "top".to_string(),
        }
    }
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct GoalItemConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    pub title: String,
    pub target: u64,
    pub unit: String,
    pub accent_color: String,
    pub use_theme_color: bool,
    pub show_percent: bool,
    pub bar_height: u32,
}

impl Default for GoalItemConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            title: "TARGET LIKES".to_string(),
            target: 10_000,
            unit: "Likes".to_string(),
            accent_color: "#0ea5e9".to_string(),
            use_theme_color: false,
            show_percent: true,
            bar_height: 26,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct GoalsConfig {
    pub likes: GoalItemConfig,
    pub followers: GoalItemConfig,
    pub shares: GoalItemConfig,
    pub subscribers: GoalItemConfig,
    pub coins: GoalItemConfig,
    pub viewers: GoalItemConfig,
}

impl Default for GoalsConfig {
    fn default() -> Self {
        Self {
            likes: GoalItemConfig {
                enabled: true,
                title: "TARGET LIKES".to_string(),
                target: 10_000,
                unit: "Likes".to_string(),
                accent_color: "#0ea5e9".to_string(),
                use_theme_color: false,
                show_percent: true,
                bar_height: 26,
            },
            followers: GoalItemConfig {
                enabled: true,
                title: "NEW FOLLOWERS".to_string(),
                target: 200,
                unit: "Followers".to_string(),
                accent_color: "#0d9488".to_string(),
                use_theme_color: false,
                show_percent: true,
                bar_height: 26,
            },
            shares: GoalItemConfig {
                enabled: true,
                title: "TARGET SHARED".to_string(),
                target: 10,
                unit: "Shares".to_string(),
                accent_color: "#f97316".to_string(),
                use_theme_color: false,
                show_percent: true,
                bar_height: 26,
            },
            subscribers: GoalItemConfig {
                enabled: true,
                title: "NEW SUBSCRIBERS".to_string(),
                target: 100,
                unit: "Subscribers".to_string(),
                accent_color: "#9333ea".to_string(),
                use_theme_color: false,
                show_percent: true,
                bar_height: 26,
            },
            coins: GoalItemConfig {
                enabled: true,
                title: "TARGET COINS".to_string(),
                target: 100,
                unit: "Coins".to_string(),
                accent_color: "#eab308".to_string(),
                use_theme_color: false,
                show_percent: true,
                bar_height: 26,
            },
            viewers: GoalItemConfig {
                enabled: true,
                title: "VIEWER COUNTS".to_string(),
                target: 10,
                unit: "Viewers".to_string(),
                accent_color: "#1d4ed8".to_string(),
                use_theme_color: false,
                show_percent: true,
                bar_height: 26,
            },
        }
    }
}

impl GoalsConfig {
    pub fn item(&self, kind: &str) -> Option<&GoalItemConfig> {
        match kind {
            "likes" => Some(&self.likes),
            "followers" | "follow" => Some(&self.followers),
            "shares" | "share" => Some(&self.shares),
            "subscribers" | "subscribe" | "subscribes" => Some(&self.subscribers),
            "coins" | "coin" | "diamonds" => Some(&self.coins),
            "viewers" | "viewer" => Some(&self.viewers),
            _ => None,
        }
    }

    pub fn item_mut(&mut self, kind: &str) -> Option<&mut GoalItemConfig> {
        match kind {
            "likes" => Some(&mut self.likes),
            "followers" | "follow" => Some(&mut self.followers),
            "shares" | "share" => Some(&mut self.shares),
            "subscribers" | "subscribe" | "subscribes" => Some(&mut self.subscribers),
            "coins" | "coin" | "diamonds" => Some(&mut self.coins),
            "viewers" | "viewer" => Some(&mut self.viewers),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AlertEventRule {
    pub enabled: bool,
    pub template: String,
    pub accent_color: String,
    pub duration_ms: u64,
    pub animation: String, // "slide-up" | "slide-down" | "pop" | "fade"
    pub sound_enabled: bool,
    pub sound_volume: f32,
    pub sound_file: Option<String>,
    pub min_diamonds: u64,
    pub tts_enabled: bool,
    pub tts_template: String,
}

impl Default for AlertEventRule {
    fn default() -> Self {
        Self {
            enabled: true,
            template: "{user} interacted!".to_string(),
            accent_color: "#111111".to_string(),
            duration_ms: 4200,
            animation: "slide-up".to_string(),
            sound_enabled: true,
            sound_volume: 0.65,
            sound_file: None,
            min_diamonds: 0,
            tts_enabled: false,
            tts_template: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomGiftRule {
    pub id: String,
    pub enabled: bool,
    pub gift_name: String,
    pub match_mode: String, // "exact" | "contains"
    pub template: String,
    pub accent_color: String,
    pub duration_ms: u64,
    pub animation: String,
    pub sound_enabled: bool,
    pub sound_volume: f32,
    pub sound_file: Option<String>,
    pub tts_enabled: bool,
    pub tts_template: String,
}

impl Default for CustomGiftRule {
    fn default() -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            enabled: true,
            gift_name: String::new(),
            match_mode: "exact".to_string(),
            template: "WAH! {user} mengirim {count}× {gift}!".to_string(),
            accent_color: "#111111".to_string(),
            duration_ms: 5500,
            animation: "pop".to_string(),
            sound_enabled: true,
            sound_volume: 0.85,
            sound_file: None,
            tts_enabled: true,
            tts_template: "Terima kasih {user} sudah mengirim {count} {gift}!".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AlertsOverlayConfig {
    pub enabled: bool,
    pub delay_between_ms: u64,
    pub font_size: u32,
    pub bg_color: String,
    pub bg_opacity: f32,
    pub text_color: String,
    pub border_radius: u32,
    pub position: String, // "top" | "center" | "bottom"
    pub show_avatar: bool,
    pub join: AlertEventRule,
    pub follow: AlertEventRule,
    pub subscribe: AlertEventRule,
    pub share: AlertEventRule,
    pub gift: AlertEventRule,
    pub custom_gifts: Vec<CustomGiftRule>,
}

impl Default for AlertsOverlayConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            delay_between_ms: 450,
            font_size: 20,
            bg_color: "#ffffff".to_string(),
            bg_opacity: 0.96,
            text_color: "#111111".to_string(),
            border_radius: 18,
            position: "top".to_string(),
            show_avatar: true,
            join: AlertEventRule {
                enabled: true,
                template: "{user} bergabung ke live".to_string(),
                accent_color: "#333333".to_string(),
                duration_ms: 2800,
                animation: "fade".to_string(),
                sound_enabled: false,
                sound_volume: 0.35,
                sound_file: None,
                min_diamonds: 0,
                tts_enabled: false,
                tts_template: "Selamat datang {user}".to_string(),
            },
            follow: AlertEventRule {
                enabled: true,
                template: "{user} baru saja follow!".to_string(),
                accent_color: "#111111".to_string(),
                duration_ms: 4200,
                animation: "slide-up".to_string(),
                sound_enabled: true,
                sound_volume: 0.65,
                sound_file: None,
                min_diamonds: 0,
                tts_enabled: true,
                tts_template: "Terima kasih {user} sudah follow!".to_string(),
            },
            subscribe: AlertEventRule {
                enabled: true,
                template: "{user} berlangganan! ({months} bulan)".to_string(),
                accent_color: "#111111".to_string(),
                duration_ms: 5200,
                animation: "pop".to_string(),
                sound_enabled: true,
                sound_volume: 0.75,
                sound_file: None,
                min_diamonds: 0,
                tts_enabled: true,
                tts_template: "Terima kasih {user} sudah berlangganan {months} bulan!".to_string(),
            },
            share: AlertEventRule {
                enabled: true,
                template: "{user} membagikan live ini!".to_string(),
                accent_color: "#222222".to_string(),
                duration_ms: 3800,
                animation: "slide-up".to_string(),
                sound_enabled: true,
                sound_volume: 0.55,
                sound_file: None,
                min_diamonds: 0,
                tts_enabled: false,
                tts_template: "Terima kasih {user} sudah share live!".to_string(),
            },
            gift: AlertEventRule {
                enabled: true,
                template: "{user} mengirim {count}× {gift}".to_string(),
                accent_color: "#111111".to_string(),
                duration_ms: 5000,
                animation: "pop".to_string(),
                sound_enabled: true,
                sound_volume: 0.8,
                sound_file: None,
                min_diamonds: 0,
                tts_enabled: true,
                tts_template: "Terima kasih {user} atas {count} {gift}!".to_string(),
            },
            custom_gifts: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AvatarOverlayConfig {
    pub mic_device: Option<String>,
    pub threshold: f32,
    pub release_ms: u64,
    pub smoothing: f32,
    pub gain: f32,
    pub idle_image: Option<String>,
    pub talking_image: Option<String>,
    pub bounce_enabled: bool,
    pub bounce_px: u32,
    pub glow_enabled: bool,
    pub glow_color: String,
    pub dim_when_idle: bool,
    pub idle_opacity: f32,
    pub grayscale_when_idle: bool,
    pub size_px: u32,
    pub flip_x: bool,
    pub name_tag: String,
    pub show_name_tag: bool,
    pub border_radius: u32,
}

impl Default for AvatarOverlayConfig {
    fn default() -> Self {
        Self {
            mic_device: None,
            threshold: 0.04,
            release_ms: 220,
            smoothing: 0.35,
            gain: 1.5,
            idle_image: None,
            talking_image: None,
            bounce_enabled: true,
            bounce_px: 14,
            glow_enabled: true,
            glow_color: "#111111".to_string(),
            dim_when_idle: true,
            idle_opacity: 0.72,
            grayscale_when_idle: false,
            size_px: 260,
            flip_x: false,
            name_tag: String::new(),
            show_name_tag: false,
            border_radius: 16,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ValorantOverlayConfig {
    pub riot_name: String,
    pub riot_tag: String,
    pub region: String,   // "ap" | "na" | "eu" | "kr" | "latam" | "br"
    pub platform: String, // "pc" | "console"
    pub api_key: String,
    pub poll_interval_secs: u64,
    pub auto_poll: bool,
    pub auto_track_session: bool,
    pub show_rank_icon: bool,
    pub show_riot_id: bool,
    pub show_rr_bar: bool,
    pub show_wl: bool,
    pub show_net_rr: bool,
    pub show_peak: bool,
    pub layout: String, // "card" | "compact" | "pill"
    pub accent_color: String,
    pub bg_color: String,
    pub bg_opacity: f32,
    pub text_color: String,
    pub border_radius: u32,
    pub font_size: u32,
}

impl Default for ValorantOverlayConfig {
    fn default() -> Self {
        Self {
            riot_name: String::new(),
            riot_tag: String::new(),
            region: "ap".to_string(),
            platform: "pc".to_string(),
            api_key: String::new(),
            poll_interval_secs: 90,
            auto_poll: true,
            auto_track_session: true,
            show_rank_icon: true,
            show_riot_id: true,
            show_rr_bar: true,
            show_wl: true,
            show_net_rr: true,
            show_peak: true,
            layout: "card".to_string(),
            accent_color: "#111111".to_string(),
            bg_color: "#ffffff".to_string(),
            bg_opacity: 0.96,
            text_color: "#111111".to_string(),
            border_radius: 18,
            font_size: 20,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct MlbbOverlayConfig {
    pub nickname: String,
    pub server_id: String,
    pub role_id: String,
    pub auth_jwt: String,
    pub sync_url: String,
    pub auto_sync_enabled: bool,
    pub auto_sync_interval_secs: u64,
    pub target_stars: i32,
    pub show_rank_icon: bool,
    pub show_nickname: bool,
    pub show_stars: bool,
    pub show_star_target: bool,
    pub show_star_bar: bool,
    pub show_wl: bool,
    pub show_net_stars: bool,
    pub show_peak: bool,
    pub layout: String, // "card" | "compact" | "pill"
    pub font_family: String, // "default" | "sans" | "mono" | "serif" | "display" | "rounded"
    pub scale: f32,
    pub accent_color: String,
    pub bg_color: String,
    pub bg_opacity: f32,
    pub text_color: String,
    pub border_radius: u32,
    pub font_size: u32,
}

impl Default for MlbbOverlayConfig {
    fn default() -> Self {
        Self {
            nickname: String::new(),
            server_id: String::new(),
            role_id: String::new(),
            auth_jwt: String::new(),
            sync_url: String::new(),
            auto_sync_enabled: false,
            auto_sync_interval_secs: 60,
            target_stars: 1000,
            show_rank_icon: true,
            show_nickname: false,
            show_stars: true,
            show_star_target: true,
            show_star_bar: true,
            show_wl: true,
            show_net_stars: false,
            show_peak: false,
            layout: "card".to_string(),
            font_family: "default".to_string(),
            scale: 1.0,
            accent_color: "#f5c84b".to_string(),
            bg_color: "#0e1526".to_string(),
            bg_opacity: 0.96,
            text_color: "#ffffff".to_string(),
            border_radius: 18,
            font_size: 20,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct MusicOverlayConfig {
    pub enabled: bool,
    pub requests_enabled: bool,
    pub aeri_ws_url: String,
    pub builtin_player_enabled: bool,
    pub builtin_volume: f32,
    pub output_device: String,
    pub req_prefix: String,
    pub skip_prefix: String,
    pub remove_prefix: String,
    pub up_prefix: String,
    // Viewer categories allowed to request songs (!play / !req) — 6 categories, NO gift/coin method
    pub allow_everyone: bool,
    pub allow_follower: bool,
    pub allow_friend: bool,
    pub allow_subscriber: bool,
    pub allow_moderator: bool,
    pub allow_top_gifter: bool,
    // !skip permissions (same 6 categories + optional requester)
    pub skip_allow_everyone: bool,
    pub skip_allow_follower: bool,
    pub skip_allow_friend: bool,
    pub skip_allow_subscriber: bool,
    pub skip_allow_moderator: bool,
    pub skip_allow_top_gifter: bool,
    pub skip_allow_requester: bool,
    // !revoke / !remove / !cancel / ;revoke / ;remove / ;cancel permissions (same 6 + optional owner)
    pub revoke_allow_everyone: bool,
    pub revoke_allow_follower: bool,
    pub revoke_allow_friend: bool,
    pub revoke_allow_subscriber: bool,
    pub revoke_allow_moderator: bool,
    pub revoke_allow_top_gifter: bool,
    pub revoke_allow_requester: bool,
    // !up / ;up (ONLY Top Gift 1..=N or Host)
    pub up_enabled: bool,
    pub up_mode: String, // "top" | "step"
    /// How many top gifters qualify for the Top Gift role (1 = #1 only, 3 = Top 1-3, up to 20).
    pub top_gifter_max_rank: u32,
    // Queue & moderation limits
    pub cooldown_secs: u64,
    pub max_queue_size: u32,
    pub max_duration_secs: u64,
    pub anti_duplicate: bool,
    // Overlay appearance
    pub show_cover: bool,
    pub show_progress: bool,
    pub show_requester: bool,
    pub show_queue: bool,
    pub queue_visible_count: u32,
    pub layout: String, // "card" | "compact" | "pill"
    pub accent_color: String,
    pub bg_color: String,
    pub bg_opacity: f32,
    pub text_color: String,
    pub border_radius: u32,
    pub font_size: u32,
}

impl Default for MusicOverlayConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            requests_enabled: true,
            aeri_ws_url: "ws://127.0.0.1:26540".to_string(),
            builtin_player_enabled: true,
            builtin_volume: 0.8,
            output_device: String::new(),
            req_prefix: "!req".to_string(),
            skip_prefix: "!skip".to_string(),
            remove_prefix: "!remove".to_string(),
            up_prefix: "!up".to_string(),
            allow_everyone: true,
            allow_follower: true,
            allow_friend: true,
            allow_subscriber: true,
            allow_moderator: true,
            allow_top_gifter: true,
            skip_allow_everyone: false,
            skip_allow_follower: false,
            skip_allow_friend: false,
            skip_allow_subscriber: false,
            skip_allow_moderator: true,
            skip_allow_top_gifter: true,
            skip_allow_requester: true,
            revoke_allow_everyone: false,
            revoke_allow_follower: false,
            revoke_allow_friend: false,
            revoke_allow_subscriber: false,
            revoke_allow_moderator: true,
            revoke_allow_top_gifter: true,
            revoke_allow_requester: true,
            up_enabled: true,
            up_mode: "top".to_string(),
            top_gifter_max_rank: 1,
            cooldown_secs: 15,
            max_queue_size: 20,
            max_duration_secs: 600,
            anti_duplicate: true,
            show_cover: true,
            show_progress: true,
            show_requester: true,
            show_queue: true,
            queue_visible_count: 5,
            layout: "card".to_string(),
            accent_color: "#111111".to_string(),
            bg_color: "#ffffff".to_string(),
            bg_opacity: 0.96,
            text_color: "#111111".to_string(),
            border_radius: 18,
            font_size: 18,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct GiftersOverlayConfig {
    pub title: String,
    pub mode: String, // "leaderboard" | "marquee"
    pub visible_count: u32,
    pub show_gift_count: bool,
    pub show_last_gift: bool,
    pub marquee_speed_secs: u32,
    pub accent_color: String,
    pub bg_color: String,
    pub bg_opacity: f32,
    pub text_color: String,
    pub border_radius: u32,
    pub font_size: u32,
}

impl Default for GiftersOverlayConfig {
    fn default() -> Self {
        Self {
            title: "TOP GIFTERS".to_string(),
            mode: "leaderboard".to_string(),
            visible_count: 5,
            show_gift_count: true,
            show_last_gift: true,
            marquee_speed_secs: 22,
            accent_color: "#111111".to_string(),
            bg_color: "#ffffff".to_string(),
            bg_opacity: 0.96,
            text_color: "#111111".to_string(),
            border_radius: 18,
            font_size: 18,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ThemeConfig {
    pub global: String,   // "flork-mono" | "neon-cyber" | "pastel-anime" | "manga-shonen" | "eva-mecha" | "ghibli-botanical" | "bc-asta" | "bc-yuno" | "bc-yami" | "transparent-minimal"
    pub likes: String,    // "inherit" | theme id
    pub alerts: String,
    pub avatar: String,
    pub valorant: String,
    pub mlbb: String,
    pub music: String,
    pub gifters: String,
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self {
            global: "flork-mono".to_string(),
            likes: "inherit".to_string(),
            alerts: "inherit".to_string(),
            avatar: "inherit".to_string(),
            valorant: "inherit".to_string(),
            mlbb: "inherit".to_string(),
            music: "inherit".to_string(),
            gifters: "inherit".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct TtsConfig {
    pub alert_tts_enabled: bool,
    pub alert_tts_private: bool,
    pub alert_tts_lang: String,
    pub alert_tts_voice: String,
    pub alert_tts_volume: f32,
    pub alert_tts_rate: f32,
    pub comment_tts_enabled: bool,
    pub comment_tts_lang: String,
    pub comment_tts_voice: String,
    pub comment_tts_volume: f32,
    pub comment_tts_rate: f32,
    pub comment_tts_template: String,
    pub comment_tts_min_len: usize,
    pub comment_tts_cooldown_ms: u64,
    pub comment_tts_ignore_commands: bool,
    pub comment_tts_output_device: String,
}

impl Default for TtsConfig {
    fn default() -> Self {
        Self {
            alert_tts_enabled: false,
            alert_tts_private: false,
            alert_tts_lang: "id".to_string(),
            alert_tts_voice: "default".to_string(),
            alert_tts_volume: 0.85,
            alert_tts_rate: 1.0,
            comment_tts_enabled: false,
            comment_tts_lang: "id".to_string(),
            comment_tts_voice: "default".to_string(),
            comment_tts_volume: 0.9,
            comment_tts_rate: 1.05,
            comment_tts_template: "{user} bilang: {comment}".to_string(),
            comment_tts_min_len: 2,
            comment_tts_cooldown_ms: 1200,
            comment_tts_ignore_commands: true,
            comment_tts_output_device: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CanvasItem {
    pub visible: bool,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub scale: f32,
    pub z: i32,
    pub flip_x: bool,
    pub flip_y: bool,
    pub rotation: f32,
}

impl Default for CanvasItem {
    fn default() -> Self {
        Self {
            visible: true,
            x: 20.0,
            y: 20.0,
            w: 480.0,
            h: 240.0,
            scale: 1.0,
            z: 1,
            flip_x: false,
            flip_y: false,
            rotation: 0.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CanvasConfig {
    pub orientation: String, // "landscape" | "portrait"
    pub width: u32,
    pub height: u32,
    pub likes: CanvasItem,
    pub alerts: CanvasItem,
    pub valorant: CanvasItem,
    pub mlbb: CanvasItem,
    pub avatar: CanvasItem,
    pub music: CanvasItem,
    pub gifters: CanvasItem,
    pub goals: CanvasItem,
    pub goal_followers: CanvasItem,
    pub goal_shares: CanvasItem,
    pub goal_subscribers: CanvasItem,
    pub goal_coins: CanvasItem,
    pub goal_viewers: CanvasItem,
}

impl Default for CanvasConfig {
    fn default() -> Self {
        Self {
            orientation: "landscape".to_string(),
            width: 1920,
            height: 1080,
            likes: CanvasItem {
                visible: true,
                x: 32.0,
                y: 32.0,
                w: 440.0,
                h: 175.0,
                scale: 1.0,
                z: 2,
                ..CanvasItem::default()
            },
            alerts: CanvasItem {
                visible: true,
                x: 1368.0,
                y: 32.0,
                w: 520.0,
                h: 112.0,
                scale: 1.0,
                z: 4,
                ..CanvasItem::default()
            },
            valorant: CanvasItem {
                visible: true,
                x: 32.0,
                y: 916.0,
                w: 440.0,
                h: 132.0,
                scale: 1.0,
                z: 2,
                ..CanvasItem::default()
            },
            mlbb: CanvasItem {
                visible: false,
                x: 32.0,
                y: 764.0,
                w: 440.0,
                h: 132.0,
                scale: 1.0,
                z: 2,
                ..CanvasItem::default()
            },
            avatar: CanvasItem {
                visible: true,
                x: 1608.0,
                y: 768.0,
                w: 280.0,
                h: 280.0,
                scale: 1.0,
                z: 3,
                ..CanvasItem::default()
            },
            music: CanvasItem {
                visible: false,
                x: 496.0,
                y: 800.0,
                w: 440.0,
                h: 248.0,
                scale: 1.0,
                z: 2,
                ..CanvasItem::default()
            },
            gifters: CanvasItem {
                visible: false,
                x: 1448.0,
                y: 220.0,
                w: 440.0,
                h: 260.0,
                scale: 1.0,
                z: 2,
                ..CanvasItem::default()
            },
            goals: CanvasItem {
                visible: false,
                x: 500.0,
                y: 32.0,
                w: 440.0,
                h: 86.0,
                scale: 1.0,
                z: 2,
                ..CanvasItem::default()
            },
            goal_followers: CanvasItem {
                visible: false,
                x: 500.0,
                y: 32.0,
                w: 440.0,
                h: 108.0,
                scale: 1.0,
                z: 2,
                ..CanvasItem::default()
            },
            goal_shares: CanvasItem {
                visible: false,
                x: 500.0,
                y: 152.0,
                w: 440.0,
                h: 108.0,
                scale: 1.0,
                z: 2,
                ..CanvasItem::default()
            },
            goal_subscribers: CanvasItem {
                visible: false,
                x: 500.0,
                y: 272.0,
                w: 440.0,
                h: 108.0,
                scale: 1.0,
                z: 2,
                ..CanvasItem::default()
            },
            goal_coins: CanvasItem {
                visible: false,
                x: 500.0,
                y: 392.0,
                w: 440.0,
                h: 108.0,
                scale: 1.0,
                z: 2,
                ..CanvasItem::default()
            },
            goal_viewers: CanvasItem {
                visible: false,
                x: 500.0,
                y: 512.0,
                w: 440.0,
                h: 108.0,
                scale: 1.0,
                z: 2,
                ..CanvasItem::default()
            },
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct UpdaterConfig {
    pub auto_check: bool,
    pub github_repo: String,
}

impl Default for UpdaterConfig {
    fn default() -> Self {
        Self {
            auto_check: true,
            github_repo: "abdanyak/forminge-overlay".to_string(),
        }
    }
}

pub const VALID_EVENT_KINDS: &[&str] = &["like", "follow", "gift", "share", "join", "chat", "music"];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct PipLogConfig {
    pub open: bool,
    pub pinned: bool,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub opacity: f32,
    pub transparent_bg: bool,
    pub filter: String, // legacy single filter ("all" | kind)
    pub filter_mode: String, // "all" | "include" | "exclude"
    pub filter_kinds: Vec<String>,
    pub font_size: u32,
}

impl Default for PipLogConfig {
    fn default() -> Self {
        Self {
            open: false,
            pinned: false,
            x: 1460,
            y: 24,
            width: 340,
            height: 420,
            opacity: 0.78,
            transparent_bg: true,
            filter: "all".to_string(),
            filter_mode: "all".to_string(),
            filter_kinds: Vec::new(),
            font_size: 12,
        }
    }
}

impl PipLogConfig {
    pub fn matches_kind(&self, kind: &str) -> bool {
        let k = kind.trim().to_ascii_lowercase();
        match self.filter_mode.as_str() {
            "include" => {
                if self.filter_kinds.is_empty() {
                    true
                } else {
                    self.filter_kinds.iter().any(|fk| fk == &k)
                }
            }
            "exclude" => !self.filter_kinds.iter().any(|fk| fk == &k),
            _ => self.filter == "all" || self.filter.eq_ignore_ascii_case(&k),
        }
    }

    pub fn filter_badge(&self) -> String {
        match self.filter_mode.as_str() {
            "include" if !self.filter_kinds.is_empty() => {
                let parts: Vec<String> = self.filter_kinds.iter().map(|s| format!("+{}", s.to_ascii_uppercase())).collect();
                parts.join(" ")
            }
            "exclude" if !self.filter_kinds.is_empty() => {
                let parts: Vec<String> = self.filter_kinds.iter().map(|s| format!("-{}", s.to_ascii_uppercase())).collect();
                parts.join(" ")
            }
            _ if self.filter != "all" => self.filter.to_ascii_uppercase(),
            _ => "ALL".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CanvasProfile {
    pub id: String,
    pub name: String,
    pub canvas: CanvasConfig,
}

impl Default for CanvasProfile {
    fn default() -> Self {
        Self {
            id: "default".to_string(),
            name: "Default".to_string(),
            canvas: CanvasConfig::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub language: Language,
    pub server_port: u16,
    pub start_minimized: bool,
    pub tiktok: TikTokConfig,
    pub likes: LikesOverlayConfig,
    pub goals: GoalsConfig,
    pub alerts: AlertsOverlayConfig,
    pub avatar: AvatarOverlayConfig,
    pub valorant: ValorantOverlayConfig,
    pub mlbb: MlbbOverlayConfig,
    pub music: MusicOverlayConfig,
    pub gifters: GiftersOverlayConfig,
    pub themes: ThemeConfig,
    pub tts: TtsConfig,
    pub canvas: CanvasConfig,
    pub canvas_profiles: Vec<CanvasProfile>,
    pub pip_log: PipLogConfig,
    pub updater: UpdaterConfig,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            language: Language::Id,
            server_port: 3847,
            start_minimized: false,
            tiktok: TikTokConfig::default(),
            likes: LikesOverlayConfig::default(),
            goals: GoalsConfig::default(),
            alerts: AlertsOverlayConfig::default(),
            avatar: AvatarOverlayConfig::default(),
            valorant: ValorantOverlayConfig::default(),
            mlbb: MlbbOverlayConfig::default(),
            music: MusicOverlayConfig::default(),
            gifters: GiftersOverlayConfig::default(),
            themes: ThemeConfig::default(),
            tts: TtsConfig::default(),
            canvas: CanvasConfig::default(),
            canvas_profiles: Vec::new(),
            pip_log: PipLogConfig::default(),
            updater: UpdaterConfig::default(),
        }
    }
}

fn sanitize_theme_id(id: &str, allow_inherit: bool) -> String {
    match id.trim() {
        "flork-mono"
        | "neon-cyber"
        | "pastel-anime"
        | "manga-shonen"
        | "eva-mecha"
        | "ghibli-botanical"
        | "bc-asta"
        | "bc-yuno"
        | "bc-yami"
        | "transparent-minimal" => id.trim().to_string(),
        "inherit" if allow_inherit => "inherit".to_string(),
        _ if allow_inherit => "inherit".to_string(),
        _ => "flork-mono".to_string(),
    }
}

fn sanitize_canvas(canvas: &mut CanvasConfig) {
    if canvas.orientation != "portrait" {
        canvas.orientation = "landscape".to_string();
    }
    if canvas.width == 0 || canvas.height == 0 {
        if canvas.orientation == "portrait" {
            canvas.width = 720;
            canvas.height = 1280;
        } else {
            canvas.width = 1280;
            canvas.height = 720;
        }
    }
    canvas.width = canvas.width.clamp(320, 3840);
    canvas.height = canvas.height.clamp(320, 3840);
    let max_w = canvas.width as f32;
    let max_h = canvas.height as f32;
    let max_dim = max_w.max(max_h);
    for item in [
        &mut canvas.likes,
        &mut canvas.alerts,
        &mut canvas.valorant,
        &mut canvas.mlbb,
        &mut canvas.avatar,
        &mut canvas.music,
        &mut canvas.gifters,
        &mut canvas.goals,
        &mut canvas.goal_followers,
        &mut canvas.goal_shares,
        &mut canvas.goal_subscribers,
        &mut canvas.goal_coins,
        &mut canvas.goal_viewers,
    ] {
        item.w = item.w.clamp(120.0, max_dim);
        item.h = item.h.clamp(40.0, max_dim);
        item.x = item.x.clamp(-max_w * 0.5, max_w);
        item.y = item.y.clamp(-max_h * 0.5, max_h);
        item.scale = item.scale.clamp(0.3, 2.5);
        item.z = item.z.clamp(0, 50);
        item.rotation = if item.rotation.is_finite() {
            item.rotation.rem_euclid(360.0)
        } else {
            0.0
        };
    }
}

impl AppConfig {
    /// Returns a sanitized view of config safe for public overlays (strips secrets like API keys).
    pub fn to_public_overlay_json(&self) -> serde_json::Value {
        serde_json::json!({
            "language": self.language,
            "themes": self.themes,
            "likes": self.likes,
            "goals": self.goals,
            "alerts": self.alerts,
            "avatar": self.avatar,
            "mlbb": {
                "nickname": self.mlbb.nickname,
                "server_id": self.mlbb.server_id,
                "role_id": self.mlbb.role_id,
                "logged_in": !self.mlbb.auth_jwt.is_empty(),
                "target_stars": self.mlbb.target_stars,
                "show_rank_icon": self.mlbb.show_rank_icon,
                "show_nickname": self.mlbb.show_nickname,
                "show_stars": self.mlbb.show_stars,
                "show_star_target": self.mlbb.show_star_target,
                "show_star_bar": self.mlbb.show_star_bar,
                "show_wl": self.mlbb.show_wl,
                "show_net_stars": self.mlbb.show_net_stars,
                "show_peak": self.mlbb.show_peak,
                "layout": self.mlbb.layout,
                "font_family": self.mlbb.font_family,
                "scale": self.mlbb.scale,
                "accent_color": self.mlbb.accent_color,
                "bg_color": self.mlbb.bg_color,
                "bg_opacity": self.mlbb.bg_opacity,
                "text_color": self.mlbb.text_color,
                "border_radius": self.mlbb.border_radius,
                "font_size": self.mlbb.font_size,
            },
            "music": self.music,
            "gifters": self.gifters,
            "canvas": self.canvas,
            "valorant": {
                "riot_name": self.valorant.riot_name,
                "riot_tag": self.valorant.riot_tag,
                "region": self.valorant.region,
                "show_rank_icon": self.valorant.show_rank_icon,
                "show_riot_id": self.valorant.show_riot_id,
                "show_rr_bar": self.valorant.show_rr_bar,
                "show_wl": self.valorant.show_wl,
                "show_net_rr": self.valorant.show_net_rr,
                "show_peak": self.valorant.show_peak,
                "layout": self.valorant.layout,
                "accent_color": self.valorant.accent_color,
                "bg_color": self.valorant.bg_color,
                "bg_opacity": self.valorant.bg_opacity,
                "text_color": self.valorant.text_color,
                "border_radius": self.valorant.border_radius,
                "font_size": self.valorant.font_size,
            }
        })
    }

    pub fn sanitized(&mut self) {
        if self.server_port == 0 {
            self.server_port = 3847;
        }
        self.themes.global = sanitize_theme_id(&self.themes.global, false);
        self.themes.likes = sanitize_theme_id(&self.themes.likes, true);
        self.themes.alerts = sanitize_theme_id(&self.themes.alerts, true);
        self.themes.avatar = sanitize_theme_id(&self.themes.avatar, true);
        self.themes.valorant = sanitize_theme_id(&self.themes.valorant, true);
        self.themes.mlbb = sanitize_theme_id(&self.themes.mlbb, true);
        self.themes.music = sanitize_theme_id(&self.themes.music, true);
        self.themes.gifters = sanitize_theme_id(&self.themes.gifters, true);

        self.likes.bg_opacity = self.likes.bg_opacity.clamp(0.0, 1.0);
        self.likes.font_size = self.likes.font_size.clamp(12, 64);
        self.likes.border_radius = self.likes.border_radius.clamp(0, 64);
        self.likes.bar_height = self.likes.bar_height.clamp(4, 40);
        self.likes.top_likers_count = self.likes.top_likers_count.clamp(1, 10);

        self.alerts.bg_opacity = self.alerts.bg_opacity.clamp(0.0, 1.0);
        self.alerts.font_size = self.alerts.font_size.clamp(12, 48);
        self.alerts.delay_between_ms = self.alerts.delay_between_ms.clamp(0, 10_000);
        for rule in [
            &mut self.alerts.join,
            &mut self.alerts.follow,
            &mut self.alerts.subscribe,
            &mut self.alerts.share,
            &mut self.alerts.gift,
        ] {
            rule.duration_ms = rule.duration_ms.clamp(800, 30_000);
            rule.sound_volume = rule.sound_volume.clamp(0.0, 1.0);
        }
        for cg in &mut self.alerts.custom_gifts {
            cg.gift_name = cg.gift_name.trim().to_string();
            cg.duration_ms = cg.duration_ms.clamp(800, 30_000);
            cg.sound_volume = cg.sound_volume.clamp(0.0, 1.0);
            if cg.match_mode != "contains" {
                cg.match_mode = "exact".to_string();
            }
            if cg.id.trim().is_empty() {
                cg.id = uuid::Uuid::new_v4().to_string();
            }
        }

        self.avatar.threshold = self.avatar.threshold.clamp(0.002, 0.9);
        self.avatar.smoothing = self.avatar.smoothing.clamp(0.0, 0.95);
        self.avatar.gain = self.avatar.gain.clamp(0.2, 8.0);
        self.avatar.release_ms = self.avatar.release_ms.clamp(50, 2000);
        self.avatar.idle_opacity = self.avatar.idle_opacity.clamp(0.1, 1.0);
        self.avatar.size_px = self.avatar.size_px.clamp(80, 720);
        self.avatar.bounce_px = self.avatar.bounce_px.clamp(0, 80);

        self.valorant.poll_interval_secs = self.valorant.poll_interval_secs.clamp(30, 3600);
        self.valorant.bg_opacity = self.valorant.bg_opacity.clamp(0.0, 1.0);
        self.valorant.font_size = self.valorant.font_size.clamp(12, 48);
        self.valorant.region = match self.valorant.region.as_str() {
            "ap" | "na" | "eu" | "kr" | "latam" | "br" => self.valorant.region.clone(),
            _ => "ap".to_string(),
        };
        self.valorant.platform = match self.valorant.platform.as_str() {
            "pc" | "console" => self.valorant.platform.clone(),
            _ => "pc".to_string(),
        };

        self.mlbb.bg_opacity = self.mlbb.bg_opacity.clamp(0.0, 1.0);
        self.mlbb.font_size = self.mlbb.font_size.clamp(12, 48);
        self.mlbb.border_radius = self.mlbb.border_radius.clamp(0, 64);
        self.mlbb.target_stars = self.mlbb.target_stars.clamp(1, 100_000);
        self.mlbb.scale = self.mlbb.scale.clamp(0.5, 2.5);
        self.mlbb.auto_sync_interval_secs = self.mlbb.auto_sync_interval_secs.clamp(30, 3600);
        self.mlbb.font_family = match self.mlbb.font_family.trim().to_ascii_lowercase().as_str() {
            "sans" | "mono" | "serif" | "display" | "rounded" => {
                self.mlbb.font_family.trim().to_ascii_lowercase()
            }
            _ => "default".to_string(),
        };

        self.tts.alert_tts_volume = self.tts.alert_tts_volume.clamp(0.0, 1.0);
        self.tts.alert_tts_rate = self.tts.alert_tts_rate.clamp(0.6, 1.6);
        self.tts.comment_tts_volume = self.tts.comment_tts_volume.clamp(0.0, 1.0);
        self.tts.comment_tts_rate = self.tts.comment_tts_rate.clamp(0.6, 1.6);
        self.tts.comment_tts_cooldown_ms = self.tts.comment_tts_cooldown_ms.clamp(200, 15_000);
        self.tts.comment_tts_min_len = self.tts.comment_tts_min_len.clamp(1, 50);
        self.tts.alert_tts_lang = crate::tts::normalize_lang(&self.tts.alert_tts_lang).to_string();
        self.tts.comment_tts_lang = crate::tts::normalize_lang(&self.tts.comment_tts_lang).to_string();
        self.tts.alert_tts_voice = crate::tts::normalize_voice(&self.tts.alert_tts_voice).to_string();
        self.tts.comment_tts_voice = crate::tts::normalize_voice(&self.tts.comment_tts_voice).to_string();

        self.music.aeri_ws_url = crate::aeri::normalize_aeri_ws_url(&self.music.aeri_ws_url);
        self.music.builtin_volume = self.music.builtin_volume.clamp(0.0, 1.0);
        if self.music.up_mode != "step" {
            self.music.up_mode = "top".to_string();
        }
        self.music.top_gifter_max_rank = self.music.top_gifter_max_rank.clamp(1, 20);
        self.music.cooldown_secs = self.music.cooldown_secs.clamp(0, 600);
        self.music.max_queue_size = self.music.max_queue_size.clamp(1, 50);
        self.music.max_duration_secs = self.music.max_duration_secs.clamp(0, 3600);
        self.music.queue_visible_count = self.music.queue_visible_count.clamp(1, 10);
        self.music.bg_opacity = self.music.bg_opacity.clamp(0.0, 1.0);
        self.music.font_size = self.music.font_size.clamp(12, 40);
        self.music.border_radius = self.music.border_radius.clamp(0, 64);
        if !matches!(self.music.layout.as_str(), "card" | "compact" | "pill") {
            self.music.layout = "card".to_string();
        }

        if self.gifters.mode != "marquee" {
            self.gifters.mode = "leaderboard".to_string();
        }
        self.gifters.visible_count = self.gifters.visible_count.clamp(1, 20);
        self.gifters.marquee_speed_secs = self.gifters.marquee_speed_secs.clamp(10, 60);
        self.gifters.bg_opacity = self.gifters.bg_opacity.clamp(0.0, 1.0);
        self.gifters.font_size = self.gifters.font_size.clamp(12, 40);
        self.gifters.border_radius = self.gifters.border_radius.clamp(0, 64);

        sanitize_canvas(&mut self.canvas);
        self.canvas_profiles.truncate(24);
        for (idx, prof) in self.canvas_profiles.iter_mut().enumerate() {
            if prof.id.trim().is_empty() {
                prof.id = format!("profile-{}", idx + 1);
            }
            let n = prof.name.trim();
            prof.name = if n.is_empty() {
                format!("Profile {}", idx + 1)
            } else {
                n.chars().take(48).collect()
            };
            sanitize_canvas(&mut prof.canvas);
        }

        self.pip_log.width = self.pip_log.width.clamp(220, 1200);
        self.pip_log.height = self.pip_log.height.clamp(160, 1080);
        self.pip_log.opacity = self.pip_log.opacity.clamp(0.0, 1.0);
        self.pip_log.font_size = self.pip_log.font_size.clamp(10, 24);
        self.pip_log.filter = match self.pip_log.filter.trim().to_ascii_lowercase().as_str() {
            "like" | "follow" | "gift" | "share" | "join" | "chat" | "music" => {
                self.pip_log.filter.trim().to_ascii_lowercase()
            }
            _ => "all".to_string(),
        };
        let mut norm_kinds: Vec<String> = Vec::new();
        for rk in &self.pip_log.filter_kinds {
            let k = rk.trim().to_ascii_lowercase();
            if VALID_EVENT_KINDS.contains(&k.as_str()) && !norm_kinds.contains(&k) {
                norm_kinds.push(k);
            }
        }
        self.pip_log.filter_kinds = norm_kinds;
        self.pip_log.filter_mode = match self.pip_log.filter_mode.trim().to_ascii_lowercase().as_str() {
            "include" => "include".to_string(),
            "exclude" => "exclude".to_string(),
            _ => "all".to_string(),
        };
        if self.pip_log.filter_mode == "all" && self.pip_log.filter != "all" {
            self.pip_log.filter_mode = "include".to_string();
            self.pip_log.filter_kinds = vec![self.pip_log.filter.clone()];
        }

        let def_goals = GoalsConfig::default();
        for (item, fallback) in [
            (&mut self.goals.likes, &def_goals.likes),
            (&mut self.goals.followers, &def_goals.followers),
            (&mut self.goals.shares, &def_goals.shares),
            (&mut self.goals.subscribers, &def_goals.subscribers),
            (&mut self.goals.coins, &def_goals.coins),
            (&mut self.goals.viewers, &def_goals.viewers),
        ] {
            item.target = item.target.max(1);
            item.bar_height = item.bar_height.clamp(14, 48);
            if item.title.trim().is_empty() {
                item.title = fallback.title.clone();
            } else {
                item.title = item.title.trim().chars().take(40).collect();
            }
            if item.unit.trim().is_empty() {
                item.unit = fallback.unit.clone();
            } else {
                item.unit = item.unit.trim().chars().take(24).collect();
            }
            if item.accent_color.trim().is_empty() {
                item.accent_color = fallback.accent_color.clone();
            }
        }
    }

    pub fn load_from_dir(data_dir: &Path) -> Self {
        let path = config_file_path(data_dir);
        if let Ok(raw) = fs::read_to_string(&path) {
            match serde_json::from_str::<AppConfig>(&raw) {
                Ok(mut cfg) => {
                    cfg.sanitized();
                    return cfg;
                }
                Err(e) => {
                    tracing::warn!("Failed to parse config.json ({e}); using defaults");
                }
            }
        }
        Self::default()
    }

    pub fn save_to_dir(&self, data_dir: &Path) -> std::io::Result<()> {
        fs::create_dir_all(data_dir)?;
        let path = config_file_path(data_dir);
        let tmp = path.with_extension("json.tmp");
        let serialized = serde_json::to_string_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        fs::write(&tmp, serialized)?;
        fs::rename(tmp, path)?;
        Ok(())
    }
}

pub fn default_data_dir() -> PathBuf {
    if let Ok(custom) = std::env::var("FORMINGE_DATA_DIR") {
        let trimmed = custom.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed);
        }
    }
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("FormingeOverlay")
}

pub fn config_file_path(data_dir: &Path) -> PathBuf {
    data_dir.join("config.json")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_transparent_theme_and_mlbb_fields() {
        let mut cfg = AppConfig::default();
        cfg.themes.global = "transparent-minimal".to_string();
        cfg.themes.mlbb = "transparent-minimal".to_string();
        cfg.mlbb.target_stars = 999_999;
        cfg.mlbb.scale = 9.0;
        cfg.mlbb.font_family = "MONO".to_string();
        cfg.sanitized();

        assert_eq!(cfg.themes.global, "transparent-minimal");
        assert_eq!(cfg.themes.mlbb, "transparent-minimal");
        assert_eq!(cfg.mlbb.target_stars, 100_000);
        assert_eq!(cfg.mlbb.scale, 2.5);
        assert_eq!(cfg.mlbb.font_family, "mono");

        cfg.themes.global = "unknown-theme".to_string();
        cfg.mlbb.target_stars = 0;
        cfg.mlbb.scale = 0.1;
        cfg.mlbb.font_family = "comic-sans".to_string();
        cfg.sanitized();

        assert_eq!(cfg.themes.global, "flork-mono");
        assert_eq!(cfg.mlbb.target_stars, 1);
        assert_eq!(cfg.mlbb.scale, 0.5);
        assert_eq!(cfg.mlbb.font_family, "default");

        cfg.canvas.avatar.flip_x = true;
        cfg.canvas.avatar.flip_y = true;
        cfg.canvas.avatar.rotation = -90.0;
        cfg.canvas.likes.rotation = 450.0;
        cfg.canvas.alerts.rotation = f32::NAN;
        cfg.sanitized();

        assert!(cfg.canvas.avatar.flip_x);
        assert!(cfg.canvas.avatar.flip_y);
        assert!((cfg.canvas.avatar.rotation - 270.0).abs() < 0.001);
        assert!((cfg.canvas.likes.rotation - 90.0).abs() < 0.001);
        assert_eq!(cfg.canvas.alerts.rotation, 0.0);

        cfg.goals.likes.target = 0;
        cfg.goals.likes.bar_height = 99;
        cfg.goals.shares.title = "   ".to_string();
        cfg.goals.coins.unit = "".to_string();
        cfg.goals.viewers.accent_color = "".to_string();
        cfg.sanitized();

        assert_eq!(cfg.goals.likes.target, 1);
        assert_eq!(cfg.goals.likes.bar_height, 48);
        assert_eq!(cfg.goals.shares.title, "TARGET SHARED");
        assert_eq!(cfg.goals.coins.unit, "Coins");
        assert_eq!(cfg.goals.viewers.accent_color, "#1d4ed8");
        assert!(cfg.goals.followers.enabled);
        cfg.canvas.goals.h = 10.0;
        cfg.sanitized();
        assert_eq!(cfg.canvas.goals.h, 40.0);
    }

    #[test]
    fn pip_log_include_exclude_filter_works() {
        let mut cfg = AppConfig::default();
        assert!(cfg.pip_log.matches_kind("like"));
        assert!(cfg.pip_log.matches_kind("chat"));
        assert_eq!(cfg.pip_log.filter_badge(), "ALL");

        cfg.pip_log.filter_mode = "exclude".to_string();
        cfg.pip_log.filter_kinds = vec!["Like".into(), "JOIN".into(), "like".into(), "bogus".into()];
        cfg.sanitized();
        assert_eq!(cfg.pip_log.filter_kinds, vec!["like", "join"]);
        assert!(!cfg.pip_log.matches_kind("like"));
        assert!(!cfg.pip_log.matches_kind("join"));
        assert!(cfg.pip_log.matches_kind("chat"));
        assert!(cfg.pip_log.matches_kind("gift"));
        assert_eq!(cfg.pip_log.filter_badge(), "-LIKE -JOIN");

        cfg.pip_log.filter_mode = "include".to_string();
        cfg.pip_log.filter_kinds = vec!["chat".into(), "gift".into()];
        cfg.sanitized();
        assert!(cfg.pip_log.matches_kind("chat"));
        assert!(cfg.pip_log.matches_kind("gift"));
        assert!(!cfg.pip_log.matches_kind("like"));
        assert_eq!(cfg.pip_log.filter_badge(), "+CHAT +GIFT");

        // Explicit empty exclude mode stays active so users can click Kecuali before selecting chips
        cfg.pip_log.filter_mode = "exclude".to_string();
        cfg.pip_log.filter_kinds.clear();
        cfg.sanitized();
        assert_eq!(cfg.pip_log.filter_mode, "exclude");
        assert!(cfg.pip_log.matches_kind("like"));
        assert_eq!(cfg.pip_log.filter_badge(), "ALL");

        // Legacy single filter migrates cleanly to include mode
        let mut legacy = AppConfig::default();
        legacy.pip_log.filter_mode = "all".to_string();
        legacy.pip_log.filter_kinds.clear();
        legacy.pip_log.filter = "gift".to_string();
        legacy.sanitized();
        assert_eq!(legacy.pip_log.filter_mode, "include");
        assert_eq!(legacy.pip_log.filter_kinds, vec!["gift"]);
    }
}
