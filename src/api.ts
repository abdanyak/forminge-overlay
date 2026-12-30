import type { AppConfig, GiftCatalog, MlbbState, RuntimeState, UpdateCheckResult, ValorantState } from './types';

function detectBaseUrl(): string {
  if (typeof window === 'undefined') return 'http://127.0.0.1:3847';
  const w = window as unknown as { __FORMINGE_SERVER_URL__?: string; __TAURI_INTERNALS__?: unknown };
  if (w.__FORMINGE_SERVER_URL__) return w.__FORMINGE_SERVER_URL__;
  if (w.__TAURI_INTERNALS__ || window.location.protocol === 'tauri:' || window.location.hostname === 'tauri.localhost') {
    return 'http://127.0.0.1:3847';
  }
  return '';
}

export const API_BASE = detectBaseUrl();

export function overlayBaseUrl(port: number): string {
  if (API_BASE) return API_BASE;
  if (typeof window !== 'undefined' && window.location.port === '5173') {
    return `http://127.0.0.1:${port}`;
  }
  return typeof window !== 'undefined' ? window.location.origin : `http://127.0.0.1:${port}`;
}

export function wsUrl(): string {
  if (API_BASE) {
    return API_BASE.replace(/^http/, 'ws') + '/ws';
  }
  const proto = window.location.protocol === 'https:' ? 'wss:' : 'ws:';
  return `${proto}//${window.location.host}/ws`;
}

export function isTauri(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

async function req<T>(path: string, init?: RequestInit): Promise<T> {
  const res = await fetch(`${API_BASE}${path}`, {
    ...init,
    headers: {
      ...(init?.body && !(init.body instanceof FormData) ? { 'Content-Type': 'application/json' } : {}),
      ...(init?.headers || {}),
    },
  });
  if (!res.ok) {
    const text = await res.text().catch(() => res.statusText);
    throw new Error(text || `HTTP ${res.status}`);
  }
  return res.json() as Promise<T>;
}

export const api = {
  getState: () => req<{ version: string; state: RuntimeState }>('/api/state'),
  getConfig: () => req<AppConfig>('/api/config'),
  saveConfig: (cfg: AppConfig) => req<AppConfig>('/api/config', { method: 'PUT', body: JSON.stringify(cfg) }),
  connectTikTok: (username: string) => req('/api/tiktok/connect', { method: 'POST', body: JSON.stringify({ username }) }),
  disconnectTikTok: () => req('/api/tiktok/disconnect', { method: 'POST' }),
  getTikTokGifts: () => req<GiftCatalog>('/api/tiktok/gifts'),
  refreshTikTokGifts: () => req<GiftCatalog>('/api/tiktok/gifts/refresh', { method: 'POST' }),
  adjustLikes: (delta: number) => req<{ like_count: number }>('/api/likes/adjust', { method: 'POST', body: JSON.stringify({ delta }) }),
  resetLikes: () => req('/api/likes/reset', { method: 'POST' }),
  adjustGoal: (kind: string, delta: number) => req<{ kind: string; current: number }>(`/api/goals/${kind}/adjust`, { method: 'POST', body: JSON.stringify({ delta }) }),
  resetGoal: (kind: string) => req<{ kind: string; current: number }>(`/api/goals/${kind}/reset`, { method: 'POST' }),
  resetCounters: () => req('/api/counters/reset', { method: 'POST' }),
  clearEvents: () => req('/api/events/clear', { method: 'POST' }),
  skipAlert: () => req('/api/alerts/skip', { method: 'POST' }),
  clearAlerts: () => req('/api/alerts/clear', { method: 'POST' }),
  getAudioDevices: () => req<{ devices: string[] }>('/api/audio/devices'),
  getAudioOutputs: () => req<{ devices: string[]; default_device: string | null }>('/api/audio/outputs'),
  reloadAudio: () => req('/api/audio/reload', { method: 'POST' }),
  getTtsStatus: () =>
    req<{
      playing: boolean;
      paused: boolean;
      queued: number;
      active_device: string | null;
      last_spoken: string | null;
      last_error: string | null;
      backend: string;
    }>('/api/tts/status'),
  playTts: (body: { text: string; lang?: 'id' | 'en'; voice?: string; volume?: number; rate?: number; output_device?: string; bypass_pause?: boolean }) =>
    req<{ ok: boolean }>('/api/tts/play', { method: 'POST', body: JSON.stringify(body) }),
  pauseTts: (paused: boolean) => req('/api/tts/pause', { method: 'POST', body: JSON.stringify({ paused }) }),
  clearTts: () => req('/api/tts/clear', { method: 'POST' }),
  testTalk: (duration_ms = 1800) => req('/api/avatar/test-talk', { method: 'POST', body: JSON.stringify({ duration_ms }) }),
  refreshValorant: () => req<{ valorant: ValorantState }>('/api/valorant/refresh', { method: 'POST' }),
  manualValorant: (body: { action: string; rr_delta?: number; tier_id?: number; tier_name?: string; rr?: number }) =>
    req<{ valorant: ValorantState }>('/api/valorant/manual', { method: 'POST', body: JSON.stringify(body) }),
  resetValorantSession: () => req<{ valorant: ValorantState }>('/api/valorant/reset-session', { method: 'POST' }),
  manualMlbb: (body: { action: string; stars?: number; tier_id?: number; division?: string; peak_tier_name?: string; session_wins?: number; session_losses?: number }) =>
    req<{ mlbb: MlbbState }>('/api/mlbb/manual', { method: 'POST', body: JSON.stringify(body) }),
  syncMlbb: () => req<{ mlbb: MlbbState }>('/api/mlbb/sync', { method: 'POST' }),
  sendMlbbOtp: (role_id: string, server_id: string) =>
    req<{ ok: boolean; message: string }>('/api/mlbb/auth/send-vc', {
      method: 'POST',
      body: JSON.stringify({ role_id, server_id }),
    }),
  loginMlbbOtp: (role_id: string, server_id: string, code: string) =>
    req<{ ok: boolean; mlbb: MlbbState }>('/api/mlbb/auth/login', {
      method: 'POST',
      body: JSON.stringify({ role_id, server_id, code }),
    }),
  logoutMlbb: () => req<{ ok: boolean; mlbb: MlbbState }>('/api/mlbb/auth/logout', { method: 'POST' }),
  resetMlbbSession: () => req<{ mlbb: MlbbState }>('/api/mlbb/reset-session', { method: 'POST' }),
  musicSearch: (q: string, limit = 8) =>
    req<{ results: import('./types').MusicSearchCandidate[] }>(`/api/music/search?q=${encodeURIComponent(q)}&limit=${limit}`),
  musicRequest: (body: { query: string; user?: string; role?: string; bypass?: boolean }) =>
    req<{ ok: boolean; message: string }>('/api/music/request', { method: 'POST', body: JSON.stringify(body) }),
  musicControl: (body: { action: string; value?: number; to?: number; id?: string }) =>
    req<{ ok: boolean }>('/api/music/control', { method: 'POST', body: JSON.stringify(body) }),
  musicReorder: (from: number, to: number) =>
    req<{ ok: boolean }>('/api/music/reorder', { method: 'POST', body: JSON.stringify({ from, to }) }),
  musicUp: (body: { index?: number; user?: string; role?: string; bypass?: boolean }) =>
    req<{ ok: boolean; message: string }>('/api/music/up', { method: 'POST', body: JSON.stringify(body) }),
  musicPlaylistAdd: (body: { query: string; video_id?: string; title?: string; artist?: string; duration_secs?: number; cover_url?: string | null }) =>
    req<{ ok: boolean; title: string }>('/api/music/playlist/add', { method: 'POST', body: JSON.stringify(body) }),
  musicPlaylistRemove: (index: number) =>
    req<{ ok: boolean }>('/api/music/playlist/remove', { method: 'POST', body: JSON.stringify({ index }) }),
  musicDownloadYtdlp: () =>
    req<{ ok: boolean; path: string }>('/api/music/ytdlp/download', { method: 'POST' }),
  musicReconnect: () => req<{ ok: boolean }>('/api/music/reconnect', { method: 'POST' }),
  getGifters: () => req<import('./types').GiftersSnapshot>('/api/gifters'),
  adjustGifter: (body: { user: string; coins?: number; count?: number; gift_name?: string; remove?: boolean }) =>
    req<import('./types').GiftersSnapshot>('/api/gifters/adjust', { method: 'POST', body: JSON.stringify(body) }),
  simulateGifters: () => req<import('./types').GiftersSnapshot>('/api/gifters/simulate', { method: 'POST' }),
  clearSimGifters: () => req<import('./types').GiftersSnapshot>('/api/gifters/clear-sim', { method: 'POST' }),
  resetGifters: () => req<import('./types').GiftersSnapshot>('/api/gifters/reset', { method: 'POST' }),
  fireSim: (body: { event: string; user?: string; gift_name?: string; count?: number; diamonds?: number; months?: number }) =>
    req('/api/simulator/fire', { method: 'POST', body: JSON.stringify(body) }),
  simulateMultiLikes: (body?: { users_count?: number; min_likes?: number; max_likes?: number }) =>
    req<{ ok: boolean; users: number }>('/api/simulator/likes-multi', { method: 'POST', body: JSON.stringify(body ?? {}) }),
  setAutoSim: (enabled: boolean, interval_ms = 2600) =>
    req('/api/simulator/auto', { method: 'POST', body: JSON.stringify({ enabled, interval_ms }) }),
  uploadAsset: async (kind: 'image' | 'sound', file: File) => {
    const fd = new FormData();
    fd.append('file', file);
    return req<{ filename: string; url: string }>(`/api/assets/upload/${kind}`, { method: 'POST', body: fd });
  },
  checkUpdate: () => req<UpdateCheckResult>('/api/update/check?edition=webview'),
  getLogs: () => req<{ logs_dir: string; app_log: string; crash_log: string; has_crash: boolean }>('/api/logs/recent'),
  openLogsFolder: () => req<{ logs_dir: string }>('/api/logs/open', { method: 'POST' }),
  getReports: () => req<import('./types').ReportsSummary>('/api/reports'),
  resetReportToday: () => req<import('./types').ReportsSummary>('/api/reports/reset-today', { method: 'POST' }),
  getPipLog: () => req<import('./types').PipLogConfig>('/api/pip-log'),
  updatePipLog: (patch: Partial<import('./types').PipLogConfig>) =>
    req<import('./types').PipLogConfig>('/api/pip-log', { method: 'POST', body: JSON.stringify(patch) }),
};

export async function tauriInvoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T | null> {
  if (!isTauri()) return null;
  const w = window as unknown as {
    __TAURI_INTERNALS__?: {
      invoke: <R>(c: string, a?: Record<string, unknown>) => Promise<R>;
    };
  };
  const invoke = w.__TAURI_INTERNALS__?.invoke;
  if (!invoke) return null;
  return invoke<T>(cmd, args);
}

export async function isPipLogWindowOpen(): Promise<boolean> {
  if (isTauri()) {
    try {
      return Boolean(await tauriInvoke<boolean>('pip_log_is_open'));
    } catch {
      return false;
    }
  }
  return false;
}

export async function openPipLogWindow(): Promise<void> {
  if (isTauri()) {
    // Do NOT silently swallow Tauri errors or fall back to window.open (broken inside WebView2)
    await tauriInvoke('pip_log_open');
    return;
  }
  const win = window.open('/?view=pip-log', 'forminge-pip-log', 'width=360,height=460,menubar=no,toolbar=no,location=no,status=no');
  if (!win) {
    throw new Error('Popup diblokir browser — izinkan popup untuk situs lokal ini.');
  }
}

export async function closePipLogWindow(): Promise<void> {
  if (isTauri()) {
    await tauriInvoke('pip_log_close');
  }
}

export async function setPipLogPinnedNative(pinned: boolean): Promise<void> {
  if (isTauri()) {
    await tauriInvoke('pip_log_set_pinned', { pinned });
  }
}

export async function startPipLogDrag(): Promise<void> {
  if (isTauri()) {
    try {
      await tauriInvoke('plugin:window|start_dragging');
    } catch {
      // ignore drag errors outside Tauri
    }
  }
}

export async function openLogsNative(): Promise<string | null> {
  if (isTauri()) {
    try {
      const res = await tauriInvoke<string>('open_logs_folder');
      if (res) return res;
    } catch {
      // fallback to HTTP API below
    }
  }
  const res = await api.openLogsFolder();
  return res.logs_dir;
}

export async function fetchLogsSafe(): Promise<{ logs_dir: string; app_log: string; crash_log: string; has_crash: boolean }> {
  if (isTauri()) {
    try {
      const res = await tauriInvoke<{ logs_dir: string; app_log: string; crash_log: string; has_crash: boolean }>('get_logs_info');
      if (res) return res;
    } catch {
      // fallback to HTTP API below
    }
  }
  return api.getLogs();
}

export async function runTauriUpdater(): Promise<{ status: 'unavailable' | 'up_to_date' | 'updated'; version?: string; error?: string }> {
  if (!isTauri()) return { status: 'unavailable' };
  try {
    const result = await tauriInvoke<{ available: boolean; version?: string }>('install_app_update');
    if (!result) return { status: 'unavailable' };
    if (result.available) {
      return { status: 'updated', version: result.version };
    }
    return { status: 'up_to_date' };
  } catch (e) {
    return { status: 'unavailable', error: e instanceof Error ? e.message : String(e) };
  }
}
