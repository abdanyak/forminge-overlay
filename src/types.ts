export type Language = 'id' | 'en';
export type AlertKind = 'join' | 'follow' | 'share' | 'gift';
export type PageId =
  | 'dashboard'
  | 'themes'
  | 'likes'
  | 'alerts'
  | 'avatar'
  | 'valorant'
  | 'mlbb'
  | 'music'
  | 'canvas'
  | 'voice'
  | 'simulator'
  | 'settings';

export type ThemeId =
  | 'flork-mono'
  | 'neon-cyber'
  | 'pastel-anime'
  | 'manga-shonen'
  | 'eva-mecha'
  | 'ghibli-botanical'
  | 'bc-asta'
  | 'bc-yuno'
  | 'bc-yami'
  | 'transparent-minimal';
export type ThemeOverride = 'inherit' | ThemeId;

export interface ThemeConfig {
  global: ThemeId;
  likes: ThemeOverride;
  alerts: ThemeOverride;
  avatar: ThemeOverride;
  valorant: ThemeOverride;
  mlbb: ThemeOverride;
  music: ThemeOverride;
}

export interface TikTokGiftItem {
  id: number;
  name: string;
  diamond_count: number;
  icon_url: string | null;
}

export interface GiftCatalog {
  gifts: TikTokGiftItem[];
  source: string;
  updated_at: string;
}

export interface TikTokConfig {
  username: string;
  auto_connect: boolean;
  proxy: string | null;
}

export interface LikesOverlayConfig {
  goal: number;
  title: string;
  show_goal_bar: boolean;
  show_viewer_count: boolean;
  show_recent_liker: boolean;
  show_top_likers: boolean;
  top_likers_count: number;
  heart_particles: boolean;
  accent_color: string;
  bg_color: string;
  bg_opacity: number;
  text_color: string;
  font_size: number;
  border_radius: number;
  bar_height: number;
  position: string;
}

export interface AlertEventRule {
  enabled: boolean;
  template: string;
  accent_color: string;
  duration_ms: number;
  animation: string;
  sound_enabled: boolean;
  sound_volume: number;
  sound_file: string | null;
  min_diamonds: number;
  tts_enabled: boolean;
  tts_template: string;
}

export interface CustomGiftRule {
  id: string;
  enabled: boolean;
  gift_name: string;
  match_mode: 'exact' | 'contains';
  template: string;
  accent_color: string;
  duration_ms: number;
  animation: string;
  sound_enabled: boolean;
  sound_volume: number;
  sound_file: string | null;
  tts_enabled: boolean;
  tts_template: string;
}

export interface AlertsOverlayConfig {
  enabled: boolean;
  delay_between_ms: number;
  font_size: number;
  bg_color: string;
  bg_opacity: number;
  text_color: string;
  border_radius: number;
  position: string;
  show_avatar: boolean;
  join: AlertEventRule;
  follow: AlertEventRule;
  subscribe: AlertEventRule;
  share: AlertEventRule;
  gift: AlertEventRule;
  custom_gifts: CustomGiftRule[];
}

export interface AvatarOverlayConfig {
  mic_device: string | null;
  threshold: number;
  release_ms: number;
  smoothing: number;
  gain: number;
  idle_image: string | null;
  talking_image: string | null;
  bounce_enabled: boolean;
  bounce_px: number;
  glow_enabled: boolean;
  glow_color: string;
  dim_when_idle: boolean;
  idle_opacity: number;
  grayscale_when_idle: boolean;
  size_px: number;
  flip_x: boolean;
  name_tag: string;
  show_name_tag: boolean;
  border_radius: number;
}

export interface ValorantOverlayConfig {
  riot_name: string;
  riot_tag: string;
  region: string;
  platform: string;
  api_key: string;
  poll_interval_secs: number;
  auto_poll: boolean;
  auto_track_session: boolean;
  show_rank_icon: boolean;
  show_riot_id: boolean;
  show_rr_bar: boolean;
  show_wl: boolean;
  show_net_rr: boolean;
  show_peak: boolean;
  layout: string;
  accent_color: string;
  bg_color: string;
  bg_opacity: number;
  text_color: string;
  border_radius: number;
  font_size: number;
}

export interface MlbbOverlayConfig {
  nickname: string;
  role_id?: string;
  server_id: string;
  sync_url?: string;
  target_stars?: number;
  show_rank_icon: boolean;
  show_nickname: boolean;
  show_stars: boolean;
  show_star_target?: boolean;
  show_star_bar?: boolean;
  show_wl: boolean;
  show_net_stars: boolean;
  show_peak: boolean;
  font_family?: string;
  scale?: number;
  layout: string;
  accent_color: string;
  bg_color: string;
  bg_opacity: number;
  text_color: string;
  border_radius: number;
  font_size: number;
}

export interface TtsConfig {
  alert_tts_enabled: boolean;
  alert_tts_private: boolean;
  alert_tts_lang: 'id' | 'en';
  alert_tts_voice: string;
  alert_tts_volume: number;
  alert_tts_rate: number;
  comment_tts_enabled: boolean;
  comment_tts_lang: 'id' | 'en';
  comment_tts_voice: string;
  comment_tts_volume: number;
  comment_tts_rate: number;
  comment_tts_template: string;
  comment_tts_min_len: number;
  comment_tts_cooldown_ms: number;
  comment_tts_ignore_commands: boolean;
  comment_tts_output_device: string;
}

export interface CanvasItem {
  visible: boolean;
  x: number;
  y: number;
  w: number;
  h: number;
  scale: number;
  z: number;
}

export interface MusicOverlayConfig {
  enabled: boolean;
  requests_enabled: boolean;
  aeri_ws_url: string;
  req_prefix: string;
  skip_prefix: string;
  remove_prefix: string;
  allow_everyone: boolean;
  allow_follower: boolean;
  allow_friend: boolean;
  allow_subscriber: boolean;
  allow_moderator: boolean;
  allow_gift: boolean;
  gift_min_coins: number;
  gift_required_name: string;
  gift_consume_credit: boolean;
  skip_allow_requester: boolean;
  skip_allow_moderator: boolean;
  skip_allow_subscriber: boolean;
  skip_allow_everyone: boolean;
  cooldown_secs: number;
  max_queue_size: number;
  max_duration_secs: number;
  anti_duplicate: boolean;
  show_cover: boolean;
  show_progress: boolean;
  show_requester: boolean;
  show_queue: boolean;
  queue_visible_count: number;
  layout: string;
  accent_color: string;
  bg_color: string;
  bg_opacity: number;
  text_color: string;
  border_radius: number;
  font_size: number;
}

export interface CanvasConfig {
  orientation: 'landscape' | 'portrait';
  width: number;
  height: number;
  likes: CanvasItem;
  alerts: CanvasItem;
  valorant: CanvasItem;
  mlbb: CanvasItem;
  avatar: CanvasItem;
  music: CanvasItem;
}

export interface UpdaterConfig {
  auto_check: boolean;
  github_repo: string;
}

export interface PipLogConfig {
  open: boolean;
  pinned: boolean;
  x: number;
  y: number;
  width: number;
  height: number;
  opacity: number;
  transparent_bg: boolean;
  filter: string;
  font_size: number;
}

export interface AppConfig {
  language: Language;
  server_port: number;
  start_minimized: boolean;
  tiktok: TikTokConfig;
  likes: LikesOverlayConfig;
  alerts: AlertsOverlayConfig;
  avatar: AvatarOverlayConfig;
  valorant: ValorantOverlayConfig;
  mlbb: MlbbOverlayConfig;
  music: MusicOverlayConfig;
  themes: ThemeConfig;
  tts: TtsConfig;
  canvas: CanvasConfig;
  pip_log: PipLogConfig;
  updater: UpdaterConfig;
}

export interface SessionCounters {
  joins: number;
  follows: number;
  subscribes: number;
  shares: number;
  gifts: number;
  diamonds: number;
}

export interface ValorantState {
  status: string;
  tier_id: number;
  tier_name: string;
  rr: number;
  last_change: number;
  elo: number;
  peak_tier_id: number;
  peak_tier_name: string;
  act_wins: number;
  act_games: number;
  session_wins: number;
  session_losses: number;
  session_rr_delta: number;
  icon_url: string;
  last_updated: string | null;
  last_error: string | null;
}

export interface MlbbState {
  tier_id: number;
  tier_name: string;
  division: string;
  stars: number;
  peak_tier_name: string;
  session_wins: number;
  session_losses: number;
  session_star_delta: number;
  icon_url: string;
}

export interface AudioState {
  level: number;
  speaking: boolean;
  device_active: boolean;
  active_device: string | null;
  devices: string[];
  error: string | null;
  test_talking: boolean;
}

export interface EventLogEntry {
  id: string;
  kind: string;
  user: string;
  detail: string;
  simulated: boolean;
  timestamp: string;
}

export interface ChatEntry {
  id: string;
  user: string;
  comment: string;
  avatar_url: string | null;
  simulated: boolean;
  timestamp: string;
}

export interface LikerStat {
  user: string;
  likes: number;
}

export interface MusicTrack {
  id: string;
  index: number | null;
  title: string;
  artist: string;
  album: string | null;
  cover_url: string | null;
  duration_secs: number;
  requested_by: string | null;
  requester_role: string | null;
  from_gift: boolean;
}

export interface MusicState {
  aeri_connected: boolean;
  aeri_status: string;
  aeri_error: string | null;
  aeri_url: string;
  playing: boolean;
  liked: boolean;
  disliked: boolean;
  repeat: string;
  shuffle: boolean;
  volume: number;
  position_secs: number;
  duration_secs: number;
  current: MusicTrack | null;
  up_next: MusicTrack[];
  last_feedback: string | null;
  last_feedback_err: boolean;
  total_requests: number;
  gift_credit_users: number;
  updated_at: string | null;
}

export interface RuntimeState {
  like_count: number;
  last_tiktok_total_likes: number;
  viewer_count: number;
  recent_liker: string | null;
  top_likers: LikerStat[];
  tiktok_status: 'disconnected' | 'connecting' | 'connected' | 'reconnecting' | 'error';
  tiktok_username: string | null;
  tiktok_room_id: string | null;
  tiktok_error: string | null;
  counters: SessionCounters;
  valorant: ValorantState;
  mlbb: MlbbState;
  music: MusicState;
  audio: AudioState;
  auto_sim_running: boolean;
  recent_events: EventLogEntry[];
}

export interface UpdateCheckResult {
  current_version: string;
  latest_version: string | null;
  update_available: boolean;
  release_url: string | null;
  release_notes: string | null;
  error: string | null;
}

export interface DailyReport {
  date: string;
  likes: number;
  follows: number;
  gifts: number;
  diamonds: number;
  shares: number;
  joins: number;
  live_duration_secs: number;
}

export interface ReportTotals {
  likes: number;
  follows: number;
  gifts: number;
  diamonds: number;
  shares: number;
  joins: number;
  live_duration_secs: number;
  active_days: number;
}

export interface ReportsSummary {
  today: DailyReport;
  week_totals: ReportTotals;
  month_totals: ReportTotals;
  daily_7d: DailyReport[];
  daily_30d: DailyReport[];
  is_live_tracking: boolean;
}

