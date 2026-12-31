import { useEffect, useMemo, useState } from 'react';
import { api, closePipLogWindow, setPipLogPinnedNative, startPipLogDrag, wsUrl } from '../api';
import {
  EVENT_FILTER_KINDS,
  buildModePatch,
  buildToggleKindPatch,
  eventMatchesPipFilter,
  formatPipFilterBadge,
  resolvePipFilterState,
} from '../eventFilter';
import type { EventLogEntry, PipLogConfig } from '../types';

const DEFAULT_PIP: PipLogConfig = {
  open: true,
  pinned: false,
  x: 1460,
  y: 24,
  width: 340,
  height: 420,
  opacity: 0.78,
  transparent_bg: true,
  filter: 'all',
  filter_mode: 'all',
  filter_kinds: [],
  font_size: 12,
};

interface ThemeStyle {
  bubbleBg: string;
  bubbleText: string;
  bubbleMuted: string;
  border: string;
  radius: number;
  font: string;
  accent: string;
  panelRgb: string;
  isLight: boolean;
}

const THEME_STYLES: Record<string, ThemeStyle> = {
  'flork-mono': {
    bubbleBg: '#ffffff',
    bubbleText: '#111111',
    bubbleMuted: '#3f3f46',
    border: '#111111',
    radius: 10,
    font: "'Plus Jakarta Sans', 'Segoe UI', system-ui, sans-serif",
    accent: '#111111',
    panelRgb: '24,24,27',
    isLight: true,
  },
  'neon-cyber': {
    bubbleBg: '#070b18',
    bubbleText: '#e0f2fe',
    bubbleMuted: '#bae6fd',
    border: '#22d3ee',
    radius: 4,
    font: "'JetBrains Mono', 'Cascadia Code', 'Consolas', monospace",
    accent: '#22d3ee',
    panelRgb: '5,8,20',
    isLight: false,
  },
  'pastel-anime': {
    bubbleBg: '#fff4f8',
    bubbleText: '#581c59',
    bubbleMuted: '#701a75',
    border: '#f472b6',
    radius: 16,
    font: "'Nunito', 'Plus Jakarta Sans', 'Segoe UI', system-ui, sans-serif",
    accent: '#ec4899',
    panelRgb: '68,24,62',
    isLight: true,
  },
  'manga-shonen': {
    bubbleBg: '#fafafa',
    bubbleText: '#0a0a0a',
    bubbleMuted: '#27272a',
    border: '#0a0a0a',
    radius: 2,
    font: "'Bahnschrift', 'Plus Jakarta Sans', 'Segoe UI', system-ui, sans-serif",
    accent: '#dc2626',
    panelRgb: '18,18,18',
    isLight: true,
  },
  'eva-mecha': {
    bubbleBg: '#110a1f',
    bubbleText: '#f5f3ff',
    bubbleMuted: '#ddd6fe',
    border: '#84cc16',
    radius: 2,
    font: "'JetBrains Mono', 'Cascadia Code', 'Consolas', monospace",
    accent: '#f97316',
    panelRgb: '11,7,20',
    isLight: false,
  },
  'ghibli-botanical': {
    bubbleBg: '#fbf6ec',
    bubbleText: '#2f2419',
    bubbleMuted: '#4a3b2c',
    border: '#5f7f67',
    radius: 12,
    font: "'Palatino Linotype', 'Georgia', 'Plus Jakarta Sans', serif",
    accent: '#3f6a4f',
    panelRgb: '34,42,35',
    isLight: true,
  },
  'bc-asta': {
    bubbleBg: '#141114',
    bubbleText: '#f5f5f4',
    bubbleMuted: '#e7e5e4',
    border: '#dc2626',
    radius: 3,
    font: "'Plus Jakarta Sans', 'Bahnschrift', 'Segoe UI', system-ui, sans-serif",
    accent: '#ef4444',
    panelRgb: '12,10,12',
    isLight: false,
  },
  'bc-yuno': {
    bubbleBg: '#f2fbf7',
    bubbleText: '#0f3d32',
    bubbleMuted: '#115e4b',
    border: '#10b981',
    radius: 12,
    font: "'Plus Jakarta Sans', 'Segoe UI', system-ui, sans-serif",
    accent: '#059669',
    panelRgb: '10,36,28',
    isLight: true,
  },
  'bc-yami': {
    bubbleBg: '#08050f',
    bubbleText: '#f8f5ff',
    bubbleMuted: '#e9d5ff',
    border: '#eab308',
    radius: 4,
    font: "'Plus Jakarta Sans', 'Segoe UI', system-ui, sans-serif",
    accent: '#eab308',
    panelRgb: '8,5,15',
    isLight: false,
  },
  'transparent-minimal': {
    bubbleBg: '#111118',
    bubbleText: '#ffffff',
    bubbleMuted: '#e4e4e7',
    border: '#52525b',
    radius: 12,
    font: "'Plus Jakarta Sans', 'Segoe UI', system-ui, sans-serif",
    accent: '#f5c84b',
    panelRgb: '10,10,14',
    isLight: false,
  },
};

interface RoleVisual {
  label: string;
  color: string;
  badgeBg: string;
  badgeText: string;
  tintDark: string;
  tintLight: string;
}

const ROLE_VISUALS: Record<string, RoleVisual> = {
  host: {
    label: 'HOST',
    color: '#f43f5e',
    badgeBg: '#e11d48',
    badgeText: '#ffffff',
    tintDark: 'rgba(244,63,94,0.16)',
    tintLight: 'rgba(244,63,94,0.12)',
  },
  top_gifter: {
    label: '👑 TOP #1',
    color: '#f59e0b',
    badgeBg: 'linear-gradient(135deg,#f59e0b,#eab308)',
    badgeText: '#111111',
    tintDark: 'rgba(245,158,11,0.22)',
    tintLight: 'rgba(254,243,199,0.92)',
  },
  moderator: {
    label: 'MOD',
    color: '#10b981',
    badgeBg: '#059669',
    badgeText: '#ffffff',
    tintDark: 'rgba(16,185,129,0.16)',
    tintLight: 'rgba(16,185,129,0.12)',
  },
  subscriber: {
    label: 'SUB/SF',
    color: '#a855f7',
    badgeBg: '#9333ea',
    badgeText: '#ffffff',
    tintDark: 'rgba(168,85,247,0.18)',
    tintLight: 'rgba(168,85,247,0.12)',
  },
  friend: {
    label: 'TEMAN',
    color: '#06b6d4',
    badgeBg: '#0891b2',
    badgeText: '#ffffff',
    tintDark: 'rgba(6,182,212,0.16)',
    tintLight: 'rgba(6,182,212,0.12)',
  },
  follower: {
    label: 'FOLLOWER',
    color: '#3b82f6',
    badgeBg: '#2563eb',
    badgeText: '#ffffff',
    tintDark: 'rgba(59,130,246,0.16)',
    tintLight: 'rgba(59,130,246,0.12)',
  },
  viewer: {
    label: 'VIEWER',
    color: '#71717a',
    badgeBg: 'rgba(113,113,122,0.32)',
    badgeText: '#f4f4f5',
    tintDark: 'rgba(24,24,27,0)',
    tintLight: 'rgba(255,255,255,0)',
  },
};

function tagColor(kind: string, simulated: boolean): string {
  if (simulated) return '#d97706';
  switch (kind) {
    case 'like': return '#ec4899';
    case 'follow': return '#3b82f6';
    case 'gift': return '#eab308';
    case 'share': return '#10b981';
    case 'join': return '#64748b';
    case 'chat': return '#8b5cf6';
    case 'music': return '#06b6d4';
    default: return '#52525b';
  }
}

function AvatarCircle({
  user,
  avatarUrl,
  size,
  ringColor,
}: {
  user: string;
  avatarUrl?: string | null;
  size: number;
  ringColor: string;
}) {
  const [failed, setFailed] = useState(false);
  const initial = (user || '?').replace(/^@/, '').trim().slice(0, 1).toUpperCase() || '?';
  const showImg = Boolean(avatarUrl) && !failed;
  return (
    <div
      style={{
        width: size,
        height: size,
        borderRadius: '50%',
        flexShrink: 0,
        border: `2px solid ${ringColor}`,
        background: showImg ? '#18181b' : ringColor,
        color: '#ffffff',
        display: 'grid',
        placeItems: 'center',
        fontSize: Math.max(9, Math.round(size * 0.44)),
        fontWeight: 800,
        overflow: 'hidden',
        boxShadow: 'none',
      }}
    >
      {showImg ? (
        <img
          src={avatarUrl!}
          alt=""
          loading="lazy"
          decoding="async"
          referrerPolicy="no-referrer"
          onError={() => setFailed(true)}
          style={{ width: '100%', height: '100%', objectFit: 'cover', display: 'block' }}
        />
      ) : (
        <span>{initial}</span>
      )}
    </div>
  );
}

export function PipLogPage() {
  const [events, setEvents] = useState<EventLogEntry[]>([]);
  const [pip, setPip] = useState<PipLogConfig>(DEFAULT_PIP);
  const [themeId, setThemeId] = useState<string>('flork-mono');
  const [top1User, setTop1User] = useState<string | null>(null);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);

  useEffect(() => {
    document.documentElement.classList.add('pip-log-view');
    document.documentElement.style.background = 'transparent';
    document.body.style.background = 'transparent';
    document.body.style.margin = '0';
    document.body.style.overflow = 'hidden';
    const rootEl = document.getElementById('root');
    if (rootEl) rootEl.style.background = 'transparent';

    let mounted = true;
    void (async () => {
      try {
        const [st, cfg, appCfg, gf] = await Promise.all([
          api.getState(),
          api.getPipLog(),
          api.getConfig().catch(() => null),
          api.getGifters().catch(() => null),
        ]);
        if (!mounted) return;
        setEvents(st.state.recent_events || []);
        setPip(cfg);
        if (appCfg?.themes?.global) setThemeId(appCfg.themes.global);
        if (gf?.top_gifter_no1?.user) setTop1User(gf.top_gifter_no1.user);
      } catch (err) {
        if (mounted) setErrorMsg(err instanceof Error ? err.message : String(err));
      }
    })();

    let ws: WebSocket | null = null;
    let retry: number | undefined;
    let closed = false;

    const connect = () => {
      if (closed) return;
      try {
        ws = new WebSocket(wsUrl());
      } catch {
        retry = window.setTimeout(connect, 1500);
        return;
      }
      ws.onmessage = (ev) => {
        if (!mounted) return;
        try {
          const msg = JSON.parse(ev.data) as { type: string; data: any };
          if (msg.type === 'snapshot') {
            if (msg.data?.state?.recent_events) setEvents(msg.data.state.recent_events);
            if (msg.data?.config?.themes?.global) setThemeId(msg.data.config.themes.global);
          } else if (msg.type === 'config_updated' && msg.data?.themes?.global) {
            setThemeId(msg.data.themes.global);
          } else if (msg.type === 'gifters') {
            setTop1User(msg.data?.top_gifter_no1?.user || null);
          } else if (msg.type === 'event_log' && msg.data) {
            setEvents((prev) => [msg.data as EventLogEntry, ...prev].slice(0, 60));
          } else if (msg.type === 'events_cleared') {
            setEvents([]);
          } else if (msg.type === 'pip_log_updated' && msg.data) {
            setPip(msg.data as PipLogConfig);
          }
        } catch {
          // ignore malformed ws frame
        }
      };
      ws.onclose = () => {
        if (!closed) retry = window.setTimeout(connect, 1500);
      };
    };
    connect();

    return () => {
      mounted = false;
      closed = true;
      window.clearTimeout(retry);
      ws?.close();
    };
  }, []);

  const filterState = resolvePipFilterState(pip);
  const filtered = useMemo(() => {
    return events.filter((e) => eventMatchesPipFilter(e.kind, pip)).slice(0, 30);
  }, [events, pip]);

  async function patchPip(patch: Partial<PipLogConfig>): Promise<boolean> {
    setPip((prev) => ({ ...prev, ...patch }));
    try {
      const updated = await api.updatePipLog(patch);
      setPip(updated);
      setErrorMsg(null);
      return true;
    } catch (err) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
      return false;
    }
  }

  async function handlePin() {
    try {
      await setPipLogPinnedNative(true);
      await patchPip({ open: true, pinned: true });
    } catch (err) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
      await patchPip({ pinned: false });
    }
  }

  async function handleClose() {
    try {
      await setPipLogPinnedNative(false).catch(() => {});
      await patchPip({ open: false, pinned: false });
      await closePipLogWindow();
    } catch (err) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
    }
  }

  const theme = THEME_STYLES[themeId] || THEME_STYLES['flork-mono'];
  const fontSize = Math.max(10, Math.min(24, Number(pip.font_size) || 12));
  const zoomPct = Math.round((fontSize / 12) * 100);
  const avatarSize = Math.round(fontSize * 2.1);

  const clampedOpacity = Math.max(0, Math.min(1, Number(pip.opacity ?? 0.78)));
  const bgAlpha = pip.transparent_bg ? clampedOpacity : Math.max(0.75, clampedOpacity);
  const isBubbleOnly = pip.transparent_bg && clampedOpacity <= 0.02;

  const containerStyle: React.CSSProperties = {
    width: '100vw',
    height: '100vh',
    display: 'flex',
    flexDirection: 'column',
    borderRadius: isBubbleOnly ? 0 : 12,
    overflow: 'hidden',
    background: isBubbleOnly ? 'transparent' : `rgba(${theme.panelRgb}, ${bgAlpha.toFixed(2)})`,
    border: pip.pinned
      ? isBubbleOnly
        ? '0px solid transparent'
        : '1px solid rgba(255,255,255,0.12)'
      : isBubbleOnly
      ? '1px dashed rgba(255,255,255,0.28)'
      : '1.5px solid rgba(255,255,255,0.26)',
    color: '#f4f4f5',
    fontFamily: theme.font,
    boxSizing: 'border-box',
    pointerEvents: pip.pinned ? 'none' : 'auto',
    userSelect: pip.pinned ? 'none' : 'auto',
  };

  function resolveRole(ev: EventLogEntry): RoleVisual {
    const isTop1Live =
      top1User && ev.user && ev.user.trim().toLowerCase() === top1User.trim().toLowerCase();
    const key = isTop1Live
      ? 'top_gifter'
      : (ev.viewer_role || 'viewer').toLowerCase();
    return ROLE_VISUALS[key] || ROLE_VISUALS.viewer;
  }

  return (
    <div style={containerStyle}>
      {errorMsg && !pip.pinned && (
        <div
          style={{
            background: '#991b1b',
            color: '#fff',
            fontSize: 10.5,
            padding: '4px 8px',
            flexShrink: 0,
            wordBreak: 'break-word',
          }}
        >
          {errorMsg}
        </div>
      )}
      {!pip.pinned ? (
        <>
          <div
            data-tauri-drag-region
            onMouseDown={(e) => {
              if ((e.target as HTMLElement).closest('button,input')) return;
              void startPipLogDrag();
            }}
            style={{
              height: 34,
              display: 'flex',
              alignItems: 'center',
              justifyContent: 'space-between',
              padding: '0 8px 0 10px',
              background: 'rgba(18,18,22,0.88)',
              borderBottom: '1px solid rgba(255,255,255,0.12)',
              cursor: 'move',
              flexShrink: 0,
            }}
          >
            <div style={{ display: 'flex', alignItems: 'center', gap: 6, fontSize: 11.5, fontWeight: 700 }}>
              <span style={{ opacity: 0.55 }}>⋮⋮</span>
              <span>Log Live PiP</span>
            </div>
            <div style={{ display: 'flex', alignItems: 'center', gap: 5 }}>
              <button
                onClick={() => void handlePin()}
                style={{
                  border: 0,
                  borderRadius: 6,
                  padding: '3px 8px',
                  fontSize: 10,
                  fontWeight: 700,
                  background: '#16a34a',
                  color: '#fff',
                  cursor: 'pointer',
                }}
              >
                Pin / Fix
              </button>
              <button
                onClick={() => void handleClose()}
                style={{
                  border: 0,
                  borderRadius: 6,
                  width: 22,
                  height: 22,
                  fontSize: 13,
                  fontWeight: 700,
                  background: 'rgba(255,255,255,0.14)',
                  color: '#fff',
                  cursor: 'pointer',
                }}
              >
                ×
              </button>
            </div>
          </div>

          <div
            style={{
              display: 'flex',
              flexDirection: 'column',
              gap: 3,
              padding: '5px 7px',
              background: 'rgba(15,15,19,0.82)',
              flexShrink: 0,
            }}
          >
            <div style={{ display: 'flex', gap: 3, alignItems: 'center', flexWrap: 'wrap' }}>
              {([
                ['all', 'Semua'],
                ['include', 'Hanya'],
                ['exclude', 'Kecuali'],
              ] as const).map(([m, label]) => {
                const active = filterState.mode === m;
                const isEx = m === 'exclude';
                return (
                  <button
                    key={m}
                    onClick={() => void patchPip(buildModePatch(pip, m))}
                    style={{
                      border: active && isEx ? '1px solid #f87171' : '0',
                      borderRadius: 5,
                      padding: '2px 6px',
                      fontSize: 9.5,
                      fontWeight: 800,
                      whiteSpace: 'nowrap',
                      cursor: 'pointer',
                      background: active
                        ? isEx
                          ? 'rgba(220,38,38,0.85)'
                          : theme.accent
                        : 'rgba(255,255,255,0.1)',
                      color: active
                        ? isEx
                          ? '#ffffff'
                          : themeId === 'neon-cyber' || themeId === 'bc-yami' || themeId === 'transparent-minimal'
                          ? '#09090b'
                          : '#ffffff'
                        : '#d4d4d8',
                    }}
                  >
                    {label}
                  </button>
                );
              })}
            </div>
            <div style={{ display: 'flex', flexWrap: 'wrap', gap: 3 }}>
              {EVENT_FILTER_KINDS.map((f) => {
                const selected = filterState.kinds.includes(f.id);
                const isInc = filterState.mode === 'include' && selected;
                const isExc = filterState.mode === 'exclude' && selected;
                return (
                  <button
                    key={f.id}
                    onClick={() => void patchPip(buildToggleKindPatch(pip, f.id))}
                    style={{
                      border: 0,
                      borderRadius: 5,
                      padding: '2.5px 6px',
                      fontSize: 9.5,
                      fontWeight: 700,
                      whiteSpace: 'nowrap',
                      cursor: 'pointer',
                      textDecoration: isExc ? 'line-through' : 'none',
                      background: isExc
                        ? 'rgba(220,38,38,0.75)'
                        : isInc
                        ? theme.accent
                        : 'rgba(255,255,255,0.12)',
                      color: isExc
                        ? '#fee2e2'
                        : isInc
                        ? themeId === 'neon-cyber' || themeId === 'bc-yami' || themeId === 'transparent-minimal'
                          ? '#09090b'
                          : '#ffffff'
                        : '#e4e4e7',
                    }}
                  >
                    {isExc ? '✕ ' : isInc ? '✓ ' : ''}
                    {f.labelId}
                  </button>
                );
              })}
            </div>
          </div>
        </>
      ) : (
        !isBubbleOnly && (
          <div
            style={{
              display: 'flex',
              justifyContent: 'space-between',
              alignItems: 'center',
              padding: '5px 9px 2px',
              fontSize: 9,
              fontWeight: 800,
              letterSpacing: '0.06em',
              color: 'rgba(255,255,255,0.55)',
              flexShrink: 0,
            }}
          >
            <span>TERKUNCI • KLIK TEMBUS</span>
            <span style={{ color: '#f5c84b' }}>{formatPipFilterBadge(pip)}</span>
          </div>
        )
      )}

      <div
        style={{
          flex: 1,
          overflowY: pip.pinned ? 'hidden' : 'auto',
          padding: pip.pinned ? (isBubbleOnly ? 4 : '4px 8px 8px') : 7,
          display: 'flex',
          flexDirection: 'column',
          gap: Math.max(4, Math.round(fontSize * 0.45)),
        }}
      >
        {filtered.length === 0 ? (
          <div
            style={{
              fontSize: Math.max(11, fontSize - 1),
              color: isBubbleOnly ? '#f4f4f5' : '#a1a1aa',
              textShadow: isBubbleOnly ? '0 1px 4px rgba(0,0,0,0.95)' : 'none',
              textAlign: 'center',
              paddingTop: 18,
            }}
          >
            Menunggu event live...
          </div>
        ) : (
          filtered.map((ev) => {
            const role = resolveRole(ev);
            const isNeutral = role.label === 'VIEWER';
            const borderColor = isNeutral ? theme.border : role.color;
            const tint = theme.isLight ? role.tintLight : role.tintDark;
            const bubbleBackground = isNeutral
              ? theme.bubbleBg
              : `linear-gradient(135deg, ${tint}, transparent), ${theme.bubbleBg}`;
            const lightRoleText: Record<string, string> = {
              '#f43f5e': '#be123c',
              '#f59e0b': '#b45309',
              '#10b981': '#047857',
              '#a855f7': '#7e22ce',
              '#06b6d4': '#0e7490',
              '#3b82f6': '#1d4ed8',
            };
            const nameColor = isNeutral
              ? theme.bubbleText
              : theme.isLight
              ? lightRoleText[role.color] || role.color
              : role.color;
            const tagBg = tagColor(ev.kind, ev.simulated);

            return (
              <div
                key={ev.id}
                style={{
                  display: 'flex',
                  alignItems: 'flex-start',
                  gap: Math.max(7, Math.round(fontSize * 0.62)),
                  padding: `${Math.max(5, Math.round(fontSize * 0.45))}px ${Math.max(8, Math.round(fontSize * 0.7))}px`,
                  borderRadius: theme.radius,
                  background: bubbleBackground,
                  border: `1.5px solid ${borderColor}`,
                  boxShadow: 'none',
                  color: theme.bubbleText,
                  fontSize,
                  lineHeight: 1.32,
                }}
              >
                <AvatarCircle
                  user={ev.user}
                  avatarUrl={ev.avatar_url}
                  size={avatarSize}
                  ringColor={isNeutral ? theme.accent : role.color}
                />
                <div style={{ flex: 1, minWidth: 0, display: 'flex', flexDirection: 'column', gap: 2 }}>
                  <div
                    style={{
                      display: 'flex',
                      alignItems: 'center',
                      gap: 5,
                      flexWrap: 'wrap',
                      minWidth: 0,
                    }}
                  >
                    <strong
                      style={{
                        fontSize: fontSize,
                        fontWeight: 800,
                        color: nameColor,
                        whiteSpace: 'nowrap',
                        overflow: 'hidden',
                        textOverflow: 'ellipsis',
                        maxWidth: '100%',
                      }}
                    >
                      {ev.user}
                    </strong>
                    {!isNeutral && (
                      <span
                        style={{
                          fontSize: Math.max(7.5, Math.round(fontSize * 0.66)),
                          fontWeight: 900,
                          padding: '1px 5px',
                          borderRadius: 4,
                          background: role.badgeBg,
                          color: role.badgeText,
                          letterSpacing: '0.03em',
                          flexShrink: 0,
                        }}
                      >
                        {role.label}
                      </span>
                    )}
                    <span
                      style={{
                        fontSize: Math.max(7.5, Math.round(fontSize * 0.64)),
                        fontWeight: 800,
                        textTransform: 'uppercase',
                        padding: '1px 4px',
                        borderRadius: 4,
                        background: tagBg,
                        color: '#fff',
                        flexShrink: 0,
                      }}
                    >
                      {ev.simulated ? `SIM:${ev.kind}` : ev.kind}
                    </span>
                  </div>
                  <div
                    style={{
                      fontSize: Math.max(10, fontSize - 0.5),
                      color: theme.bubbleMuted,
                      wordBreak: 'break-word',
                    }}
                  >
                    {ev.detail}
                  </div>
                </div>
              </div>
            );
          })
        )}
      </div>

      {!pip.pinned && (
        <div
          style={{
            minHeight: 30,
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'space-between',
            flexWrap: 'wrap',
            gap: 6,
            padding: '4px 8px',
            background: 'rgba(18,18,22,0.9)',
            borderTop: '1px solid rgba(255,255,255,0.1)',
            fontSize: 10,
            flexShrink: 0,
          }}
        >
          <label style={{ display: 'flex', alignItems: 'center', gap: 4, cursor: 'pointer', whiteSpace: 'nowrap' }}>
            <input
              type="checkbox"
              checked={pip.transparent_bg}
              onChange={(e) => void patchPip({ transparent_bg: e.target.checked })}
            />
            <span>Transparan</span>
          </label>

          <div style={{ display: 'flex', alignItems: 'center', gap: 4 }}>
            <input
              type="range"
              min={0}
              max={1}
              step={0.01}
              value={clampedOpacity}
              onChange={(e) => setPip((p) => ({ ...p, opacity: Number(e.target.value) }))}
              onMouseUp={() => void patchPip({ opacity: clampedOpacity })}
              onTouchEnd={() => void patchPip({ opacity: clampedOpacity })}
              onKeyUp={() => void patchPip({ opacity: clampedOpacity })}
              style={{ width: 60 }}
              title="Opasitas latar belakang (0% = hanya bubble chat)"
            />
            <span style={{ width: 28, textAlign: 'right', fontWeight: 700 }}>
              {Math.round(clampedOpacity * 100)}%
            </span>
          </div>

          <div style={{ display: 'flex', alignItems: 'center', gap: 3 }}>
            <button
              onClick={() => void patchPip({ font_size: Math.max(10, fontSize - 1) })}
              title="Perkecil bubble chat"
              style={{
                border: 0,
                borderRadius: 4,
                width: 19,
                height: 19,
                fontSize: 12,
                fontWeight: 800,
                background: 'rgba(255,255,255,0.14)',
                color: '#fff',
                cursor: 'pointer',
                lineHeight: 1,
              }}
            >
              −
            </button>
            <span style={{ minWidth: 32, textAlign: 'center', fontWeight: 700 }} title="Zoom bubble chat">
              {zoomPct}%
            </span>
            <button
              onClick={() => void patchPip({ font_size: Math.min(24, fontSize + 1) })}
              title="Perbesar bubble chat"
              style={{
                border: 0,
                borderRadius: 4,
                width: 19,
                height: 19,
                fontSize: 12,
                fontWeight: 800,
                background: 'rgba(255,255,255,0.14)',
                color: '#fff',
                cursor: 'pointer',
                lineHeight: 1,
              }}
            >
              +
            </button>
          </div>
        </div>
      )}
    </div>
  );
}
