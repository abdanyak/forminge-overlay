import { useEffect, useRef, useState } from 'react';
import { api, overlayBaseUrl } from '../api';
import { t } from '../i18n';
import type { AppConfig, Language, RuntimeState } from '../types';

interface Props {
  lang: Language;
  config: AppConfig;
  state: RuntimeState;
  onSaveConfig: (next: AppConfig) => Promise<void>;
  notify: (msg: string) => void;
}

export function Dashboard({ lang, config, state, onSaveConfig, notify }: Props) {
  const [username, setUsername] = useState(config.tiktok.username || '');
  const [busy, setBusy] = useState(false);
  const [elapsedSec, setElapsedSec] = useState(0);
  const hydratedRef = useRef(Boolean(config.tiktok.username));

  useEffect(() => {
    if (!hydratedRef.current && config.tiktok.username) {
      hydratedRef.current = true;
      setUsername(config.tiktok.username);
    }
  }, [config.tiktok.username]);

  const isConnecting =
    state.tiktok_status === 'connecting' || state.tiktok_status === 'reconnecting';
  const isActive = state.tiktok_status === 'connected' || isConnecting;

  useEffect(() => {
    if (!isConnecting) {
      setElapsedSec(0);
      return;
    }
    const started = Date.now();
    const id = window.setInterval(() => {
      setElapsedSec(Math.floor((Date.now() - started) / 1000));
    }, 1000);
    return () => window.clearInterval(id);
  }, [isConnecting, state.tiktok_status]);

  const base = overlayBaseUrl(config.server_port);
  const overlayLinks = [
    { key: 'url_likes' as const, path: '/overlay/likes' },
    { key: 'url_alerts' as const, path: '/overlay/alerts' },
    { key: 'url_avatar' as const, path: '/overlay/avatar' },
    { key: 'url_valorant' as const, path: '/overlay/valorant' },
    { key: 'url_mlbb' as const, path: '/overlay/mlbb' },
    { key: 'url_all' as const, path: '/overlay/all' },
  ];

  async function handleConnect() {
    if (!username.trim()) return;
    setBusy(true);
    try {
      await api.connectTikTok(username.trim());
    } catch (e) {
      notify(e instanceof Error ? e.message : String(e));
    } finally {
      setBusy(false);
    }
  }

  async function handleDisconnect() {
    setBusy(true);
    try {
      await api.disconnectTikTok();
    } finally {
      setBusy(false);
    }
  }

  async function copyUrl(url: string) {
    try {
      await navigator.clipboard.writeText(url);
      notify(t(lang, 'copied'));
    } catch {
      notify(url);
    }
  }

  async function fire(event: string) {
    try {
      await api.fireSim({ event, count: event === 'like_burst' ? 50 : undefined });
    } catch (e) {
      notify(e instanceof Error ? e.message : String(e));
    }
  }

  return (
    <div className="page-inner">
      <div className="stats-grid">
        <div className="stat-card">
          <div className="stat-label">{t(lang, 'stat_likes')}</div>
          <div className="stat-value">
            {state.like_count.toLocaleString('en-US')}
          </div>
          <div className="stat-meta">
            / {config.likes.goal.toLocaleString('en-US')} {lang === 'en' ? 'likes' : 'tap'}
          </div>
        </div>
        <div className="stat-card">
          <div className="stat-label">{t(lang, 'stat_follows')}</div>
          <div className="stat-value">
            {state.counters.follows.toLocaleString('en-US')}
          </div>
          <div className="stat-meta">
            Join: {state.counters.joins}
          </div>
        </div>
        <div className="stat-card">
          <div className="stat-label">{t(lang, 'stat_gifts')}</div>
          <div className="stat-value">
            {state.counters.gifts.toLocaleString('en-US')}
          </div>
          <div className="stat-meta">{state.counters.diamonds.toLocaleString('en-US')} 💎</div>
        </div>
        <div className="stat-card">
          <div className="stat-label">{t(lang, 'stat_viewers')}</div>
          <div className="stat-value">{state.viewer_count.toLocaleString('en-US')}</div>
          <div className="stat-meta">Share: {state.counters.shares}</div>
        </div>
      </div>

      <div className="grid-2">
        <div className="card stack">
          <div>
            <div className="card-title">{t(lang, 'tiktok_card_title')}</div>
            <div className="card-desc">{t(lang, 'tiktok_card_desc')}</div>
          </div>

          <div style={{ display: 'flex', gap: 8 }}>
            <input
              id="tiktok-username-input"
              className="input input-mono"
              value={username}
              placeholder={t(lang, 'tiktok_placeholder')}
              onChange={(e) => setUsername(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === 'Enter' && !isActive) void handleConnect();
              }}
            />
            {isActive ? (
              <button id="tiktok-disconnect-btn" className="btn btn-danger" onClick={handleDisconnect} disabled={busy}>
                {isConnecting ? t(lang, 'cancel') : t(lang, 'disconnect')}
              </button>
            ) : (
              <button id="tiktok-connect-btn" className="btn btn-primary" onClick={handleConnect} disabled={busy || !username.trim()}>
                {t(lang, 'connect')}
              </button>
            )}
          </div>

          {state.tiktok_status === 'connecting' && (
            <div className="notice" id="tiktok-connecting-info">
              {state.tiktok_room_id ? t(lang, 'tiktok_opening_stream') : t(lang, 'tiktok_connecting_room')}{' '}
              {elapsedSec > 0 ? `(${elapsedSec}s)` : ''}
            </div>
          )}

          {state.tiktok_status === 'connected' && state.tiktok_room_id && (
            <div className="notice" id="tiktok-connected-info" style={{ fontFamily: 'var(--font-mono)', fontSize: 12 }}>
              ● @{state.tiktok_username} · Room ID: {state.tiktok_room_id}
            </div>
          )}

          <div className="switch-row">
            <span className="label">{t(lang, 'auto_connect')}</span>
            <label className="switch">
              <input
                type="checkbox"
                checked={config.tiktok.auto_connect}
                onChange={(e) =>
                  void onSaveConfig({
                    ...config,
                    tiktok: { ...config.tiktok, auto_connect: e.target.checked, username: username.trim() },
                  })
                }
              />
              <span className="switch-track" />
            </label>
          </div>

          {state.tiktok_error && (
            <div
              className={`notice ${state.tiktok_status === 'reconnecting' ? 'warn' : 'error'}`}
              style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', gap: 10 }}
            >
              <span>{state.tiktok_error}</span>
              {(state.tiktok_status === 'error' || state.tiktok_status === 'reconnecting') && (
                <button
                  className="btn btn-sm"
                  style={{ flexShrink: 0 }}
                  onClick={() => void api.openLogsFolder().catch((err) => notify(String(err)))}
                >
                  {t(lang, 'open_logs_btn')}
                </button>
              )}
            </div>
          )}
          <div className="notice warn">{t(lang, 'tiktok_note')}</div>
        </div>

        <div className="card stack">
          <div>
            <div className="card-title">{t(lang, 'overlay_urls_title')}</div>
            <div className="card-desc">{t(lang, 'overlay_urls_desc')}</div>
          </div>

          {overlayLinks.map((item) => {
            const fullUrl = `${base}${item.path}`;
            return (
              <div className="url-row" key={item.path}>
                <span className="url-label">{t(lang, item.key)}</span>
                <span className="url-code" title={fullUrl}>{fullUrl}</span>
                <button className="btn btn-sm" onClick={() => void copyUrl(fullUrl)}>
                  {t(lang, 'copy')}
                </button>
                <a className="btn btn-sm" href={fullUrl} target="_blank" rel="noreferrer" style={{ textDecoration: 'none' }}>
                  {t(lang, 'open')}
                </a>
              </div>
            );
          })}
        </div>
      </div>

      <div className="grid-split">
        <div className="card stack">
          <div className="card-header" style={{ marginBottom: 4 }}>
            <div>
              <div className="card-title">{t(lang, 'recent_feed_title')}</div>
            </div>
            <div className="btn-row">
              <button
                id="clear-events-btn"
                className="btn btn-sm btn-danger"
                onClick={async () => {
                  await api.clearEvents();
                  notify(t(lang, 'logs_cleared'));
                }}
              >
                {t(lang, 'clear_logs')}
              </button>
              <button
                className="btn btn-sm"
                onClick={async () => {
                  await api.resetCounters();
                  await api.resetLikes();
                  notify(t(lang, 'saved'));
                }}
              >
                {t(lang, 'reset_counters')}
              </button>
            </div>
          </div>

          {state.recent_events.length === 0 ? (
            <div className="notice">{t(lang, 'recent_feed_empty')}</div>
          ) : (
            <div className="feed-list">
              {state.recent_events.map((ev) => (
                <div className="feed-item" key={ev.id}>
                  <span className={`feed-tag tag-${ev.kind}`}>{ev.kind}</span>
                  <span className="feed-user">{ev.user}</span>
                  <span className="feed-detail">{ev.detail}</span>
                  {ev.simulated && <span className="sim-pill">SIM</span>}
                  <span className="feed-time">{new Date(ev.timestamp).toLocaleTimeString()}</span>
                </div>
              ))}
            </div>
          )}
        </div>

        <div className="card stack">
          <div>
            <div className="card-title">{t(lang, 'quick_test_title')}</div>
            <div className="card-desc">{t(lang, 'quick_test_desc')}</div>
          </div>
          <div className="btn-row">
            <button id="qt-like" className="btn" onClick={() => void fire('like_burst')}>♥ +50 Like</button>
            <button id="qt-join" className="btn" onClick={() => void fire('join')}>{t(lang, 'ev_join')}</button>
            <button id="qt-follow" className="btn" onClick={() => void fire('follow')}>{t(lang, 'ev_follow')}</button>
            <button id="qt-share" className="btn" onClick={() => void fire('share')}>{t(lang, 'ev_share')}</button>
            <button id="qt-gift" className="btn btn-primary" onClick={() => void fire('gift')}>🎁 {t(lang, 'ev_gift')}</button>
          </div>
          <div className="btn-row">
            <button className="btn btn-sm" onClick={() => void api.testTalk(1800)}>
              🎤 {t(lang, 'avatar_test_talk')}
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
