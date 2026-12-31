import { useEffect, useMemo, useRef, useState } from 'react';
import { api, closePipLogWindow, isPipLogWindowOpen, isTauri, openPipLogWindow, overlayBaseUrl, setPipLogPinnedNative } from '../api';
import {
  EVENT_FILTER_KINDS,
  buildModePatch,
  buildToggleKindPatch,
  eventMatchesPipFilter,
  formatPipFilterSummary,
  resolvePipFilterState,
} from '../eventFilter';
import { t } from '../i18n';
import type { AppConfig, Language, ReportsSummary, RuntimeState } from '../types';

interface Props {
  lang: Language;
  config: AppConfig;
  state: RuntimeState;
  reports: ReportsSummary | null;
  onReportsChange: (rep: ReportsSummary) => void;
  onSaveConfig: (next: AppConfig) => Promise<void>;
  notify: (msg: string) => void;
}

function formatDurationHms(secs: number): string {
  const s = Math.max(0, Math.floor(secs || 0));
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  const rem = s % 60;
  if (h > 0) return `${h}j ${String(m).padStart(2, '0')}m ${String(rem).padStart(2, '0')}d`;
  if (m > 0) return `${m}m ${String(rem).padStart(2, '0')}d`;
  return `${rem}d`;
}

export function Dashboard({ lang, config, state, reports, onReportsChange, onSaveConfig, notify }: Props) {
  const [username, setUsername] = useState(config.tiktok.username || '');
  const [busy, setBusy] = useState(false);
  const [elapsedSec, setElapsedSec] = useState(0);
  const [reportRange, setReportRange] = useState<'today' | 'week' | 'month'>('today');
  const hydratedRef = useRef(Boolean(config.tiktok.username));

  const filterState = resolvePipFilterState(config.pip_log);
  const pipPinned = Boolean(config.pip_log?.pinned);
  const pipOpacity = config.pip_log?.opacity ?? 0.78;
  const pipTransparent = config.pip_log?.transparent_bg ?? true;
  const [localOpacity, setLocalOpacity] = useState(pipOpacity);
  const [pipOpenLive, setPipOpenLive] = useState(Boolean(config.pip_log?.open));

  useEffect(() => {
    setLocalOpacity(pipOpacity);
  }, [pipOpacity]);

  useEffect(() => {
    if (!isTauri()) {
      setPipOpenLive(Boolean(config.pip_log?.open));
      return;
    }
    void isPipLogWindowOpen().then((open) => setPipOpenLive(open));
  }, [config.pip_log?.open]);

  const filteredEvents = useMemo(
    () => state.recent_events.filter((ev) => eventMatchesPipFilter(ev.kind, config.pip_log)),
    [state.recent_events, config.pip_log]
  );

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
    { key: 'url_gifters' as const, path: '/overlay/gifters' },
    { key: 'url_avatar' as const, path: '/overlay/avatar' },
    { key: 'url_valorant' as const, path: '/overlay/valorant' },
    { key: 'url_mlbb' as const, path: '/overlay/mlbb' },
    { key: 'url_music' as const, path: '/overlay/music' },
    { key: 'url_goals' as const, path: '/overlay/goals' },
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

  const reportTotals = reportRange === 'today'
    ? reports?.today
    : reportRange === 'week'
    ? reports?.week_totals
    : reports?.month_totals;
  const reportDays = reportRange === 'week'
    ? (reports?.daily_7d || [])
    : reportRange === 'month'
    ? (reports?.daily_30d || [])
    : [];
  const maxLikesDay = Math.max(1, ...reportDays.map((d) => d.likes || 0));
  const activeReportDays = reportDays.filter(
    (d) => d.likes > 0 || d.follows > 0 || d.gifts > 0 || d.shares > 0 || d.joins > 0 || d.live_duration_secs > 0
  );

  return (
    <div className="page-inner dashboard-page-inner">
      <div className="dashboard-layout">
        <div className="dashboard-main">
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

      {/* Daily / Weekly / Monthly Stream Reports */}
      <div className="card stack">
        <div className="card-header" style={{ flexWrap: 'wrap', gap: 10 }}>
          <div style={{ display: 'flex', alignItems: 'center', gap: 10, flexWrap: 'wrap' }}>
            <div>
              <div className="card-title">
                {lang === 'en' ? 'Stream Analytics & Reports' : 'Laporan Perkembangan Live'}
              </div>
              <div className="card-desc">
                {lang === 'en'
                  ? 'Daily, 7-day, and 30-day totals (real TikTok Live events & connected Live duration).'
                  : 'Rekam harian, 7 hari, dan 30 hari (event TikTok Live asli & durasi koneksi Live).'}
              </div>
            </div>
            {reports?.is_live_tracking && (
              <span className="pill" style={{ background: '#dcfce7', color: '#166534', fontWeight: 700, fontSize: 11 }}>
                ● {lang === 'en' ? 'RECORDING LIVE' : 'MEREKAM LIVE'}
              </span>
            )}
          </div>
          <div className="btn-row">
            {([
              ['today', lang === 'en' ? 'Today' : 'Hari Ini'],
              ['week', lang === 'en' ? '7 Days' : '7 Hari'],
              ['month', lang === 'en' ? '30 Days' : '30 Hari'],
            ] as const).map(([key, label]) => (
              <button
                key={key}
                id={`report-tab-${key}`}
                className={`btn btn-sm ${reportRange === key ? 'btn-primary' : ''}`}
                onClick={() => setReportRange(key)}
              >
                {label}
              </button>
            ))}
            <button
              className="btn btn-sm"
              onClick={async () => {
                try {
                  const rep = await api.resetReportToday();
                  onReportsChange(rep);
                  notify(lang === 'en' ? "Today's report reset" : 'Laporan hari ini direset');
                } catch (e) {
                  notify(String(e));
                }
              }}
            >
              {lang === 'en' ? 'Reset Today' : 'Reset Hari Ini'}
            </button>
          </div>
        </div>

        <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(130px, 1fr))', gap: 10 }}>
          {[
            ['Likes', (reportTotals?.likes ?? 0).toLocaleString('en-US')],
            ['Follow', (reportTotals?.follows ?? 0).toLocaleString('en-US')],
            ['Gift (Coin)', `${(reportTotals?.gifts ?? 0).toLocaleString('en-US')} (${(reportTotals?.diamonds ?? 0).toLocaleString('en-US')})`],
            ['Share', (reportTotals?.shares ?? 0).toLocaleString('en-US')],
            [lang === 'en' ? 'Joins' : 'Pengunjung Join', (reportTotals?.joins ?? 0).toLocaleString('en-US')],
            [lang === 'en' ? 'Live Duration' : 'Durasi Live', formatDurationHms(reportTotals?.live_duration_secs ?? 0)],
          ].map(([label, value]) => (
            <div
              key={label}
              style={{
                padding: '10px 12px',
                borderRadius: 10,
                background: 'var(--bg-subtle, #f8fafc)',
                border: '1px solid var(--border, #e4e4e7)',
              }}
            >
              <div style={{ fontSize: 11, fontWeight: 700, color: 'var(--muted, #71717a)' }}>{label}</div>
              <div style={{ fontSize: 18, fontWeight: 800, marginTop: 2, fontVariantNumeric: 'tabular-nums' }}>{value}</div>
            </div>
          ))}
        </div>

        {reportRange !== 'today' && (
          <div className="stack" style={{ gap: 10 }}>
            <div
              style={{
                display: 'flex',
                alignItems: 'flex-end',
                gap: reportRange === 'week' ? 10 : 3,
                height: 92,
                padding: '12px 10px 8px',
                borderRadius: 10,
                background: '#fafafa',
                border: '1px solid #e4e4e7',
              }}
            >
              {reportDays.map((d, idx) => {
                const pct = d.likes > 0 ? Math.max(8, Math.round((d.likes / maxLikesDay) * 100)) : 4;
                const showLbl = reportDays.length <= 7 || idx === 0 || idx === reportDays.length - 1 || idx % 5 === 0;
                return (
                  <div
                    key={d.date}
                    title={`${d.date}: ${d.likes} likes, ${d.follows} follow, ${d.gifts} gift, ${formatDurationHms(d.live_duration_secs)}`}
                    style={{ flex: 1, display: 'flex', flexDirection: 'column', alignItems: 'center', height: '100%', justifyContent: 'flex-end', gap: 4 }}
                  >
                    <div
                      style={{
                        width: '100%',
                        height: `${Math.round(pct * 0.56)}px`,
                        borderRadius: 3,
                        background: d.likes > 0 ? '#09090b' : '#e4e4e7',
                      }}
                    />
                    <span style={{ fontSize: reportDays.length <= 7 ? 10 : 8, color: '#71717a', minHeight: 11 }}>
                      {showLbl ? d.date.slice(5) : ''}
                    </span>
                  </div>
                );
              })}
            </div>

            {activeReportDays.length > 0 && (
              <div style={{ overflowX: 'auto' }}>
                <table style={{ width: '100%', borderCollapse: 'collapse', fontSize: 12 }}>
                  <thead>
                    <tr style={{ textAlign: 'left', color: '#71717a', borderBottom: '1px solid #e4e4e7' }}>
                      <th style={{ padding: '6px 8px' }}>{lang === 'en' ? 'Date' : 'Tanggal'}</th>
                      <th style={{ padding: '6px 8px' }}>Like</th>
                      <th style={{ padding: '6px 8px' }}>Follow</th>
                      <th style={{ padding: '6px 8px' }}>Gift</th>
                      <th style={{ padding: '6px 8px' }}>Share</th>
                      <th style={{ padding: '6px 8px' }}>Join</th>
                      <th style={{ padding: '6px 8px' }}>{lang === 'en' ? 'Duration' : 'Durasi'}</th>
                    </tr>
                  </thead>
                  <tbody>
                    {[...activeReportDays].reverse().map((d) => (
                      <tr key={d.date} style={{ borderBottom: '1px solid #f4f4f5' }}>
                        <td style={{ padding: '6px 8px', fontWeight: 700 }}>{d.date}</td>
                        <td style={{ padding: '6px 8px' }}>{d.likes.toLocaleString('en-US')}</td>
                        <td style={{ padding: '6px 8px' }}>{d.follows}</td>
                        <td style={{ padding: '6px 8px' }}>{d.gifts} ({d.diamonds})</td>
                        <td style={{ padding: '6px 8px' }}>{d.shares}</td>
                        <td style={{ padding: '6px 8px' }}>{d.joins}</td>
                        <td style={{ padding: '6px 8px', fontWeight: 600 }}>{formatDurationHms(d.live_duration_secs)}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            )}
          </div>
        )}
      </div>

      <div className="dashboard-connect-grid">
        <div className="card stack">
          <div>
            <div className="card-title">{t(lang, 'tiktok_card_title')}</div>
            <div className="card-desc">{t(lang, 'tiktok_card_desc')}</div>
          </div>

          <div style={{ display: 'flex', gap: 8, alignItems: 'center' }}>
            <input
              id="tiktok-username-input"
              className="input input-mono"
              style={{ flex: 1, minWidth: 0 }}
              value={username}
              placeholder={t(lang, 'tiktok_placeholder')}
              onChange={(e) => setUsername(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === 'Enter' && !isActive) void handleConnect();
              }}
            />
            {isActive ? (
              <button
                id="tiktok-disconnect-btn"
                className="btn btn-danger"
                style={{ flexShrink: 0 }}
                onClick={handleDisconnect}
                disabled={busy}
              >
                {isConnecting ? t(lang, 'cancel') : t(lang, 'disconnect')}
              </button>
            ) : (
              <button
                id="tiktok-connect-btn"
                className="btn btn-primary"
                style={{ flexShrink: 0 }}
                onClick={handleConnect}
                disabled={busy || !username.trim()}
              >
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

          <div className="stack" style={{ gap: 7 }}>
            {overlayLinks.map((item) => {
              const fullUrl = `${base}${item.path}`;
              return (
                <div className="dashboard-url-row" key={item.path}>
                  <div className="dashboard-url-meta">
                    <span className="dashboard-url-label">{t(lang, item.key)}</span>
                    <span className="dashboard-url-code" title={fullUrl}>{fullUrl}</span>
                  </div>
                  <div style={{ display: 'flex', gap: 6, flexShrink: 0 }}>
                    <button className="btn btn-sm" onClick={() => void copyUrl(fullUrl)}>
                      {lang === 'en' ? 'Copy' : 'Salin'}
                    </button>
                    <a className="btn btn-sm" href={fullUrl} target="_blank" rel="noreferrer" style={{ textDecoration: 'none' }}>
                      {t(lang, 'open')}
                    </a>
                  </div>
                </div>
              );
            })}
          </div>
        </div>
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
          <button className="btn btn-sm" onClick={() => void api.testTalk(1800)}>
            🎤 {t(lang, 'avatar_test_talk')}
          </button>
        </div>
      </div>
      </div>

      <div className="card stack dashboard-log-rail">
            <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', gap: 8 }}>
              <div className="card-title">{t(lang, 'recent_feed_title')}</div>
              <span
                className="pill"
                style={{
                  background: pipOpenLive ? '#dcfce7' : '#f4f4f5',
                  color: pipOpenLive ? '#166534' : '#52525b',
                  fontWeight: 700,
                  fontSize: 10.5,
                  flexShrink: 0,
                  whiteSpace: 'nowrap',
                }}
              >
                {pipOpenLive
                  ? lang === 'en'
                    ? 'PiP Open'
                    : 'PiP Terbuka'
                  : lang === 'en'
                  ? 'PiP Closed'
                  : 'PiP Tertutup'}
              </span>
            </div>

            <div className="btn-row" style={{ gap: 6, flexWrap: 'wrap' }}>
                {!pipOpenLive ? (
                  <button
                    id="pip-log-open-btn"
                    className="btn btn-sm"
                    onClick={async () => {
                      try {
                        await api.updatePipLog({ open: true, pinned: false });
                        await openPipLogWindow();
                        setPipOpenLive(true);
                        notify(lang === 'en' ? 'PiP window opened' : 'Jendela PiP dibuka');
                      } catch (err) {
                        setPipOpenLive(false);
                        await api.updatePipLog({ open: false, pinned: false }).catch(() => {});
                        notify(
                          `${lang === 'en' ? 'Failed to open PiP' : 'Gagal membuka PiP'}: ${
                            err instanceof Error ? err.message : String(err)
                          }`
                        );
                      }
                    }}
                  >
                    {lang === 'en' ? 'Pop Out PiP' : 'Popup PiP'}
                  </button>
                ) : (
                  <button
                    id="pip-log-close-btn"
                    className="btn btn-sm"
                    onClick={async () => {
                      try {
                        if (isTauri()) {
                          await setPipLogPinnedNative(false).catch(() => {});
                          await closePipLogWindow();
                        }
                        await api.updatePipLog({ open: false, pinned: false });
                        setPipOpenLive(false);
                        notify(lang === 'en' ? 'PiP closed' : 'PiP ditutup');
                      } catch (err) {
                        notify(
                          `${lang === 'en' ? 'Failed to close PiP' : 'Gagal menutup PiP'}: ${
                            err instanceof Error ? err.message : String(err)
                          }`
                        );
                      }
                    }}
                  >
                    {lang === 'en' ? 'Close PiP' : 'Tutup PiP'}
                  </button>
                )}
                {pipOpenLive && !pipPinned && (
                  <button
                    id="pip-log-pin-btn"
                    className="btn btn-sm btn-primary"
                    onClick={async () => {
                      try {
                        await setPipLogPinnedNative(true);
                        await api.updatePipLog({ open: true, pinned: true });
                        notify(lang === 'en' ? 'PiP pinned (click-through)' : 'PiP dikunci (klik tembus)');
                      } catch (err) {
                        notify(
                          `${lang === 'en' ? 'Failed to pin PiP' : 'Gagal mengunci PiP'}: ${
                            err instanceof Error ? err.message : String(err)
                          }`
                        );
                      }
                    }}
                  >
                    {lang === 'en' ? 'Pin' : 'Pin'}
                  </button>
                )}
                {pipPinned && (
                  <button
                    id="pip-log-unlock-btn"
                    className="btn btn-sm btn-primary"
                    onClick={async () => {
                      try {
                        if (isTauri()) {
                          await setPipLogPinnedNative(false);
                        }
                        await api.updatePipLog({ pinned: false });
                        notify(lang === 'en' ? 'PiP unlocked' : 'PiP dibuka kuncinya');
                      } catch (err) {
                        await api.updatePipLog({ pinned: false }).catch(() => {});
                        notify(
                          `${lang === 'en' ? 'Failed to unlock PiP' : 'Gagal membuka kunci PiP'}: ${
                            err instanceof Error ? err.message : String(err)
                          }`
                        );
                      }
                    }}
                  >
                    {lang === 'en' ? 'Unlock' : 'Buka Kunci'}
                  </button>
                )}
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

            <div style={{ display: 'flex', alignItems: 'center', gap: 8, fontSize: 12 }}>
              <span style={{ color: '#71717a', fontWeight: 600, flexShrink: 0 }}>
                {lang === 'en' ? 'Opacity' : 'Opasitas'}
              </span>
              <input
                type="range"
                min={0}
                max={1}
                step={0.01}
                value={localOpacity}
                onChange={(e) => {
                  const v = Number(e.target.value);
                  setLocalOpacity(v);
                }}
                onMouseUp={async () => {
                  try {
                    await api.updatePipLog({ opacity: localOpacity });
                    notify(`${lang === 'en' ? 'PiP opacity' : 'Opasitas PiP'}: ${Math.round(localOpacity * 100)}%`);
                  } catch (err) {
                    notify(err instanceof Error ? err.message : String(err));
                  }
                }}
                onTouchEnd={async () => {
                  try {
                    await api.updatePipLog({ opacity: localOpacity });
                  } catch (err) {
                    notify(err instanceof Error ? err.message : String(err));
                  }
                }}
                onKeyUp={async () => {
                  try {
                    await api.updatePipLog({ opacity: localOpacity });
                  } catch (err) {
                    notify(err instanceof Error ? err.message : String(err));
                  }
                }}
                style={{ flex: 1, minWidth: 70, accentColor: '#09090b' }}
                title={lang === 'en' ? '0% shows bubbles only' : '0% = hanya bubble chat tanpa background'}
              />
              <span style={{ fontWeight: 700, minWidth: 34, textAlign: 'right', fontVariantNumeric: 'tabular-nums' }}>
                {Math.round(localOpacity * 100)}%
              </span>
            </div>

            <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', gap: 8, fontSize: 12 }}>
              <div style={{ display: 'flex', alignItems: 'center', gap: 5 }}>
                <span style={{ color: '#71717a', fontWeight: 600 }}>Zoom</span>
                <button
                  className="btn btn-sm"
                  style={{ padding: '2px 7px' }}
                  onClick={async () => {
                    const nextSize = Math.max(10, (config.pip_log?.font_size ?? 12) - 1);
                    await api.updatePipLog({ font_size: nextSize }).catch(() => {});
                  }}
                >
                  −
                </button>
                <span style={{ fontWeight: 700, minWidth: 36, textAlign: 'center', fontVariantNumeric: 'tabular-nums' }}>
                  {Math.round(((config.pip_log?.font_size ?? 12) / 12) * 100)}%
                </span>
                <button
                  className="btn btn-sm"
                  style={{ padding: '2px 7px' }}
                  onClick={async () => {
                    const nextSize = Math.min(24, (config.pip_log?.font_size ?? 12) + 1);
                    await api.updatePipLog({ font_size: nextSize }).catch(() => {});
                  }}
                >
                  +
                </button>
              </div>
              <label style={{ display: 'inline-flex', alignItems: 'center', gap: 6, fontWeight: 600, cursor: 'pointer', flexShrink: 0 }}>
                <span className="switch">
                  <input
                    type="checkbox"
                    checked={pipTransparent}
                    onChange={async () => {
                      try {
                        const nextVal = !pipTransparent;
                        await api.updatePipLog({ transparent_bg: nextVal });
                        notify(
                          nextVal
                            ? lang === 'en'
                              ? 'PiP transparent background ON'
                              : 'Latar transparan PiP aktif'
                            : lang === 'en'
                            ? 'PiP transparent background OFF'
                            : 'Latar transparan PiP nonaktif'
                        );
                      } catch (err) {
                        notify(err instanceof Error ? err.message : String(err));
                      }
                    }}
                  />
                  <span className="switch-track" />
                </span>
                <span style={{ fontSize: 11.5 }}>{pipTransparent ? 'Transparan' : 'Solid'}</span>
              </label>
            </div>
            {pipPinned && (
              <span className="pill" style={{ background: '#dcfce7', color: '#166534', fontWeight: 700, fontSize: 10.5, alignSelf: 'flex-start' }}>
                {lang === 'en' ? 'CLICK-THROUGH ACTIVE' : 'KLIK TEMBUS AKTIF'}
              </span>
            )}

          <div style={{ display: 'flex', flexDirection: 'column', gap: 6 }}>
            <div style={{ display: 'flex', alignItems: 'center', gap: 5, flexWrap: 'wrap' }}>
              <span style={{ fontSize: 11, fontWeight: 700, color: '#71717a', marginRight: 2 }}>Filter:</span>
              {([
                ['all', lang === 'en' ? 'All' : 'Semua'],
                ['include', lang === 'en' ? 'Only' : 'Hanya'],
                ['exclude', lang === 'en' ? 'Except' : 'Kecuali'],
              ] as const).map(([m, label]) => {
                const active = filterState.mode === m;
                const isEx = m === 'exclude';
                return (
                  <button
                    key={m}
                    id={`log-mode-${m}`}
                    className={`btn btn-sm ${active && !isEx ? 'btn-primary' : ''}`}
                    style={{
                      padding: '3px 8px',
                      fontSize: 11,
                      ...(active && isEx
                        ? { background: '#fee2e2', borderColor: '#dc2626', color: '#991b1b' }
                        : {}),
                    }}
                    onClick={() => void api.updatePipLog(buildModePatch(config.pip_log, m))}
                  >
                    {label}
                  </button>
                );
              })}
            </div>
            <div style={{ display: 'flex', gap: 5, flexWrap: 'wrap' }}>
              {EVENT_FILTER_KINDS.map((f) => {
                const selected = filterState.kinds.includes(f.id);
                const isInc = filterState.mode === 'include' && selected;
                const isExc = filterState.mode === 'exclude' && selected;
                return (
                  <button
                    key={f.id}
                    id={`log-filter-${f.id}`}
                    className={`btn btn-sm ${isInc ? 'btn-primary' : ''}`}
                    style={{
                      padding: '4px 8px',
                      fontSize: 11.5,
                      ...(isExc
                        ? {
                            background: '#fee2e2',
                            borderColor: '#dc2626',
                            color: '#991b1b',
                            textDecoration: 'line-through',
                          }
                        : {}),
                    }}
                    onClick={() => void api.updatePipLog(buildToggleKindPatch(config.pip_log, f.id))}
                  >
                    {isExc ? '✕ ' : isInc ? '✓ ' : ''}
                    {lang === 'en' ? f.labelEn : f.labelId}
                  </button>
                );
              })}
            </div>
            <div
              style={{
                fontSize: 10.5,
                fontWeight: 600,
                color: filterState.mode === 'exclude' ? '#991b1b' : '#71717a',
              }}
            >
              {formatPipFilterSummary(config.pip_log, lang)}
            </div>
          </div>

          {filteredEvents.length === 0 ? (
            <div className="notice">{t(lang, 'recent_feed_empty')}</div>
          ) : (
            <div className="feed-list">
              {filteredEvents.map((ev) => (
                <div
                  className="feed-item"
                  key={ev.id}
                  style={{ display: 'flex', flexDirection: 'column', alignItems: 'stretch', gap: 3, padding: '7px 9px' }}
                >
                  <div style={{ display: 'flex', alignItems: 'center', gap: 6, minWidth: 0 }}>
                    <span className={`feed-tag tag-${ev.kind}`} style={{ flexShrink: 0 }}>{ev.kind}</span>
                    <span
                      className="feed-user"
                      style={{ flex: 1, minWidth: 0, overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}
                    >
                      {ev.user}
                    </span>
                    {ev.simulated && <span className="sim-pill" style={{ flexShrink: 0 }}>SIM</span>}
                    <span className="feed-time" style={{ flexShrink: 0, whiteSpace: 'nowrap' }}>
                      {new Date(ev.timestamp).toLocaleTimeString()}
                    </span>
                  </div>
                  {ev.detail && (
                    <div
                      className="feed-detail"
                      style={{ fontSize: 11.5, color: '#52525b', lineHeight: 1.35, wordBreak: 'break-word' }}
                    >
                      {ev.detail}
                    </div>
                  )}
                </div>
              ))}
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
