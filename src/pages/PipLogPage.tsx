import { useEffect, useMemo, useState } from 'react';
import { api, closePipLogWindow, setPipLogPinnedNative, startPipLogDrag, wsUrl } from '../api';
import type { EventLogEntry, PipLogConfig } from '../types';

const FILTER_OPTIONS = [
  { id: 'all', label: 'Semua' },
  { id: 'like', label: 'Like' },
  { id: 'follow', label: 'Follow' },
  { id: 'gift', label: 'Gift' },
  { id: 'share', label: 'Share' },
  { id: 'join', label: 'Join' },
  { id: 'chat', label: 'Chat' },
  { id: 'music', label: 'Musik' },
] as const;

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
  font_size: 12,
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

export function PipLogPage() {
  const [events, setEvents] = useState<EventLogEntry[]>([]);
  const [pip, setPip] = useState<PipLogConfig>(DEFAULT_PIP);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);

  useEffect(() => {
    document.documentElement.style.background = 'transparent';
    document.body.style.background = 'transparent';
    document.body.style.margin = '0';
    document.body.style.overflow = 'hidden';

    let mounted = true;
    void (async () => {
      try {
        const [st, cfg] = await Promise.all([api.getState(), api.getPipLog()]);
        if (!mounted) return;
        setEvents(st.state.recent_events || []);
        setPip(cfg);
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
          if (msg.type === 'snapshot' && msg.data?.state?.recent_events) {
            setEvents(msg.data.state.recent_events);
          } else if (msg.type === 'event_log' && msg.data) {
            setEvents((prev) => [msg.data as EventLogEntry, ...prev].slice(0, 80));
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

  const filtered = useMemo(() => {
    const f = pip.filter || 'all';
    return events.filter((e) => f === 'all' || e.kind.toLowerCase() === f).slice(0, 40);
  }, [events, pip.filter]);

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

  const bgAlpha = pip.transparent_bg ? Math.max(0.18, Math.min(0.95, pip.opacity * 0.72)) : Math.max(0.75, pip.opacity);
  const containerStyle: React.CSSProperties = {
    width: '100vw',
    height: '100vh',
    display: 'flex',
    flexDirection: 'column',
    borderRadius: 12,
    overflow: 'hidden',
    background: `rgba(10, 10, 14, ${bgAlpha.toFixed(2)})`,
    border: pip.pinned ? '1px solid rgba(255,255,255,0.12)' : '1.5px solid rgba(255,255,255,0.3)',
    color: '#f4f4f5',
    fontFamily: "'Plus Jakarta Sans', 'Segoe UI', system-ui, sans-serif",
    boxSizing: 'border-box',
    pointerEvents: pip.pinned ? 'none' : 'auto',
    userSelect: pip.pinned ? 'none' : 'auto',
  };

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
              height: 36,
              display: 'flex',
              alignItems: 'center',
              justifyContent: 'space-between',
              padding: '0 8px 0 10px',
              background: 'rgba(24,24,27,0.9)',
              borderBottom: '1px solid rgba(255,255,255,0.12)',
              cursor: 'move',
              flexShrink: 0,
            }}
          >
            <div style={{ display: 'flex', alignItems: 'center', gap: 6, fontSize: 12, fontWeight: 700 }}>
              <span style={{ opacity: 0.55 }}>⋮⋮</span>
              <span>Log Live PiP</span>
            </div>
            <div style={{ display: 'flex', alignItems: 'center', gap: 5 }}>
              <button
                onClick={() => void handlePin()}
                style={{
                  border: 0,
                  borderRadius: 6,
                  padding: '4px 8px',
                  fontSize: 10.5,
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
                  width: 24,
                  height: 24,
                  fontSize: 14,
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
              gap: 4,
              padding: '6px 8px',
              overflowX: 'auto',
              background: 'rgba(15,15,19,0.75)',
              flexShrink: 0,
            }}
          >
            {FILTER_OPTIONS.map((f) => {
              const active = (pip.filter || 'all') === f.id;
              return (
                <button
                  key={f.id}
                  onClick={() => void patchPip({ filter: f.id })}
                  style={{
                    border: 0,
                    borderRadius: 5,
                    padding: '3px 7px',
                    fontSize: 10,
                    fontWeight: 700,
                    whiteSpace: 'nowrap',
                    cursor: 'pointer',
                    background: active ? '#fff' : 'rgba(255,255,255,0.12)',
                    color: active ? '#09090b' : '#e4e4e7',
                  }}
                >
                  {f.label}
                </button>
              );
            })}
          </div>
        </>
      ) : (
        <div
          style={{
            display: 'flex',
            justifyContent: 'space-between',
            alignItems: 'center',
            padding: '5px 9px 2px',
            fontSize: 9,
            fontWeight: 800,
            letterSpacing: '0.06em',
            color: 'rgba(255,255,255,0.52)',
            flexShrink: 0,
          }}
        >
          <span>TERKUNCI • KLIK TEMBUS</span>
          <span style={{ color: '#f5c84b' }}>{(pip.filter || 'all').toUpperCase()}</span>
        </div>
      )}

      <div
        style={{
          flex: 1,
          overflowY: pip.pinned ? 'hidden' : 'auto',
          padding: pip.pinned ? '4px 8px 8px' : 8,
          display: 'flex',
          flexDirection: 'column',
          gap: 5,
        }}
      >
        {filtered.length === 0 ? (
          <div style={{ fontSize: 11, color: '#a1a1aa', textAlign: 'center', paddingTop: 18 }}>
            Menunggu event live...
          </div>
        ) : (
          filtered.map((ev) => (
            <div
              key={ev.id}
              style={{
                display: 'flex',
                alignItems: 'flex-start',
                gap: 6,
                padding: '4px 7px',
                borderRadius: 6,
                background: pip.transparent_bg ? 'rgba(0,0,0,0.34)' : 'rgba(255,255,255,0.07)',
                fontSize: pip.font_size || 12,
                lineHeight: 1.3,
              }}
            >
              <span
                style={{
                  fontSize: 8.5,
                  fontWeight: 800,
                  textTransform: 'uppercase',
                  padding: '2px 5px',
                  borderRadius: 4,
                  background: tagColor(ev.kind, ev.simulated),
                  color: '#fff',
                  flexShrink: 0,
                  marginTop: 1,
                }}
              >
                {ev.simulated ? `SIM:${ev.kind}` : ev.kind}
              </span>
              <span style={{ wordBreak: 'break-word' }}>
                <strong style={{ color: '#fff' }}>{ev.user}</strong>{' '}
                <span style={{ color: '#e4e4e7' }}>{ev.detail}</span>
              </span>
            </div>
          ))
        )}
      </div>

      {!pip.pinned && (
        <div
          style={{
            height: 28,
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'space-between',
            padding: '0 8px',
            background: 'rgba(24,24,27,0.88)',
            borderTop: '1px solid rgba(255,255,255,0.1)',
            fontSize: 10,
            flexShrink: 0,
          }}
        >
          <label style={{ display: 'flex', alignItems: 'center', gap: 5, cursor: 'pointer' }}>
            <input
              type="checkbox"
              checked={pip.transparent_bg}
              onChange={(e) => void patchPip({ transparent_bg: e.target.checked })}
            />
            <span>Transparan</span>
          </label>
          <div style={{ display: 'flex', alignItems: 'center', gap: 5 }}>
            <input
              type="range"
              min={0.25}
              max={1}
              step={0.05}
              value={pip.opacity}
              onChange={(e) => setPip((p) => ({ ...p, opacity: Number(e.target.value) }))}
              onMouseUp={() => void patchPip({ opacity: pip.opacity })}
              onTouchEnd={() => void patchPip({ opacity: pip.opacity })}
              style={{ width: 66 }}
            />
            <span style={{ width: 30, textAlign: 'right', fontWeight: 700 }}>
              {Math.round(pip.opacity * 100)}%
            </span>
          </div>
        </div>
      )}
    </div>
  );
}
