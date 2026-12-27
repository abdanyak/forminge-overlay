import { useCallback, useEffect, useRef, useState } from 'react';
import { API_BASE, overlayBaseUrl } from '../api';
import { t } from '../i18n';
import type { AppConfig, CanvasConfig, CanvasItem, Language } from '../types';

interface Props {
  lang: Language;
  config: AppConfig;
  onSaveConfig: (next: AppConfig) => Promise<void>;
  notify: (msg: string) => void;
}

type WidgetKey = 'likes' | 'alerts' | 'valorant' | 'avatar';
type HandleMode = 'move' | 'scale-nw' | 'scale-ne' | 'scale-sw' | 'scale-se' | 'resize-e' | 'resize-s';

const WIDGET_META: Array<{ key: WidgetKey; labelId: string; labelEn: string; path: string }> = [
  { key: 'likes', labelId: 'Like Counter', labelEn: 'Like Counter', path: '/overlay/likes' },
  { key: 'alerts', labelId: 'Live Alerts', labelEn: 'Live Alerts', path: '/overlay/alerts?muted=1' },
  { key: 'valorant', labelId: 'Valorant Rank', labelEn: 'Valorant Rank', path: '/overlay/valorant' },
  { key: 'avatar', labelId: 'Reactive Avatar', labelEn: 'Reactive Avatar', path: '/overlay/avatar' },
];

interface ResPreset {
  id: string;
  label: string;
  orientation: 'landscape' | 'portrait';
  width: number;
  height: number;
}

const RES_PRESETS: ResPreset[] = [
  { id: '1080p', label: '16:9 · 1920×1080 (FHD)', orientation: 'landscape', width: 1920, height: 1080 },
  { id: '720p', label: '16:9 · 1280×720 (HD)', orientation: 'landscape', width: 1280, height: 720 },
  { id: '1440p', label: '16:9 · 2560×1440 (2K)', orientation: 'landscape', width: 2560, height: 1440 },
  { id: 'p1080', label: '9:16 · 1080×1920 (TikTok FHD)', orientation: 'portrait', width: 1080, height: 1920 },
  { id: 'p720', label: '9:16 · 720×1280 (TikTok HD)', orientation: 'portrait', width: 720, height: 1280 },
];

function defaultLandscape(width = 1920, height = 1080): CanvasConfig {
  const sx = width / 1920;
  const sy = height / 1080;
  const sc = Math.min(sx, sy);
  return {
    orientation: 'landscape',
    width,
    height,
    likes: { visible: true, x: Math.round(32 * sx), y: Math.round(32 * sy), w: 500, h: 470, scale: Number(sc.toFixed(2)), z: 2 },
    alerts: { visible: true, x: Math.round(width - 620 * sc - 32 * sx), y: Math.round(28 * sy), w: 620, h: 240, scale: Number(sc.toFixed(2)), z: 4 },
    valorant: { visible: true, x: Math.round(32 * sx), y: Math.round(height - 250 * sc - 32 * sy), w: 500, h: 250, scale: Number(sc.toFixed(2)), z: 2 },
    avatar: { visible: true, x: Math.round(width - 420 * sc - 30 * sx), y: Math.round(height - 480 * sc - 20 * sy), w: 420, h: 480, scale: Number(sc.toFixed(2)), z: 3 },
  };
}

function defaultPortrait(width = 1080, height = 1920): CanvasConfig {
  const sx = width / 1080;
  const sy = height / 1920;
  const sc = Math.min(sx, sy);
  return {
    orientation: 'portrait',
    width,
    height,
    alerts: { visible: true, x: Math.round(90 * sx), y: Math.round(60 * sy), w: 900, h: 260, scale: Number(sc.toFixed(2)), z: 4 },
    likes: { visible: true, x: Math.round(140 * sx), y: Math.round(360 * sy), w: 800, h: 440, scale: Number(sc.toFixed(2)), z: 2 },
    valorant: { visible: true, x: Math.round(140 * sx), y: Math.round(920 * sy), w: 800, h: 300, scale: Number(sc.toFixed(2)), z: 2 },
    avatar: { visible: true, x: Math.round(300 * sx), y: Math.round(1320 * sy), w: 480, h: 560, scale: Number(sc.toFixed(2)), z: 3 },
  };
}

function gcd(a: number, b: number): number {
  return b === 0 ? a : gcd(b, a % b);
}

function formatRatio(w: number, h: number): string {
  if (!w || !h) return '16:9';
  const g = gcd(Math.round(w), Math.round(h));
  const rw = Math.round(w / g);
  const rh = Math.round(h / g);
  if (rw === 16 && rh === 9) return '16:9';
  if (rw === 9 && rh === 16) return '9:16';
  return `${rw}:${rh}`;
}

function normalizeCanvas(c: CanvasConfig): CanvasConfig {
  const portrait = c.orientation === 'portrait';
  const width = c.width && c.width > 0 ? c.width : portrait ? 720 : 1280;
  const height = c.height && c.height > 0 ? c.height : portrait ? 1280 : 720;
  return { ...c, width, height };
}

function roundSnap(val: number, step: number): number {
  return step <= 1 ? Math.round(val) : Math.round(val / step) * step;
}

export function CanvasPage({ lang, config, onSaveConfig, notify }: Props) {
  const [draft, setDraft] = useState<CanvasConfig>(() => normalizeCanvas(config.canvas));
  const [selected, setSelected] = useState<WidgetKey>('likes');
  const [bg, setBg] = useState<'checker' | 'dark' | 'light'>('checker');
  const [zoomMode, setZoomMode] = useState<'fit' | number>('fit');
  const [snap, setSnap] = useState<number>(4);
  const [showGuides, setShowGuides] = useState(true);
  const [keepInside, setKeepInside] = useState(false);
  const [saving, setSaving] = useState(false);
  const [dragging, setDragging] = useState(false);
  const containerRef = useRef<HTMLDivElement>(null);
  const [fitScale, setFitScale] = useState(0.5);

  const cw = Math.max(320, Math.min(3840, draft.width || (draft.orientation === 'portrait' ? 1080 : 1920)));
  const ch = Math.max(320, Math.min(3840, draft.height || (draft.orientation === 'portrait' ? 1920 : 1080)));

  // Workspace padding in canvas-pixels so overflowing scaled widgets & edge labels stay visible
  const padX = Math.round(Math.max(120, cw * 0.08));
  const padY = Math.round(Math.max(84, ch * 0.08));
  const wsW = cw + padX * 2;
  const wsH = ch + padY * 2;

  useEffect(() => {
    const updateFit = () => {
      const el = containerRef.current;
      if (!el) return;
      const availW = Math.max(300, el.clientWidth - 28);
      const availH = draft.orientation === 'portrait' ? 680 : 580;
      setFitScale(Math.max(0.12, Math.min(availW / wsW, availH / wsH, 1)));
    };
    updateFit();
    const ro = new ResizeObserver(updateFit);
    if (containerRef.current) ro.observe(containerRef.current);
    window.addEventListener('resize', updateFit);
    return () => {
      ro.disconnect();
      window.removeEventListener('resize', updateFit);
    };
  }, [wsW, wsH, draft.orientation]);

  const viewScale = zoomMode === 'fit' ? fitScale : zoomMode;

  const patchItem = useCallback((key: WidgetKey, p: Partial<CanvasItem>) => {
    setDraft((prev) => ({ ...prev, [key]: { ...prev[key], ...p } }));
  }, []);

  // Precision keyboard nudge (1px arrows, 10px Shift+arrows)
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      const tag = (e.target as HTMLElement | null)?.tagName;
      if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT') return;
      const step = e.shiftKey ? 10 : 1;
      let dx = 0;
      let dy = 0;
      if (e.key === 'ArrowLeft') dx = -step;
      else if (e.key === 'ArrowRight') dx = step;
      else if (e.key === 'ArrowUp') dy = -step;
      else if (e.key === 'ArrowDown') dy = step;
      else return;
      e.preventDefault();
      setDraft((prev) => {
        const cur = prev[selected];
        const rw = cur.w * cur.scale;
        const rh = cur.h * cur.scale;
        let nx = cur.x + dx;
        let ny = cur.y + dy;
        if (keepInside) {
          nx = Math.max(0, Math.min(cw - rw, nx));
          ny = Math.max(0, Math.min(ch - rh, ny));
        } else {
          nx = Math.max(-cw * 0.5, Math.min(cw, nx));
          ny = Math.max(-ch * 0.5, Math.min(ch, ny));
        }
        return { ...prev, [selected]: { ...cur, x: Math.round(nx), y: Math.round(ny) } };
      });
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [selected, keepInside, cw, ch]);

  function startDrag(e: React.PointerEvent, key: WidgetKey, mode: HandleMode) {
    e.preventDefault();
    e.stopPropagation();
    setSelected(key);
    setDragging(true);
    const startX = e.clientX;
    const startY = e.clientY;
    const initial = draft[key];
    const initRW = initial.w * initial.scale;
    const initRH = initial.h * initial.scale;

    const onMove = (ev: PointerEvent) => {
      const dx = (ev.clientX - startX) / viewScale;
      const dy = (ev.clientY - startY) / viewScale;

      if (mode === 'move') {
        let nx = roundSnap(initial.x + dx, snap);
        let ny = roundSnap(initial.y + dy, snap);
        if (keepInside) {
          nx = Math.max(0, Math.min(Math.max(0, cw - initRW), nx));
          ny = Math.max(0, Math.min(Math.max(0, ch - initRH), ny));
        } else {
          nx = Math.max(-cw * 0.5, Math.min(cw, nx));
          ny = Math.max(-ch * 0.5, Math.min(ch, ny));
        }
        patchItem(key, { x: nx, y: ny });
      } else if (mode === 'resize-e') {
        // Divide by initial.scale so edge handle tracks cursor 1:1 even when scaled
        const nw = Math.max(120, Math.min(Math.max(cw, ch), roundSnap(initial.w + dx / initial.scale, snap)));
        patchItem(key, { w: nw });
      } else if (mode === 'resize-s') {
        const nh = Math.max(80, Math.min(Math.max(cw, ch), roundSnap(initial.h + dy / initial.scale, snap)));
        patchItem(key, { h: nh });
      } else {
        // Corner handles perform crisp proportional scaling anchored at the opposite corner
        const factorX =
          mode === 'scale-se' || mode === 'scale-ne'
            ? (initRW + dx) / Math.max(1, initRW)
            : (initRW - dx) / Math.max(1, initRW);
        const factorY =
          mode === 'scale-se' || mode === 'scale-sw'
            ? (initRH + dy) / Math.max(1, initRH)
            : (initRH - dy) / Math.max(1, initRH);
        const dominant = Math.abs(factorX - 1) >= Math.abs(factorY - 1) ? factorX : factorY;
        const nextScale = Math.max(0.3, Math.min(2.5, Number((initial.scale * dominant).toFixed(2))));
        const nextRW = initial.w * nextScale;
        const nextRH = initial.h * nextScale;

        let nx = initial.x;
        let ny = initial.y;
        if (mode === 'scale-nw' || mode === 'scale-sw') {
          nx = Math.round(initial.x + initRW - nextRW);
        }
        if (mode === 'scale-nw' || mode === 'scale-ne') {
          ny = Math.round(initial.y + initRH - nextRH);
        }
        patchItem(key, { x: nx, y: ny, scale: nextScale });
      }
    };

    const onUp = () => {
      setDragging(false);
      window.removeEventListener('pointermove', onMove);
      window.removeEventListener('pointerup', onUp);
    };
    window.addEventListener('pointermove', onMove);
    window.addEventListener('pointerup', onUp);
  }

  function applyResolution(nextW: number, nextH: number, nextOrientation?: 'landscape' | 'portrait') {
    const w = Math.max(320, Math.min(3840, Math.round(nextW)));
    const h = Math.max(320, Math.min(3840, Math.round(nextH)));
    const ori = nextOrientation ?? (h > w ? 'portrait' : 'landscape');

    if (ori !== draft.orientation) {
      setDraft(ori === 'portrait' ? defaultPortrait(w, h) : defaultLandscape(w, h));
      return;
    }

    // Scale positions & widget scale proportionally so the layout stays visually identical
    const sx = w / cw;
    const sy = h / ch;
    const sc = Math.min(sx, sy);
    const scaleItem = (it: CanvasItem): CanvasItem => ({
      ...it,
      x: Math.round(it.x * sx),
      y: Math.round(it.y * sy),
      scale: Math.max(0.3, Math.min(2.5, Number((it.scale * sc).toFixed(2)))),
    });
    setDraft({
      orientation: ori,
      width: w,
      height: h,
      likes: scaleItem(draft.likes),
      alerts: scaleItem(draft.alerts),
      valorant: scaleItem(draft.valorant),
      avatar: scaleItem(draft.avatar),
    });
  }

  function fitWidgetInside(key: WidgetKey) {
    const cur = draft[key];
    let nextScale = cur.scale;
    if (cur.w * nextScale > cw || cur.h * nextScale > ch) {
      nextScale = Math.max(0.3, Math.min(cw / cur.w, ch / cur.h, 2.5));
      nextScale = Number(nextScale.toFixed(2));
    }
    const rw = cur.w * nextScale;
    const rh = cur.h * nextScale;
    const nx = Math.max(0, Math.min(cw - rw, cur.x));
    const ny = Math.max(0, Math.min(ch - rh, cur.y));
    patchItem(key, { x: Math.round(nx), y: Math.round(ny), scale: nextScale });
  }

  async function save() {
    setSaving(true);
    try {
      await onSaveConfig({ ...config, canvas: { ...draft, width: cw, height: ch } });
      notify(t(lang, 'saved'));
    } finally {
      setSaving(false);
    }
  }

  async function copyAllUrl() {
    const url = `${overlayBaseUrl(config.server_port)}/overlay/all`;
    try {
      await navigator.clipboard.writeText(url);
      notify(t(lang, 'copied'));
    } catch {
      notify(url);
    }
  }

  const item = draft[selected];
  const selMeta = WIDGET_META.find((m) => m.key === selected)!;
  const selRW = Math.round(item.w * item.scale);
  const selRH = Math.round(item.h * item.scale);
  const activeRatio = formatRatio(cw, ch);
  const matchingPreset = RES_PRESETS.find((p) => p.width === cw && p.height === ch);

  // Selected overlay chrome coordinates in screen pixels inside workspace
  const selLeft = (padX + item.x) * viewScale;
  const selTop = (padY + item.y) * viewScale;
  const selBoxW = item.w * item.scale * viewScale;
  const selBoxH = item.h * item.scale * viewScale;
  const flipBadgeInside = selTop < 28;
  const isOverflowing = item.x < 0 || item.y < 0 || item.x + selRW > cw || item.y + selRH > ch;

  return (
    <div className="page-inner">
      <div className="card">
        <div className="card-header" style={{ marginBottom: 12 }}>
          <div>
            <div className="card-title" style={{ display: 'flex', alignItems: 'center', gap: 10, flexWrap: 'wrap' }}>
              <span>{t(lang, 'canvas_title')}</span>
              <span
                id="canvas-res-badge"
                className="pill-mono"
                style={{
                  fontSize: 11.5,
                  fontWeight: 700,
                  padding: '2px 8px',
                  borderRadius: 999,
                  background: 'var(--bg-subtle)',
                  border: '1px solid var(--border)',
                  color: 'var(--text)',
                }}
              >
                {activeRatio} · {cw} × {ch} px
              </span>
            </div>
            <div className="card-desc">
              {lang === 'en'
                ? 'Drag widgets to move, drag corners to scale proportionally (edge bars resize box). Dimmed outer margin shows overflow so nothing gets hidden.'
                : 'Seret widget untuk memindah, tarik sudut untuk scale proporsional (garis samping mengubah ukuran kotak). Area luar yang diredupkan tetap terlihat agar tidak ada bagian terpotong.'}
            </div>
          </div>
          <div className="btn-row">
            <button id="canvas-copy-all" className="btn" onClick={() => void copyAllUrl()}>
              {t(lang, 'canvas_copy_all')}
            </button>
            <button
              className="btn"
              onClick={() => setDraft(draft.orientation === 'portrait' ? defaultPortrait(cw, ch) : defaultLandscape(cw, ch))}
            >
              {t(lang, 'canvas_reset')}
            </button>
            <button id="canvas-save-btn" className="btn btn-primary" onClick={save} disabled={saving}>
              {saving ? t(lang, 'saving') : t(lang, 'canvas_save')}
            </button>
          </div>
        </div>

        {/* Resolution presets + view toolbar */}
        <div className="btn-row" style={{ justifyContent: 'space-between', marginBottom: 10, flexWrap: 'wrap', gap: 8 }}>
          <div className="btn-row" style={{ flexWrap: 'wrap', gap: 6, alignItems: 'center' }}>
            <select
              id="canvas-res-preset"
              className="select"
              style={{ width: 'auto', minWidth: 230, height: 32, padding: '0 10px', fontSize: 12.5 }}
              value={matchingPreset ? matchingPreset.id : 'custom'}
              onChange={(e) => {
                const found = RES_PRESETS.find((p) => p.id === e.target.value);
                if (found) applyResolution(found.width, found.height, found.orientation);
              }}
            >
              {RES_PRESETS.map((p) => (
                <option key={p.id} value={p.id}>{p.label}</option>
              ))}
              {!matchingPreset && (
                <option value="custom">Custom · {cw}×{ch}</option>
              )}
            </select>
            <div style={{ display: 'inline-flex', alignItems: 'center', gap: 4 }}>
              <input
                aria-label="Canvas Width"
                className="input input-mono"
                type="number"
                min={320}
                max={3840}
                step={10}
                style={{ width: 74, height: 32, padding: '0 6px', fontSize: 12 }}
                value={cw}
                onChange={(e) => {
                  const v = Number(e.target.value);
                  if (v >= 320 && v <= 3840) applyResolution(v, ch);
                }}
              />
              <span style={{ fontSize: 12, color: 'var(--text-muted)' }}>×</span>
              <input
                aria-label="Canvas Height"
                className="input input-mono"
                type="number"
                min={320}
                max={3840}
                step={10}
                style={{ width: 74, height: 32, padding: '0 6px', fontSize: 12 }}
                value={ch}
                onChange={(e) => {
                  const v = Number(e.target.value);
                  if (v >= 320 && v <= 3840) applyResolution(cw, v);
                }}
              />
            </div>
          </div>

          <div className="btn-row" style={{ flexWrap: 'wrap', gap: 6, alignItems: 'center' }}>
            <select
              aria-label="Snap Grid"
              className="select"
              style={{ width: 'auto', height: 32, padding: '0 8px', fontSize: 12 }}
              value={snap}
              onChange={(e) => setSnap(Number(e.target.value))}
            >
              <option value={1}>Snap: 1px</option>
              <option value={4}>Snap: 4px</option>
              <option value={8}>Snap: 8px</option>
              <option value={16}>Snap: 16px</option>
            </select>
            <button
              className={`btn btn-sm ${showGuides ? 'btn-primary' : ''}`}
              onClick={() => setShowGuides((v) => !v)}
            >
              Guide
            </button>
            <select
              aria-label="Canvas Zoom"
              className="select"
              style={{ width: 'auto', height: 32, padding: '0 8px', fontSize: 12 }}
              value={zoomMode === 'fit' ? 'fit' : String(zoomMode)}
              onChange={(e) => setZoomMode(e.target.value === 'fit' ? 'fit' : Number(e.target.value))}
            >
              <option value="fit">Zoom: Fit ({Math.round(fitScale * 100)}%)</option>
              <option value="0.35">35%</option>
              <option value="0.5">50%</option>
              <option value="0.75">75%</option>
              <option value="1">100% (1:1)</option>
            </select>
            <button className={`btn btn-sm ${bg === 'checker' ? 'btn-primary' : ''}`} onClick={() => setBg('checker')}>
              {t(lang, 'bg_checker')}
            </button>
            <button className={`btn btn-sm ${bg === 'dark' ? 'btn-primary' : ''}`} onClick={() => setBg('dark')}>
              {t(lang, 'bg_dark')}
            </button>
            <button className={`btn btn-sm ${bg === 'light' ? 'btn-primary' : ''}`} onClick={() => setBg('light')}>
              {t(lang, 'bg_light')}
            </button>
          </div>
        </div>

        {/* Unclipped artboard workspace with padded margin around the OBS output frame */}
        <div
          ref={containerRef}
          className={`preview-box ${bg === 'checker' ? 'checker' : bg === 'light' ? 'light' : ''}`}
          style={{
            display: 'flex',
            justifyContent: zoomMode === 'fit' ? 'center' : 'flex-start',
            alignItems: 'center',
            padding: 12,
            overflow: 'auto',
            minHeight: Math.round(wsH * fitScale) + 28,
            maxHeight: 740,
          }}
        >
          <div
            id="canvas-workspace"
            style={{
              position: 'relative',
              width: Math.round(wsW * viewScale),
              height: Math.round(wsH * viewScale),
              flexShrink: 0,
              margin: zoomMode === 'fit' ? '0 auto' : undefined,
            }}
          >
            {/* Outer dimming veil clipped to workspace showing area outside the OBS output frame */}
            <div style={{ position: 'absolute', inset: 0, overflow: 'hidden', pointerEvents: 'none', zIndex: 0 }}>
              <div
                style={{
                  position: 'absolute',
                  left: padX * viewScale,
                  top: padY * viewScale,
                  width: cw * viewScale,
                  height: ch * viewScale,
                  boxShadow: '0 0 0 9999px rgba(9, 9, 11, 0.22)',
                  pointerEvents: 'none',
                }}
              />
            </div>

            {/* Exact OBS output frame outline & precision guides */}
            <div
              id="canvas-stage"
              style={{
                position: 'absolute',
                left: padX * viewScale,
                top: padY * viewScale,
                width: cw * viewScale,
                height: ch * viewScale,
                border: '1.5px solid #09090b',
                boxShadow: 'inset 0 0 0 1px rgba(255,255,255,0.65)',
                pointerEvents: 'none',
                zIndex: 1,
                overflow: 'visible',
              }}
            >
              <span
                style={{
                  position: 'absolute',
                  top: -24,
                  left: '50%',
                  transform: 'translateX(-50%)',
                  fontSize: 11,
                  fontWeight: 700,
                  fontFamily: 'var(--font-mono)',
                  color: '#ffffff',
                  background: '#09090b',
                  padding: '2px 9px',
                  borderRadius: 4,
                  whiteSpace: 'nowrap',
                }}
              >
                OBS {cw}×{ch} ({activeRatio})
              </span>
              {showGuides && (
                <>
                  {/* Center crosshair */}
                  <div style={{ position: 'absolute', left: '50%', top: 0, bottom: 0, borderLeft: '1px dashed rgba(9,9,11,0.35)' }} />
                  <div style={{ position: 'absolute', top: '50%', left: 0, right: 0, borderTop: '1px dashed rgba(9,9,11,0.35)' }} />
                  {/* Rule of thirds */}
                  <div style={{ position: 'absolute', left: '33.333%', top: 0, bottom: 0, borderLeft: '1px dotted rgba(113,113,122,0.28)' }} />
                  <div style={{ position: 'absolute', left: '66.666%', top: 0, bottom: 0, borderLeft: '1px dotted rgba(113,113,122,0.28)' }} />
                  <div style={{ position: 'absolute', top: '33.333%', left: 0, right: 0, borderTop: '1px dotted rgba(113,113,122,0.28)' }} />
                  <div style={{ position: 'absolute', top: '66.666%', left: 0, right: 0, borderTop: '1px dotted rgba(113,113,122,0.28)' }} />
                </>
              )}
            </div>

            {/* Widget content layer — overflow: visible so scaled parts are NEVER cut off */}
            <div
              style={{
                position: 'absolute',
                left: padX * viewScale,
                top: padY * viewScale,
                width: cw,
                height: ch,
                transform: `scale(${viewScale})`,
                transformOrigin: 'top left',
                zIndex: 2,
                overflow: 'visible',
              }}
            >
              {WIDGET_META.map((m) => {
                const wItem = draft[m.key];
                if (!wItem.visible) return null;
                return (
                  <div
                    key={m.key}
                    style={{
                      position: 'absolute',
                      left: wItem.x,
                      top: wItem.y,
                      width: wItem.w,
                      height: wItem.h,
                      zIndex: wItem.z,
                      transform: `scale(${wItem.scale})`,
                      transformOrigin: 'top left',
                      userSelect: 'none',
                      touchAction: 'none',
                    }}
                  >
                    {m.key === 'alerts' && (
                      <div
                        style={{
                          position: 'absolute',
                          inset: 16,
                          border: '1.5px dashed rgba(9,9,11,0.32)',
                          borderRadius: 16,
                          background: 'rgba(255,255,255,0.22)',
                          display: 'flex',
                          alignItems: 'center',
                          justifyContent: 'center',
                          fontSize: 22,
                          fontWeight: 700,
                          color: bg === 'dark' ? 'rgba(255,255,255,0.7)' : 'rgba(9,9,11,0.58)',
                          textAlign: 'center',
                          padding: 12,
                          pointerEvents: 'none',
                        }}
                      >
                        {lang === 'en' ? 'Live Alerts Slot\n(pops up on live events)' : 'Area Live Alerts\n(muncul saat event masuk)'}
                      </div>
                    )}
                    <iframe
                      title={m.labelEn}
                      src={`${API_BASE}${m.path}`}
                      style={{
                        width: '100%',
                        height: '100%',
                        border: 0,
                        background: 'transparent',
                        pointerEvents: 'none',
                      }}
                    />
                  </div>
                );
              })}
            </div>

            {/* Crisp screen-space hit/outline/handle layer (NEVER distorted or clipped by widget scale) */}
            <div style={{ position: 'absolute', inset: 0, zIndex: 100, pointerEvents: 'none' }}>
              {WIDGET_META.map((m) => {
                const wItem = draft[m.key];
                if (!wItem.visible) return null;
                const isSel = selected === m.key;
                const left = (padX + wItem.x) * viewScale;
                const top = (padY + wItem.y) * viewScale;
                const width = wItem.w * wItem.scale * viewScale;
                const height = wItem.h * wItem.scale * viewScale;
                return (
                  <div
                    key={m.key}
                    onPointerDown={(e) => startDrag(e, m.key, 'move')}
                    style={{
                      position: 'absolute',
                      left,
                      top,
                      width,
                      height,
                      cursor: dragging && isSel ? 'grabbing' : 'grab',
                      pointerEvents: 'auto',
                      border: isSel ? '2px solid #09090b' : '1px dashed rgba(113,113,122,0.55)',
                      boxShadow: isSel ? '0 0 0 1px rgba(255,255,255,0.85)' : undefined,
                      borderRadius: 6,
                      background: isSel ? 'rgba(9,9,11,0.03)' : 'transparent',
                      touchAction: 'none',
                    }}
                  >
                    <span
                      style={{
                        position: 'absolute',
                        top: isSel && flipBadgeInside ? 4 : -22,
                        left: 0,
                        fontSize: 10.5,
                        fontWeight: 700,
                        fontFamily: 'var(--font-mono)',
                        padding: '1px 6px',
                        borderRadius: 4,
                        background: isSel ? '#09090b' : 'rgba(9,9,11,0.68)',
                        color: '#fff',
                        whiteSpace: 'nowrap',
                        pointerEvents: 'none',
                      }}
                    >
                      {lang === 'en' ? m.labelEn : m.labelId}
                      {isSel ? ` · ${Math.round(wItem.x)},${Math.round(wItem.y)} · ${Math.round(wItem.w * wItem.scale)}×${Math.round(wItem.h * wItem.scale)} (${wItem.scale.toFixed(2)}×)` : ''}
                    </span>
                  </div>
                );
              })}

              {/* Selected widget 4-corner scale handles + 2 side box-resize handles */}
              {draft[selected].visible && (
                <div style={{ position: 'absolute', left: selLeft, top: selTop, width: selBoxW, height: selBoxH, pointerEvents: 'none' }}>
                  {(
                    [
                      ['scale-nw', { left: -6, top: -6, cursor: 'nwse-resize' }],
                      ['scale-ne', { right: -6, top: -6, cursor: 'nesw-resize' }],
                      ['scale-sw', { left: -6, bottom: -6, cursor: 'nesw-resize' }],
                      ['scale-se', { right: -6, bottom: -6, cursor: 'nwse-resize' }],
                    ] as const
                  ).map(([mode, pos]) => (
                    <div
                      key={mode}
                      onPointerDown={(e) => startDrag(e, selected, mode)}
                      title={lang === 'en' ? 'Drag corner to scale proportionally' : 'Tarik sudut untuk scale proporsional'}
                      style={{
                        position: 'absolute',
                        width: 12,
                        height: 12,
                        borderRadius: 3,
                        background: '#09090b',
                        border: '2px solid #ffffff',
                        boxShadow: '0 1px 4px rgba(0,0,0,0.35)',
                        pointerEvents: 'auto',
                        touchAction: 'none',
                        ...pos,
                      }}
                    />
                  ))}
                  {/* Right box-width handle */}
                  <div
                    onPointerDown={(e) => startDrag(e, selected, 'resize-e')}
                    title={lang === 'en' ? 'Drag to resize container width (W)' : 'Tarik untuk ubah lebar kotak (W)'}
                    style={{
                      position: 'absolute',
                      right: -5,
                      top: '50%',
                      transform: 'translateY(-50%)',
                      width: 8,
                      height: 28,
                      borderRadius: 99,
                      background: '#ffffff',
                      border: '2px solid #09090b',
                      cursor: 'ew-resize',
                      pointerEvents: 'auto',
                      touchAction: 'none',
                    }}
                  />
                  {/* Bottom box-height handle */}
                  <div
                    onPointerDown={(e) => startDrag(e, selected, 'resize-s')}
                    title={lang === 'en' ? 'Drag to resize container height (H)' : 'Tarik untuk ubah tinggi kotak (H)'}
                    style={{
                      position: 'absolute',
                      bottom: -5,
                      left: '50%',
                      transform: 'translateX(-50%)',
                      width: 28,
                      height: 8,
                      borderRadius: 99,
                      background: '#ffffff',
                      border: '2px solid #09090b',
                      cursor: 'ns-resize',
                      pointerEvents: 'auto',
                      touchAction: 'none',
                    }}
                  />
                </div>
              )}
            </div>
          </div>
        </div>
        {isOverflowing && (
          <div className="hint" style={{ marginTop: 8, color: '#b45309', display: 'flex', alignItems: 'center', justifyContent: 'space-between', gap: 10 }}>
            <span>
              {lang === 'en'
                ? 'Selected widget extends outside the OBS frame (dimmed area). Click "Fit Inside Frame" to pull it back.'
                : 'Sebagian widget berada di luar area OBS (area luar redup). Klik "Muat ke Dalam Canvas" untuk memasukkan kembali.'}
            </span>
            <button className="btn btn-sm" onClick={() => fitWidgetInside(selected)}>
              {lang === 'en' ? 'Fit Inside Frame' : 'Muat ke Dalam Canvas'}
            </button>
          </div>
        )}
      </div>

      <div className="grid-split">
        <div className="card stack">
          <div className="card-title" style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
            <span>{t(lang, 'canvas_selected')}: {lang === 'en' ? selMeta.labelEn : selMeta.labelId}</span>
            <span className="pill-mono" style={{ fontSize: 11.5, color: 'var(--text-muted)' }}>
              {lang === 'en' ? 'Rendered' : 'Tampil'}: {selRW} × {selRH} px
            </span>
          </div>
          <div className="tabs" style={{ marginBottom: 4 }}>
            {WIDGET_META.map((m) => (
              <button
                key={m.key}
                className={`tab-btn ${selected === m.key ? 'active' : ''}`}
                onClick={() => setSelected(m.key)}
              >
                {lang === 'en' ? m.labelEn : m.labelId}
              </button>
            ))}
          </div>

          <div className="switch-row">
            <span className="label">{t(lang, 'canvas_visible')}</span>
            <label className="switch">
              <input
                type="checkbox"
                checked={item.visible}
                onChange={(e) => patchItem(selected, { visible: e.target.checked })}
              />
              <span className="switch-track" />
            </label>
          </div>
          <div className="switch-row">
            <span className="label">{lang === 'en' ? 'Lock dragging inside canvas frame' : 'Kunci posisi agar tidak keluar frame OBS'}</span>
            <label className="switch">
              <input
                type="checkbox"
                checked={keepInside}
                onChange={(e) => setKeepInside(e.target.checked)}
              />
              <span className="switch-track" />
            </label>
          </div>

          <div className="field-row">
            <div className="field">
              <label className="label">X (px)</label>
              <input className="input input-mono" type="number" value={Math.round(item.x)} onChange={(e) => patchItem(selected, { x: Number(e.target.value) || 0 })} />
            </div>
            <div className="field">
              <label className="label">Y (px)</label>
              <input className="input input-mono" type="number" value={Math.round(item.y)} onChange={(e) => patchItem(selected, { y: Number(e.target.value) || 0 })} />
            </div>
          </div>

          <div className="field-row">
            <div className="field">
              <label className="label">{lang === 'en' ? 'Box W (px)' : 'Lebar Kotak W (px)'}</label>
              <input className="input input-mono" type="number" min={120} max={Math.max(cw, ch)} value={Math.round(item.w)} onChange={(e) => patchItem(selected, { w: Math.max(120, Number(e.target.value) || 200) })} />
            </div>
            <div className="field">
              <label className="label">{lang === 'en' ? 'Box H (px)' : 'Tinggi Kotak H (px)'}</label>
              <input className="input input-mono" type="number" min={80} max={Math.max(cw, ch)} value={Math.round(item.h)} onChange={(e) => patchItem(selected, { h: Math.max(80, Number(e.target.value) || 160) })} />
            </div>
          </div>

          <div className="field-row">
            <div className="field">
              <label className="label" style={{ display: 'flex', justifyContent: 'space-between' }}>
                <span>{t(lang, 'canvas_scale')}</span>
                <span className="pill-mono">{item.scale.toFixed(2)}×</span>
              </label>
              <div style={{ display: 'flex', gap: 8, alignItems: 'center' }}>
                <input className="range" style={{ flex: 1 }} type="range" min={0.3} max={2.5} step={0.01} value={item.scale} onChange={(e) => patchItem(selected, { scale: Number(e.target.value) })} />
                <input
                  className="input input-mono"
                  type="number"
                  min={0.3}
                  max={2.5}
                  step={0.05}
                  style={{ width: 68 }}
                  value={item.scale}
                  onChange={(e) => patchItem(selected, { scale: Math.max(0.3, Math.min(2.5, Number(e.target.value) || 1)) })}
                />
                <button className="btn btn-sm" onClick={() => patchItem(selected, { scale: 1 })}>1× </button>
              </div>
            </div>
            <div className="field" style={{ maxWidth: 110 }}>
              <label className="label">{t(lang, 'canvas_layer')}</label>
              <input className="input input-mono" type="number" min={0} max={50} value={item.z} onChange={(e) => patchItem(selected, { z: Number(e.target.value) || 1 })} />
            </div>
          </div>
        </div>

        <div className="card stack">
          <div className="card-title">{lang === 'en' ? 'Quick Position & Alignment' : 'Posisi & Perataan Cepat'}</div>
          <div className="btn-row">
            <button className="btn btn-sm" onClick={() => patchItem(selected, { x: 24, y: 24 })}>
              {lang === 'en' ? 'Top Left' : 'Kiri Atas'}
            </button>
            <button className="btn btn-sm" onClick={() => patchItem(selected, { x: Math.max(0, Math.round(cw - selRW - 24)), y: 24 })}>
              {lang === 'en' ? 'Top Right' : 'Kanan Atas'}
            </button>
            <button className="btn btn-sm" onClick={() => patchItem(selected, { x: Math.round((cw - selRW) / 2) })}>
              {lang === 'en' ? 'Center H' : 'Tengah H'}
            </button>
            <button className="btn btn-sm" onClick={() => patchItem(selected, { y: Math.round((ch - selRH) / 2) })}>
              {lang === 'en' ? 'Center V' : 'Tengah V'}
            </button>
            <button className="btn btn-sm" onClick={() => patchItem(selected, { x: Math.round((cw - selRW) / 2), y: Math.round((ch - selRH) / 2) })}>
              {lang === 'en' ? 'Center' : 'Tengah'}
            </button>
            <button className="btn btn-sm" onClick={() => patchItem(selected, { x: 24, y: Math.max(0, Math.round(ch - selRH - 24)) })}>
              {lang === 'en' ? 'Bottom Left' : 'Kiri Bawah'}
            </button>
            <button className="btn btn-sm" onClick={() => patchItem(selected, { x: Math.max(0, Math.round(cw - selRW - 24)), y: Math.max(0, Math.round(ch - selRH - 24)) })}>
              {lang === 'en' ? 'Bottom Right' : 'Kanan Bawah'}
            </button>
            <button className="btn btn-sm" onClick={() => fitWidgetInside(selected)}>
              {lang === 'en' ? 'Fit Inside Frame' : 'Muat ke Canvas'}
            </button>
          </div>
          <div className="url-row">
            <span className="url-label">{t(lang, 'url_all')}</span>
            <span className="url-code">{overlayBaseUrl(config.server_port)}/overlay/all</span>
          </div>
          <div className="hint">
            {lang === 'en'
              ? `Output resolution: ${cw} × ${ch} px (${activeRatio}). Set OBS / TikTok Live Studio Browser Source to Width: ${cw}, Height: ${ch}. Use Arrow keys to nudge 1px (Shift+Arrow for 10px).`
              : `Resolusi output: ${cw} × ${ch} px (${activeRatio}). Di OBS / TikTok Live Studio, atur ukuran Browser Source menjadi Lebar: ${cw}, Tinggi: ${ch}. Gunakan tombol panah keyboard untuk geser presisi 1px (Shift+Panah = 10px).`}
          </div>
        </div>
      </div>
    </div>
  );
}
