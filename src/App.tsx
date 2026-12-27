import { useCallback, useEffect, useRef, useState } from 'react';
import { api, wsUrl } from './api';
import {
  IconBell,
  IconHeart,
  IconHome,
  IconMic,
  IconSettings,
  IconTrophy,
  IconZap,
} from './components/Icons';
import { t, type TranslationKey } from './i18n';
import { AlertsPage } from './pages/AlertsPage';
import { AvatarPage } from './pages/AvatarPage';
import { Dashboard } from './pages/Dashboard';
import { LikesPage } from './pages/LikesPage';
import { SettingsPage } from './pages/SettingsPage';
import { SimulatorPage } from './pages/SimulatorPage';
import { ValorantPage } from './pages/ValorantPage';
import type { AppConfig, Language, PageId, RuntimeState } from './types';

const NAV_ITEMS: Array<{ id: PageId; label: TranslationKey; descKey: TranslationKey; icon: () => React.JSX.Element }> = [
  { id: 'dashboard', label: 'nav_dashboard', descKey: 'dash_desc', icon: IconHome },
  { id: 'likes', label: 'nav_likes', descKey: 'likes_desc', icon: IconHeart },
  { id: 'alerts', label: 'nav_alerts', descKey: 'alerts_desc', icon: IconBell },
  { id: 'avatar', label: 'nav_avatar', descKey: 'avatar_desc', icon: IconMic },
  { id: 'valorant', label: 'nav_valorant', descKey: 'val_desc', icon: IconTrophy },
  { id: 'simulator', label: 'nav_simulator', descKey: 'sim_desc', icon: IconZap },
  { id: 'settings', label: 'nav_settings', descKey: 'set_desc', icon: IconSettings },
];

export function App() {
  const [page, setPage] = useState<PageId>('dashboard');
  const [config, setConfig] = useState<AppConfig | null>(null);
  const [state, setState] = useState<RuntimeState | null>(null);
  const [version, setVersion] = useState('0.1.0');
  const [toast, setToast] = useState<string | null>(null);
  const [wsConnected, setWsConnected] = useState(false);
  const toastTimer = useRef<number | undefined>(undefined);

  const notify = useCallback((msg: string) => {
    setToast(msg);
    window.clearTimeout(toastTimer.current);
    toastTimer.current = window.setTimeout(() => setToast(null), 2600);
  }, []);

  const saveConfig = useCallback(async (next: AppConfig) => {
    const saved = await api.saveConfig(next);
    setConfig(saved);
  }, []);

  useEffect(() => {
    let mounted = true;
    void (async () => {
      try {
        const [cfg, st] = await Promise.all([api.getConfig(), api.getState()]);
        if (!mounted) return;
        setConfig(cfg);
        setState(st.state);
        setVersion(st.version);
      } catch (e) {
        if (mounted) notify(e instanceof Error ? e.message : 'Cannot reach local backend server');
      }
    })();

    let ws: WebSocket | null = null;
    let retry: number | undefined;
    let closed = false;

    const connectWs = () => {
      if (closed) return;
      try {
        ws = new WebSocket(wsUrl());
      } catch {
        retry = window.setTimeout(connectWs, 1200);
        return;
      }

      ws.onopen = () => setWsConnected(true);
      ws.onclose = () => {
        setWsConnected(false);
        if (!closed) retry = window.setTimeout(connectWs, 1200);
      };
      ws.onmessage = (ev) => {
        let msg: { type: string; data: any };
        try {
          msg = JSON.parse(ev.data);
        } catch {
          return;
        }
        if (!mounted) return;

        if (msg.type === 'snapshot') {
          setVersion(msg.data.version);
          setState(msg.data.state);
        } else if (msg.type === 'likes') {
          setState((prev) =>
            prev
              ? {
                  ...prev,
                  like_count: msg.data.total ?? prev.like_count,
                  viewer_count: typeof msg.data.viewer_count === 'number' ? msg.data.viewer_count : prev.viewer_count,
                  recent_liker: msg.data.recent_liker ?? prev.recent_liker,
                }
              : prev
          );
        } else if (msg.type === 'tiktok_status') {
          setState((prev) =>
            prev
              ? {
                  ...prev,
                  tiktok_status: msg.data.status,
                  tiktok_username: msg.data.username ?? null,
                  tiktok_room_id: msg.data.room_id ?? null,
                  tiktok_error: msg.data.error ?? null,
                }
              : prev
          );
        } else if (msg.type === 'counters') {
          setState((prev) => (prev ? { ...prev, counters: msg.data } : prev));
        } else if (msg.type === 'event_log') {
          setState((prev) =>
            prev ? { ...prev, recent_events: [msg.data, ...prev.recent_events].slice(0, 100) } : prev
          );
        } else if (msg.type === 'valorant') {
          setState((prev) => (prev ? { ...prev, valorant: msg.data } : prev));
        } else if (msg.type === 'avatar') {
          setState((prev) =>
            prev
              ? { ...prev, audio: { ...prev.audio, level: msg.data.level, speaking: msg.data.speaking } }
              : prev
          );
        } else if (msg.type === 'sim_status') {
          setState((prev) => (prev ? { ...prev, auto_sim_running: msg.data.running } : prev));
        }
      };
    };

    connectWs();
    return () => {
      mounted = false;
      closed = true;
      window.clearTimeout(retry);
      ws?.close();
    };
  }, [notify]);

  const lang: Language = config?.language || 'id';
  const currentNav = NAV_ITEMS.find((n) => n.id === page) || NAV_ITEMS[0];

  const statusKey = (`status_${state?.tiktok_status || 'disconnected'}`) as TranslationKey;

  if (!config || !state) {
    return (
      <div style={{ height: '100vh', display: 'grid', placeItems: 'center', background: '#f7f7f5', color: '#4a4a4a', gap: 12 }}>
        <div style={{ textAlign: 'center' }}>
          <img src="/logo.png" alt="Forminge" style={{ width: 72, height: 72, borderRadius: 18, marginBottom: 12, border: '3px solid #111', boxShadow: '4px 4px 0 #111' }} />
          <div style={{ fontWeight: 700, fontSize: 18, color: '#111111', fontFamily: 'var(--font-display)' }}>Forminge Overlay</div>
          <div style={{ fontSize: 12.5, marginTop: 4 }}>Connecting to local Rust engine...</div>
        </div>
      </div>
    );
  }

  return (
    <div className="app-shell">
      <aside className="sidebar">
        <div className="brand">
          <img className="brand-logo" src="/logo.png" alt="Forminge Overlay Logo" />
          <div className="brand-text">
            <span className="brand-name">Forminge Overlay</span>
            <span className="brand-sub">v{version} · Rust</span>
          </div>
        </div>

        <nav className="nav-list">
          {NAV_ITEMS.map((item) => {
            const Icon = item.icon;
            return (
              <button
                key={item.id}
                id={`nav-${item.id}`}
                className={`nav-btn ${page === item.id ? 'active' : ''}`}
                onClick={() => setPage(item.id)}
              >
                <Icon />
                <span>{t(lang, item.label)}</span>
              </button>
            );
          })}
        </nav>

        <div className="sidebar-footer">
          <div className="lang-toggle">
            <button
              id="lang-id-btn"
              className={`lang-opt ${lang === 'id' ? 'active' : ''}`}
              onClick={() => void saveConfig({ ...config, language: 'id' })}
            >
              ID
            </button>
            <button
              id="lang-en-btn"
              className={`lang-opt ${lang === 'en' ? 'active' : ''}`}
              onClick={() => void saveConfig({ ...config, language: 'en' })}
            >
              EN
            </button>
          </div>
          <div className="status-mini">
            <span className={`dot ${wsConnected ? 'connected' : 'error'}`} />
            <span>{wsConnected ? `127.0.0.1:${config.server_port}` : 'Offline'}</span>
          </div>
        </div>
      </aside>

      <main className="main-col">
        <header className="topbar">
          <div className="topbar-title">
            <h1>{t(lang, currentNav.label)}</h1>
            <p>{t(lang, currentNav.descKey)}</p>
          </div>
          <div className="topbar-actions">
            <div className="status-badge">
              <span className={`dot ${state.tiktok_status}`} />
              <span>
                {t(lang, statusKey)}
                {state.tiktok_username ? ` · @${state.tiktok_username}` : ''}
              </span>
            </div>
          </div>
        </header>

        <div className="page-scroll">
          {page === 'dashboard' && (
            <Dashboard lang={lang} config={config} state={state} onSaveConfig={saveConfig} notify={notify} />
          )}
          {page === 'likes' && (
            <LikesPage lang={lang} config={config} likeCount={state.like_count} onSaveConfig={saveConfig} notify={notify} />
          )}
          {page === 'alerts' && (
            <AlertsPage lang={lang} config={config} onSaveConfig={saveConfig} notify={notify} />
          )}
          {page === 'avatar' && (
            <AvatarPage lang={lang} config={config} audio={state.audio} onSaveConfig={saveConfig} notify={notify} />
          )}
          {page === 'valorant' && (
            <ValorantPage lang={lang} config={config} valorant={state.valorant} onSaveConfig={saveConfig} notify={notify} />
          )}
          {page === 'simulator' && (
            <SimulatorPage lang={lang} config={config} state={state} notify={notify} />
          )}
          {page === 'settings' && (
            <SettingsPage lang={lang} version={version} config={config} onSaveConfig={saveConfig} notify={notify} />
          )}
        </div>
      </main>

      {toast && <div className="toast">{toast}</div>}
    </div>
  );
}
export default App;
