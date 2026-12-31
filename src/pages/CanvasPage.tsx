import { useCallback, useEffect, useRef, useState } from 'react';
import { API_BASE, overlayBaseUrl } from '../api';
import { t } from '../i18n';
import type { AppConfig, CanvasConfig, CanvasItem, CanvasProfile, Language } from '../types';

interface Props {
  lang: Language;
  config: AppConfig;
  onSaveConfig: (next: AppConfig) => Promise<void>;
  notify: (msg: string) => void;
}

type WidgetKey =
  | 'likes'
  | 'alerts'
  | 'valorant'
  | 'mlbb'
  | 'avatar'
  | 'music'
  | 'gifters'
  | 'goals';
type NormalizedCanvas = Omit<
  CanvasConfig,
  'gifters' | 'goals' | 'goal_followers' | 'goal_shares' | 'goal_subscribers' | 'goal_coins' | 'goal_viewers'
> & {
  gifters: CanvasItem;
  goals: CanvasItem;
};
type HandleMode = 'move' | 'scale-nw' | 'scale-ne' | 'scale-sw' | 'scale-se' | 'resize-e' | 'resize-s';

const GOAL_ITEMS_META: Array<{
  key: 'followers' | 'shares' | 'subscribers' | 'coins' | 'viewers';
  labelId: string;
  labelEn: string;
}> = [
  { key: 'followers', labelId: 'New Followers', labelEn: 'New Followers' },
  { key: 'shares', labelId: 'Shares', labelEn: 'Shares' },
  { key: 'subscribers', labelId: 'New Subscribers', labelEn: 'New Subscribers' },
  { key: 'coins', labelId: 'Coins', labelEn: 'Coins' },
  { key: 'viewers', labelId: 'Viewer Count', labelEn: 'Viewer Count' },
];

const WIDGET_META: Array<{ key: WidgetKey; labelId: string; labelEn: string; path: string }> = [
  { key: 'likes', labelId: 'Like Counter', labelEn: 'Like Counter', path: '/overlay/likes?anchor=top&tight=1' },
  { key: 'alerts', labelId: 'Live Alerts', labelEn: 'Live Alerts', path: '/overlay/alerts?muted=1&tight=1' },
  { key: 'valorant', labelId: 'Valorant Rank', labelEn: 'Valorant Rank', path: '/overlay/valorant?tight=1' },
  { key: 'mlbb', labelId: 'MLBB Rank', labelEn: 'MLBB Rank', path: '/overlay/mlbb?tight=1' },
  { key: 'avatar', labelId: 'Reactive Avatar', labelEn: 'Reactive Avatar', path: '/overlay/avatar?tight=1' },
  { key: 'music', labelId: 'Musik & Request', labelEn: 'Music & Request', path: '/overlay/music?tight=1' },
  { key: 'gifters', labelId: 'Record Gifter', labelEn: 'Gifter Records', path: '/overlay/gifters?tight=1' },
  { key: 'goals', labelId: 'Goals', labelEn: 'Goals', path: '/overlay/goals?tight=1' },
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

function defaultLandscape(width = 1920, height = 1080): NormalizedCanvas {
  const sx = width / 1920;
  const sy = height / 1080;
  const sc = Math.min(sx, sy);
  return {
    orientation: 'landscape',
    width,
    height,
    likes: { visible: true, x: Math.round(32 * sx), y: Math.round(32 * sy), w: 440, h: 175, scale: Number(sc.toFixed(2)), z: 2 },
    alerts: { visible: true, x: Math.round(width - 520 * sc - 32 * sx), y: Math.round(32 * sy), w: 520, h: 112, scale: Number(sc.toFixed(2)), z: 4 },
    valorant: { visible: true, x: Math.round(32 * sx), y: Math.round(height - 132 * sc - 32 * sy), w: 440, h: 132, scale: Number(sc.toFixed(2)), z: 2 },
    mlbb: { visible: false, x: Math.round(32 * sx), y: Math.round(height - 284 * sc - 32 * sy), w: 440, h: 132, scale: Number(sc.toFixed(2)), z: 2 },
    avatar: { visible: true, x: Math.round(width - 280 * sc - 32 * sx), y: Math.round(height - 280 * sc - 32 * sy), w: 280, h: 280, scale: Number(sc.toFixed(2)), z: 3 },
    music: { visible: false, x: Math.round(496 * sx), y: Math.round(height - 248 * sc - 32 * sy), w: 440, h: 248, scale: Number(sc.toFixed(2)), z: 2 },
    gifters: { visible: false, x: Math.round(width - 420 * sc - 32 * sx), y: Math.round(180 * sy), w: 420, h: 260, scale: Number(sc.toFixed(2)), z: 2 },
    goals: { visible: false, x: Math.round(500 * sx), y: Math.round(32 * sy), w: 440, h: 86, scale: Number(sc.toFixed(2)), z: 2 },
  };
}

function defaultPortrait(width = 1080, height = 1920): NormalizedCanvas {
  const sx = width / 1080;
  const sy = height / 1920;
  const sc = Math.min(sx, sy);
  return {
    orientation: 'portrait',
    width,
    height,
    alerts: { visible: true, x: Math.round((width - 780 * sc) / 2), y: Math.round(60 * sy), w: 780, h: 120, scale: Number(sc.toFixed(2)), z: 4 },
    likes: { visible: true, x: Math.round((width - 560 * sc) / 2), y: Math.round(240 * sy), w: 560, h: 185, scale: Number(sc.toFixed(2)), z: 2 },
    valorant: { visible: true, x: Math.round((width - 560 * sc) / 2), y: Math.round(1180 * sy), w: 560, h: 138, scale: Number(sc.toFixed(2)), z: 2 },
    mlbb: { visible: false, x: Math.round((width - 560 * sc) / 2), y: Math.round(1330 * sy), w: 560, h: 138, scale: Number(sc.toFixed(2)), z: 2 },
    avatar: { visible: true, x: Math.round((width - 360 * sc) / 2), y: Math.round(1500 * sy), w: 360, h: 360, scale: Number(sc.toFixed(2)), z: 3 },
    music: { visible: false, x: Math.round((width - 560 * sc) / 2), y: Math.round(880 * sy), w: 560, h: 248, scale: Number(sc.toFixed(2)), z: 2 },
    gifters: { visible: false, x: Math.round((width - 560 * sc) / 2), y: Math.round(520 * sy), w: 560, h: 260, scale: Number(sc.toFixed(2)), z: 2 },
    goals: { visible: false, x: Math.round((width - 560 * sc) / 2), y: Math.round(440 * sy), w: 560, h: 86, scale: Number(sc.toFixed(2)), z: 2 },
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

function normalizeCanvas(c: CanvasConfig, musicLayout?: string): NormalizedCanvas {
  const portrait = c.orientation === 'portrait';
  const width = c.width && c.width > 0 ? c.width : portrait ? 720 : 1280;
  const height = c.height && c.height > 0 ? c.height : portrait ? 1280 : 720;
  const mlbb = c.mlbb || { visible: false, x: 32, y: 764, w: 440, h: 132, scale: 1, z: 2 };
  const rawMusic = c.music || { visible: false, x: 496, y: 800, w: 440, h: 248, scale: 1, z: 2 };
  const music =
    musicLayout === 'compact'
      ? { ...rawMusic, w: Math.min(rawMusic.w, 340), h: Math.min(rawMusic.h, 96) }
      : musicLayout === 'pill'
      ? { ...rawMusic, w: Math.min(rawMusic.w, 300), h: Math.min(rawMusic.h, 52) }
      : rawMusic;
  const gifters = c.gifters || { visible: false, x: Math.max(32, width - 452), y: 180, w: 420, h: 260, scale: 1, z: 2 };
  const goals = c.goals || { visible: false, x: 500, y: 32, w: 440, h: 86, scale: 1, z: 2 };
  return { ...c, width, height, mlbb, music, gifters, goals };
}

function normRot(val?: number): number {
  if (typeof val !== 'number' || !Number.isFinite(val)) return 0;
  const m = ((val % 360) + 360) % 360;
  return Math.round(m);
}

function fmtTransformTag(it: CanvasItem): string {
  const parts: string[] = [];
  if (it.flip_x) parts.push('↔');
  if (it.flip_y) parts.push('↕');
  const r = normRot(it.rotation);
  if (r !== 0) parts.push(`${r}°`);
  return parts.length ? ` · ${parts.join(' ')}` : '';
}

function roundSnap(val: number, step: number): number {
  return step <= 1 ? Math.round(val) : Math.round(val / step) * step;
}

interface SmartGuide {
  axis: 'x' | 'y';
  pos: number;
  kind: 'center' | 'canvas' | 'widget';
  label?: string;
}

export function CanvasPage({ lang, config, onSaveConfig, notify }: Props) {
  const [draft, setDraft] = useState<NormalizedCanvas>(() => normalizeCanvas(config.canvas, config.music?.layout));
  const [selected, setSelected] = useState<WidgetKey>('likes');
  const [bg, setBg] = useState<'checker' | 'dark' | 'light'>('checker');
  const [zoomMode, setZoomMode] = useState<'fit' | number>('fit');
  const [snap, setSnap] = useState<number>(4);
  const [magnet, setMagnet] = useState(true);
  const [showGuides, setShowGuides] = useState(true);
  const [keepInside, setKeepInside] = useState(false);
  const [saving, setSaving] = useState(false);
  const [dragging, setDragging] = useState(false);
  const [activeGuides, setActiveGuides] = useState<SmartGuide[]>([]);
  const [ctxMenu, setCtxMenu] = useState<{ key: WidgetKey; x: number; y: number } | null>(null);
  const containerRef = useRef<HTMLDivElement>(null);
  const [fitScale, setFitScale] = useState(0.5);

  useEffect(() => {
    if (!ctxMenu) return;
    const close = () => setCtxMenu(null);
    const onKey = (ev: KeyboardEvent) => {
      if (ev.key === 'Escape') setCtxMenu(null);
    };
    window.addEventListener('pointerdown', close);
    window.addEventListener('scroll', close, true);
    window.addEventListener('keydown', onKey);
    return () => {
      window.removeEventListener('pointerdown', close);
      window.removeEventListener('scroll', close, true);
      window.removeEventListener('keydown', onKey);
    };
  }, [ctxMenu]);

  const cw = Math.max(320, Math.min(3840, draft.width || (draft.orientation === 'portrait' ? 1080 : 1920)));
  const ch = Math.max(320, Math.min(3840, draft.height || (draft.orientation === 'portrait' ? 1920 : 1080)));
  const [profiles, setProfiles] = useState<CanvasProfile[]>(() => config.canvas_profiles || []);
  const [activeProfileId, setActiveProfileId] = useState<string>('');
  const [profileName, setProfileName] = useState<string>('');
  const [wInput, setWInput] = useState<string>(() => String(cw));
  const [hInput, setHInput] = useState<string>(() => String(ch));

  useEffect(() => {
    setWInput(String(cw));
    setHInput(String(ch));
  }, [cw, ch]);

  useEffect(() => {
    if (Array.isArray(config.canvas_profiles)) {
      setProfiles(config.canvas_profiles);
    }
  }, [config.canvas_profiles]);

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

  // Auto-hug box height for content-driven overlays (likes, valorant) so borders stay flush
  // and Top Likers stretches strictly downward from the pinned top edge.
  useEffect(() => {
    const onMessage = (ev: MessageEvent) => {
      const d = ev.data as { source?: string; widget?: string; w?: number; h?: number; layout?: string } | null;
      if (!d || d.source !== 'forminge-overlay') return;
      if ((d.widget === 'likes' || d.widget === 'valorant' || d.widget === 'mlbb' || d.widget === 'music' || d.widget === 'gifters' || d.widget === 'goals') && typeof d.h === 'number' && d.h > 0) {
        const nextH = Math.max(40, Math.min(2000, Math.ceil(d.h)));
        const wKey = d.widget;
        setDraft((prev) => {
          const cur = prev[wKey];
          let nextW = cur.w;
          if (
            wKey === 'music' &&
            typeof d.w === 'number' &&
            d.w > 0 &&
            (d.layout === 'compact' || d.layout === 'pill')
          ) {
            nextW = Math.max(140, Math.min(360, Math.ceil(d.w)));
          }
          if (Math.abs(cur.h - nextH) < 1 && Math.abs(cur.w - nextW) < 1) return prev;
          return { ...prev, [wKey]: { ...cur, w: nextW, h: nextH } };
        });
      }
    };
    window.addEventListener('message', onMessage);
    return () => window.removeEventListener('message', onMessage);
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
    if (e.button !== 0) return;
    e.preventDefault();
    e.stopPropagation();
    setCtxMenu(null);
    setSelected(key);
    setDragging(true);
    const startX = e.clientX;
    const startY = e.clientY;
    const initial = draft[key];
    const initRW = initial.w * initial.scale;
    const initRH = initial.h * initial.scale;
    const threshold = Math.max(10, Math.round(12 / Math.max(0.15, viewScale)));

    // Build magnetic snap candidates from canvas bounds, center, thirds, safe margins, and other visible widgets.
    const xTargets: Array<{ pos: number; kind: SmartGuide['kind']; label?: string }> = [
      { pos: 0, kind: 'canvas', label: '0' },
      { pos: cw / 2, kind: 'center', label: lang === 'en' ? 'CENTER' : 'TENGAH' },
      { pos: cw, kind: 'canvas', label: String(cw) },
      { pos: Math.round(cw / 3), kind: 'canvas' },
      { pos: Math.round((cw * 2) / 3), kind: 'canvas' },
      { pos: 32, kind: 'canvas', label: '32' },
      { pos: cw - 32, kind: 'canvas', label: String(cw - 32) },
    ];
    const yTargets: Array<{ pos: number; kind: SmartGuide['kind']; label?: string }> = [
      { pos: 0, kind: 'canvas', label: '0' },
      { pos: ch / 2, kind: 'center', label: lang === 'en' ? 'CENTER' : 'TENGAH' },
      { pos: ch, kind: 'canvas', label: String(ch) },
      { pos: Math.round(ch / 3), kind: 'canvas' },
      { pos: Math.round((ch * 2) / 3), kind: 'canvas' },
      { pos: 32, kind: 'canvas', label: '32' },
      { pos: ch - 32, kind: 'canvas', label: String(ch - 32) },
    ];
    for (const m of WIDGET_META) {
      if (m.key === key) continue;
      const other = draft[m.key];
      if (!other.visible) continue;
      const ow = other.w * other.scale;
      const oh = other.h * other.scale;
      xTargets.push({ pos: other.x, kind: 'widget' });
      xTargets.push({ pos: other.x + ow / 2, kind: 'widget' });
      xTargets.push({ pos: other.x + ow, kind: 'widget' });
      yTargets.push({ pos: other.y, kind: 'widget' });
      yTargets.push({ pos: other.y + oh / 2, kind: 'widget' });
      yTargets.push({ pos: other.y + oh, kind: 'widget' });
    }

    const onMove = (ev: PointerEvent) => {
      const dx = (ev.clientX - startX) / viewScale;
      const dy = (ev.clientY - startY) / viewScale;

      if (mode === 'move') {
        let nx = roundSnap(initial.x + dx, snap);
        let ny = roundSnap(initial.y + dy, snap);
        const guides: SmartGuide[] = [];

        if (magnet) {
          // Vertical alignment: test left, centerX, and right edges of moving widget.
          let bestDX = threshold + 1;
          let snapXVal: number | null = null;
          for (const edgeOffset of [0, initRW / 2, initRW]) {
            const curEdge = initial.x + dx + edgeOffset;
            for (const tgt of xTargets) {
              const dist = Math.abs(curEdge - tgt.pos);
              if (dist <= threshold && dist < bestDX) {
                bestDX = dist;
                snapXVal = Math.round(tgt.pos - edgeOffset);
              }
            }
          }
          if (snapXVal !== null) nx = snapXVal;

          // Horizontal alignment: test top, centerY, and bottom edges of moving widget.
          let bestDY = threshold + 1;
          let snapYVal: number | null = null;
          for (const edgeOffset of [0, initRH / 2, initRH]) {
            const curEdge = initial.y + dy + edgeOffset;
            for (const tgt of yTargets) {
              const dist = Math.abs(curEdge - tgt.pos);
              if (dist <= threshold && dist < bestDY) {
                bestDY = dist;
                snapYVal = Math.round(tgt.pos - edgeOffset);
              }
            }
          }
          if (snapYVal !== null) ny = snapYVal;
        }

        if (keepInside) {
          nx = Math.max(0, Math.min(Math.max(0, cw - initRW), nx));
          ny = Math.max(0, Math.min(Math.max(0, ch - initRH), ny));
        } else {
          nx = Math.max(-cw * 0.5, Math.min(cw, nx));
          ny = Math.max(-ch * 0.5, Math.min(ch, ny));
        }

        if (magnet) {
          const seenX = new Set<number>();
          for (const edgeOffset of [0, initRW / 2, initRW]) {
            const pos = nx + edgeOffset;
            for (const tgt of xTargets) {
              if (Math.abs(pos - tgt.pos) <= 1.25 && !seenX.has(Math.round(tgt.pos))) {
                seenX.add(Math.round(tgt.pos));
                guides.push({ axis: 'x', pos: tgt.pos, kind: tgt.kind, label: tgt.label });
              }
            }
          }
          const seenY = new Set<number>();
          for (const edgeOffset of [0, initRH / 2, initRH]) {
            const pos = ny + edgeOffset;
            for (const tgt of yTargets) {
              if (Math.abs(pos - tgt.pos) <= 1.25 && !seenY.has(Math.round(tgt.pos))) {
                seenY.add(Math.round(tgt.pos));
                guides.push({ axis: 'y', pos: tgt.pos, kind: tgt.kind, label: tgt.label });
              }
            }
          }
        }
        setActiveGuides(guides);
        patchItem(key, { x: nx, y: ny });
      } else if (mode === 'resize-e') {
        let rawW = roundSnap(initial.w + dx / initial.scale, snap);
        const guides: SmartGuide[] = [];
        if (magnet) {
          const curRight = initial.x + (initial.w + dx / initial.scale) * initial.scale;
          let best = threshold + 1;
          for (const tgt of xTargets) {
            const dist = Math.abs(curRight - tgt.pos);
            if (dist <= threshold && dist < best) {
              best = dist;
              rawW = Math.round((tgt.pos - initial.x) / initial.scale);
              guides.length = 0;
              guides.push({ axis: 'x', pos: tgt.pos, kind: tgt.kind, label: tgt.label });
            }
          }
        }
        const nw = Math.max(120, Math.min(Math.max(cw, ch), rawW));
        setActiveGuides(guides);
        patchItem(key, { w: nw });
      } else if (mode === 'resize-s') {
        let rawH = roundSnap(initial.h + dy / initial.scale, snap);
        const guides: SmartGuide[] = [];
        if (magnet) {
          const curBottom = initial.y + (initial.h + dy / initial.scale) * initial.scale;
          let best = threshold + 1;
          for (const tgt of yTargets) {
            const dist = Math.abs(curBottom - tgt.pos);
            if (dist <= threshold && dist < best) {
              best = dist;
              rawH = Math.round((tgt.pos - initial.y) / initial.scale);
              guides.length = 0;
              guides.push({ axis: 'y', pos: tgt.pos, kind: tgt.kind, label: tgt.label });
            }
          }
        }
        const nh = Math.max(40, Math.min(Math.max(cw, ch), rawH));
        setActiveGuides(guides);
        patchItem(key, { h: nh });
      } else {
        setActiveGuides([]);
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
      setActiveGuides([]);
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
    const scaleItem = (it: CanvasItem): CanvasItem => {
      const rawScale = Number((it.scale * sc).toFixed(2));
      const cleanScale = Math.abs(rawScale - 1) <= 0.02 ? 1 : rawScale;
      return {
        ...it,
        x: Math.round(it.x * sx),
        y: Math.round(it.y * sy),
        scale: Math.max(0.3, Math.min(2.5, cleanScale)),
      };
    };
    setDraft({
      orientation: ori,
      width: w,
      height: h,
      likes: scaleItem(draft.likes),
      alerts: scaleItem(draft.alerts),
      valorant: scaleItem(draft.valorant),
      mlbb: scaleItem(draft.mlbb),
      music: scaleItem(draft.music),
      gifters: scaleItem(draft.gifters),
      avatar: scaleItem(draft.avatar),
      goals: scaleItem(draft.goals),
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

  function commitResolutionInputs(nextWStr?: string, nextHStr?: string) {
    const rw = Math.round(Number(nextWStr ?? wInput));
    const rh = Math.round(Number(nextHStr ?? hInput));
    const safeW = Number.isFinite(rw) ? Math.max(320, Math.min(3840, rw)) : cw;
    const safeH = Number.isFinite(rh) ? Math.max(320, Math.min(3840, rh)) : ch;
    setWInput(String(safeW));
    setHInput(String(safeH));
    if (safeW !== cw || safeH !== ch) applyResolution(safeW, safeH);
  }

  async function persistProfiles(nextProfiles: CanvasProfile[], nextCanvas: NormalizedCanvas, toastMsg: string) {
    setSaving(true);
    try {
      setProfiles(nextProfiles);
      await onSaveConfig({ ...config, canvas: nextCanvas, canvas_profiles: nextProfiles });
      notify(toastMsg);
    } finally {
      setSaving(false);
    }
  }

  async function saveNewProfile() {
    const baseName = profileName.trim() || `Profile ${profiles.length + 1} (${cw}×${ch})`;
    const id = `prof-${Date.now()}`;
    const snapCanvas: NormalizedCanvas = { ...draft, width: cw, height: ch };
    const nextProfiles = [...profiles.slice(0, 23), { id, name: baseName.slice(0, 48), canvas: snapCanvas }];
    setActiveProfileId(id);
    setProfileName(baseName.slice(0, 48));
    await persistProfiles(
      nextProfiles,
      snapCanvas,
      lang === 'en' ? `Profile "${baseName}" saved!` : `Profile "${baseName}" tersimpan!`,
    );
  }

  async function updateActiveProfile() {
    if (!activeProfileId) {
      await saveNewProfile();
      return;
    }
    const target = profiles.find((p) => p.id === activeProfileId);
    if (!target) {
      await saveNewProfile();
      return;
    }
    const nextName = (profileName.trim() || target.name).slice(0, 48);
    const snapCanvas: NormalizedCanvas = { ...draft, width: cw, height: ch };
    const nextProfiles = profiles.map((p) => (p.id === activeProfileId ? { ...p, name: nextName, canvas: snapCanvas } : p));
    setProfileName(nextName);
    await persistProfiles(
      nextProfiles,
      snapCanvas,
      lang === 'en' ? `Profile "${nextName}" updated!` : `Profile "${nextName}" diperbarui!`,
    );
  }

  async function loadProfile(id: string) {
    setActiveProfileId(id);
    const found = profiles.find((p) => p.id === id);
    if (!found) {
      setProfileName('');
      return;
    }
    const loaded = normalizeCanvas(found.canvas, config.music?.layout);
    setDraft(loaded);
    setProfileName(found.name);
    await persistProfiles(
      profiles,
      loaded,
      lang === 'en' ? `Loaded profile "${found.name}"` : `Profile "${found.name}" dimuat!`,
    );
  }

  async function deleteActiveProfile() {
    if (!activeProfileId) return;
    const found = profiles.find((p) => p.id === activeProfileId);
    const nextProfiles = profiles.filter((p) => p.id !== activeProfileId);
    setActiveProfileId('');
    setProfileName('');
    await persistProfiles(
      nextProfiles,
      { ...draft, width: cw, height: ch },
      lang === 'en'
        ? `Deleted profile "${found?.name || ''}"`
        : `Profile "${found?.name || ''}" dihapus!`,
    );
  }

  async function save() {
    setSaving(true);
    try {
      await onSaveConfig({ ...config, canvas: { ...draft, width: cw, height: ch }, canvas_profiles: profiles });
      notify(t(lang, 'saved'));
    } finally {
      setSaving(false);
    }
  }

  async function copyAllUrl() {
    const url = `${overlayBaseUrl(config.server_port)}/overlay/all`;
    const msg = lang === 'en'
      ? `Copied! Set OBS / TikTok Studio size to ${cw}×${ch} px (full frame locked anti-crop)`
      : `Disalin! Set ukuran di OBS / TikTok Studio: ${cw}×${ch} px (frame dikunci anti-crop)`;
    try {
      await navigator.clipboard.writeText(url);
      notify(msg);
    } catch {
      notify(`${url} — ${cw}×${ch} px`);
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
                step={1}
                style={{ width: 78, height: 32, padding: '0 6px', fontSize: 12 }}
                value={wInput}
                onChange={(e) => {
                  const s = e.target.value;
                  setWInput(s);
                  const v = Math.round(Number(s));
                  if (Number.isFinite(v) && v >= 320 && v <= 3840) applyResolution(v, ch);
                }}
                onBlur={() => commitResolutionInputs()}
                onKeyDown={(e) => {
                  if (e.key === 'Enter') commitResolutionInputs();
                }}
              />
              <span style={{ fontSize: 12, color: 'var(--text-muted)' }}>×</span>
              <input
                aria-label="Canvas Height"
                className="input input-mono"
                type="number"
                min={320}
                max={3840}
                step={1}
                style={{ width: 78, height: 32, padding: '0 6px', fontSize: 12 }}
                value={hInput}
                onChange={(e) => {
                  const s = e.target.value;
                  setHInput(s);
                  const v = Math.round(Number(s));
                  if (Number.isFinite(v) && v >= 320 && v <= 3840) applyResolution(cw, v);
                }}
                onBlur={() => commitResolutionInputs()}
                onKeyDown={(e) => {
                  if (e.key === 'Enter') commitResolutionInputs();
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
              id="canvas-magnet-btn"
              className={`btn btn-sm ${magnet ? 'btn-primary' : ''}`}
              title={lang === 'en' ? 'Magnetic alignment guides while dragging' : 'Garis bantu magnet otomatis saat menggeser'}
              onClick={() => setMagnet((v) => !v)}
            >
              Magnet
            </button>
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

        {/* Saved Canvas Layout Profiles */}
        <div
          style={{
            display: 'flex',
            alignItems: 'center',
            flexWrap: 'wrap',
            gap: 6,
            padding: '7px 10px',
            marginBottom: 10,
            borderRadius: 10,
            background: 'var(--bg-subtle)',
            border: '1px solid var(--border-subtle)',
          }}
        >
          <span style={{ fontSize: 11.5, fontWeight: 700, color: 'var(--text-muted)', marginRight: 2 }}>
            {lang === 'en' ? 'Profiles:' : 'Profil Layout:'}
          </span>
          <select
            aria-label="Canvas Profile"
            className="select"
            style={{ width: 'auto', minWidth: 165, height: 30, padding: '0 8px', fontSize: 12 }}
            value={activeProfileId}
            onChange={(e) => void loadProfile(e.target.value)}
          >
            <option value="">{lang === 'en' ? '— Current (Unsaved) —' : '— Pilih / Muat Profil —'}</option>
            {profiles.map((p) => (
              <option key={p.id} value={p.id}>
                {p.name} ({p.canvas.width}×{p.canvas.height})
              </option>
            ))}
          </select>
          <input
            aria-label="Profile Name"
            className="input"
            style={{ width: 175, height: 30, padding: '0 8px', fontSize: 12 }}
            placeholder={lang === 'en' ? 'Profile name (e.g. Valorant)' : 'Nama profil (mis. Valorant)'}
            value={profileName}
            onChange={(e) => setProfileName(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === 'Enter') void (activeProfileId ? updateActiveProfile() : saveNewProfile());
            }}
          />
          <button className="btn btn-sm btn-primary" disabled={saving} onClick={() => void saveNewProfile()}>
            {lang === 'en' ? '+ Save New' : '+ Simpan Baru'}
          </button>
          {activeProfileId && (
            <>
              <button className="btn btn-sm" disabled={saving} onClick={() => void updateActiveProfile()}>
                {lang === 'en' ? 'Update' : 'Perbarui'}
              </button>
              <button className="btn btn-sm btn-danger" disabled={saving} onClick={() => void deleteActiveProfile()}>
                {lang === 'en' ? 'Delete' : 'Hapus'}
              </button>
            </>
          )}
          <span style={{ marginLeft: 'auto', fontSize: 11, color: 'var(--text-muted)' }}>
            {lang === 'en' ? 'Tip: Right-click any widget for Flip / Rotate' : 'Tip: Klik kanan widget untuk Flip / Rotate'}
          </span>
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
                  bottom: -26,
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
                const fx = wItem.flip_x ? -1 : 1;
                const fy = wItem.flip_y ? -1 : 1;
                const rot = normRot(wItem.rotation);
                const cx = wItem.w / 2;
                const cy = wItem.h / 2;
                const tf =
                  fx === 1 && fy === 1 && rot === 0
                    ? `scale(${wItem.scale})`
                    : `scale(${wItem.scale}) translate(${cx}px, ${cy}px) rotate(${rot}deg) scale(${fx}, ${fy}) translate(${-cx}px, ${-cy}px)`;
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
                      transform: tf,
                      transformOrigin: 'top left',
                      userSelect: 'none',
                      touchAction: 'none',
                    }}
                  >
                    {m.key === 'alerts' && (
                      <div
                        style={{
                          position: 'absolute',
                          inset: 0,
                          border: '1.5px dashed rgba(9,9,11,0.34)',
                          borderRadius: 16,
                          background: 'rgba(255,255,255,0.26)',
                          display: 'flex',
                          alignItems: 'center',
                          justifyContent: 'center',
                          fontSize: 22,
                          fontWeight: 700,
                          color: bg === 'dark' ? 'rgba(255,255,255,0.75)' : 'rgba(9,9,11,0.6)',
                          textAlign: 'center',
                          padding: 8,
                          pointerEvents: 'none',
                        }}
                      >
                        {lang === 'en' ? 'Live Alerts Area' : 'Area Live Alerts'}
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
                    onContextMenu={(e) => {
                      e.preventDefault();
                      e.stopPropagation();
                      setSelected(m.key);
                      setCtxMenu({ key: m.key, x: e.clientX, y: e.clientY });
                    }}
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
                      {isSel ? ` · ${Math.round(wItem.x)},${Math.round(wItem.y)} · ${Math.round(wItem.w * wItem.scale)}×${Math.round(wItem.h * wItem.scale)} (${wItem.scale.toFixed(2)}×)${fmtTransformTag(wItem)}` : fmtTransformTag(wItem)}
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

              {/* Active smart magnetic snap guide lines (Figma/Canva style) */}
              {activeGuides.map((g, idx) => {
                const color = g.kind === 'widget' ? '#0284c7' : '#e11d48';
                const screenX = (padX + g.pos) * viewScale;
                const screenY = (padY + g.pos) * viewScale;
                const badgeText = g.label ? `${g.label}${g.kind === 'center' ? ` (${Math.round(g.pos)})` : ''}` : `${Math.round(g.pos)}`;
                if (g.axis === 'x') {
                  return (
                    <div
                      key={`gx-${idx}-${g.pos}`}
                      style={{
                        position: 'absolute',
                        left: screenX,
                        top: 0,
                        bottom: 0,
                        width: 0,
                        borderLeft: `${g.kind === 'center' ? 2 : 1.5}px ${g.kind === 'widget' ? 'dashed' : 'solid'} ${color}`,
                        pointerEvents: 'none',
                        zIndex: 120,
                      }}
                    >
                      <span
                        style={{
                          position: 'absolute',
                          top: 6,
                          left: 5,
                          fontSize: 10,
                          fontWeight: 800,
                          fontFamily: 'var(--font-mono)',
                          color: '#ffffff',
                          background: color,
                          padding: '1px 5px',
                          borderRadius: 4,
                          whiteSpace: 'nowrap',
                        }}
                      >
                        {badgeText}
                      </span>
                    </div>
                  );
                }
                return (
                  <div
                    key={`gy-${idx}-${g.pos}`}
                    style={{
                      position: 'absolute',
                      top: screenY,
                      left: 0,
                      right: 0,
                      height: 0,
                      borderTop: `${g.kind === 'center' ? 2 : 1.5}px ${g.kind === 'widget' ? 'dashed' : 'solid'} ${color}`,
                      pointerEvents: 'none',
                      zIndex: 120,
                    }}
                  >
                    <span
                      style={{
                        position: 'absolute',
                        left: 6,
                        top: 4,
                        fontSize: 10,
                        fontWeight: 800,
                        fontFamily: 'var(--font-mono)',
                        color: '#ffffff',
                        background: color,
                        padding: '1px 5px',
                        borderRadius: 4,
                        whiteSpace: 'nowrap',
                      }}
                    >
                      {badgeText}
                    </span>
                  </div>
                );
              })}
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
          {selected === 'goals' && (
            <div
              className="stack"
              style={{
                gap: 6,
                padding: '10px 12px',
                borderRadius: 10,
                background: 'var(--bg-input)',
                border: '1px solid var(--border-color)',
              }}
            >
              <div className="label" style={{ fontSize: 11.5, color: 'var(--ink)' }}>
                {lang === 'en' ? 'Goals Included in Overlay (ON/OFF)' : 'Pilih Goal yang Ditampilkan (ON/OFF)'}
              </div>
              <div style={{ display: 'flex', flexWrap: 'wrap', gap: '8px 14px' }}>
                {GOAL_ITEMS_META.map((gm) => {
                  const cur = config.goals?.[gm.key];
                  const isOn = cur ? cur.enabled !== false : true;
                  return (
                    <label
                      key={gm.key}
                      style={{
                        display: 'inline-flex',
                        alignItems: 'center',
                        gap: 6,
                        cursor: 'pointer',
                        fontSize: 12,
                        fontWeight: 600,
                        color: isOn ? 'var(--ink)' : 'var(--text-muted)',
                      }}
                    >
                      <span className="switch">
                        <input
                          type="checkbox"
                          checked={isOn}
                          onChange={async (e) => {
                            const checked = e.target.checked;
                            const fallback = {
                              enabled: true,
                              title: gm.labelEn.toUpperCase(),
                              target: 100,
                              unit: gm.labelEn,
                              accent_color: '#0ea5e9',
                              use_theme_color: false,
                              show_percent: true,
                              bar_height: 26,
                            };
                            const nextGoals = {
                              ...(config.goals || {
                                likes: fallback,
                                followers: fallback,
                                shares: fallback,
                                subscribers: fallback,
                                coins: fallback,
                                viewers: fallback,
                              }),
                              [gm.key]: { ...(cur || fallback), enabled: checked },
                            };
                            await onSaveConfig({ ...config, goals: nextGoals });
                            notify(`${lang === 'en' ? gm.labelEn : gm.labelId}: ${checked ? 'ON' : 'OFF'}`);
                          }}
                        />
                        <span className="switch-track" />
                      </span>
                      <span>{lang === 'en' ? gm.labelEn : gm.labelId}</span>
                    </label>
                  );
                })}
              </div>
              <div className="hint" style={{ fontSize: 11 }}>
                {lang === 'en'
                  ? 'Overlay height hugs the active goals automatically (zero empty area).'
                  : 'Tinggi kotak otomatis menyesuaikan goal yang aktif (tanpa area bolong).'}
              </div>
            </div>
          )}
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
              <input className="input input-mono" type="number" min={40} max={Math.max(cw, ch)} value={Math.round(item.h)} onChange={(e) => patchItem(selected, { h: Math.max(40, Number(e.target.value) || 86) })} />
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

          <div className="stack" style={{ gap: 6, paddingTop: 6, borderTop: '1px solid var(--border-subtle)' }}>
            <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
              <label className="label" style={{ margin: 0 }}>{lang === 'en' ? 'Flip & Rotate' : 'Flip & Rotasi'}</label>
              <span className="pill-mono" style={{ fontSize: 11, color: 'var(--text-muted)' }}>
                {item.flip_x ? '↔ ' : ''}{item.flip_y ? '↕ ' : ''}{normRot(item.rotation)}°
              </span>
            </div>
            <div className="btn-row" style={{ flexWrap: 'wrap', gap: 6 }}>
              <button
                className={`btn btn-sm ${item.flip_x ? 'btn-primary' : ''}`}
                onClick={() => patchItem(selected, { flip_x: !item.flip_x })}
              >
                ↔ {lang === 'en' ? 'Flip H' : 'Flip Horizontal'}
              </button>
              <button
                className={`btn btn-sm ${item.flip_y ? 'btn-primary' : ''}`}
                onClick={() => patchItem(selected, { flip_y: !item.flip_y })}
              >
                ↕ {lang === 'en' ? 'Flip V' : 'Flip Vertikal'}
              </button>
              <button className="btn btn-sm" onClick={() => patchItem(selected, { rotation: normRot((item.rotation ?? 0) - 90) })}>
                ↺ -90°
              </button>
              <button className="btn btn-sm" onClick={() => patchItem(selected, { rotation: normRot((item.rotation ?? 0) + 90) })}>
                ↻ +90°
              </button>
              <button className="btn btn-sm" onClick={() => patchItem(selected, { rotation: normRot((item.rotation ?? 0) + 180) })}>
                180°
              </button>
              <button className="btn btn-sm" onClick={() => patchItem(selected, { flip_x: false, flip_y: false, rotation: 0 })}>
                Reset
              </button>
            </div>
            <div style={{ display: 'flex', gap: 8, alignItems: 'center' }}>
              <input
                className="range"
                style={{ flex: 1 }}
                type="range"
                min={0}
                max={359}
                step={1}
                value={normRot(item.rotation)}
                onChange={(e) => patchItem(selected, { rotation: Number(e.target.value) })}
              />
              <input
                aria-label="Rotation degrees"
                className="input input-mono"
                type="number"
                min={0}
                max={359}
                step={1}
                style={{ width: 68 }}
                value={normRot(item.rotation)}
                onChange={(e) => patchItem(selected, { rotation: normRot(Number(e.target.value)) })}
              />
              <span style={{ fontSize: 12, color: 'var(--text-muted)' }}>°</span>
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
              ? `Output resolution: ${cw} × ${ch} px (${activeRatio}). Full frame is locked anti-crop even when widgets sit away from edges. Set OBS / TikTok Live Studio Browser Source to Width: ${cw}, Height: ${ch}. Arrow keys nudge 1px (Shift = 10px).`
              : `Resolusi output: ${cw} × ${ch} px (${activeRatio}). Frame dikunci penuh anti-crop walau widget tidak mepet tepi. Di OBS / TikTok Live Studio, atur ukuran Browser Source Lebar: ${cw}, Tinggi: ${ch}. Panah keyboard geser 1px (Shift = 10px).`}
          </div>
        </div>
      </div>

      {ctxMenu && (() => {
        const mKey = ctxMenu.key;
        const mItem = draft[mKey];
        const mMeta = WIDGET_META.find((m) => m.key === mKey)!;
        const left = Math.min(ctxMenu.x, Math.max(8, window.innerWidth - 220));
        const top = Math.min(ctxMenu.y, Math.max(8, window.innerHeight - 310));
        const menuBtn: React.CSSProperties = {
          width: '100%',
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'space-between',
          gap: 10,
          padding: '7px 11px',
          border: 0,
          borderRadius: 7,
          background: 'transparent',
          color: '#09090b',
          fontSize: 12.5,
          fontWeight: 600,
          cursor: 'pointer',
          textAlign: 'left',
        };
        const run = (fn: () => void) => {
          fn();
          setCtxMenu(null);
        };
        return (
          <div
            onPointerDown={(e) => e.stopPropagation()}
            onContextMenu={(e) => e.preventDefault()}
            style={{
              position: 'fixed',
              left,
              top,
              width: 212,
              background: '#ffffff',
              border: '1.5px solid #09090b',
              borderRadius: 10,
              boxShadow: '0 10px 28px rgba(0,0,0,0.18)',
              padding: 5,
              zIndex: 9999,
            }}
          >
            <div style={{ padding: '4px 10px 6px', fontSize: 11, fontWeight: 800, color: '#71717a', borderBottom: '1px solid #e4e4e7', marginBottom: 4 }}>
              {lang === 'en' ? mMeta.labelEn : mMeta.labelId}
            </div>
            <button style={{ ...menuBtn, background: mItem.flip_x ? '#f4f4f5' : 'transparent' }} onClick={() => run(() => patchItem(mKey, { flip_x: !mItem.flip_x }))}>
              <span>↔ {lang === 'en' ? 'Flip Horizontal' : 'Flip Horizontal'}</span>
              <span>{mItem.flip_x ? '✓' : ''}</span>
            </button>
            <button style={{ ...menuBtn, background: mItem.flip_y ? '#f4f4f5' : 'transparent' }} onClick={() => run(() => patchItem(mKey, { flip_y: !mItem.flip_y }))}>
              <span>↕ {lang === 'en' ? 'Flip Vertical' : 'Flip Vertikal'}</span>
              <span>{mItem.flip_y ? '✓' : ''}</span>
            </button>
            <button style={menuBtn} onClick={() => run(() => patchItem(mKey, { rotation: normRot((mItem.rotation ?? 0) + 90) }))}>
              <span>↻ {lang === 'en' ? 'Rotate +90°' : 'Putar +90°'}</span>
              <span style={{ color: '#71717a', fontSize: 11 }}>{normRot(mItem.rotation)}°</span>
            </button>
            <button style={menuBtn} onClick={() => run(() => patchItem(mKey, { rotation: normRot((mItem.rotation ?? 0) - 90) }))}>
              <span>↺ {lang === 'en' ? 'Rotate −90°' : 'Putar −90°'}</span>
              <span style={{ color: '#71717a', fontSize: 11 }}>−90</span>
            </button>
            <button style={menuBtn} onClick={() => run(() => patchItem(mKey, { rotation: normRot((mItem.rotation ?? 0) + 180) }))}>
              <span>⟲ {lang === 'en' ? 'Rotate 180°' : 'Putar 180°'}</span>
              <span style={{ color: '#71717a', fontSize: 11 }}>180°</span>
            </button>
            <button style={menuBtn} onClick={() => run(() => patchItem(mKey, { flip_x: false, flip_y: false, rotation: 0 }))}>
              <span>↺ {lang === 'en' ? 'Reset Transform' : 'Reset Transform'}</span>
            </button>
            <div style={{ height: 1, background: '#e4e4e7', margin: '4px 6px' }} />
            <button
              style={menuBtn}
              onClick={() =>
                run(() => {
                  const rw = Math.round(mItem.w * mItem.scale);
                  const rh = Math.round(mItem.h * mItem.scale);
                  patchItem(mKey, { x: Math.round((cw - rw) / 2), y: Math.round((ch - rh) / 2) });
                })
              }
            >
              <span>⌖ {lang === 'en' ? 'Center in Canvas' : 'Tengah Canvas'}</span>
            </button>
            <button style={menuBtn} onClick={() => run(() => fitWidgetInside(mKey))}>
              <span>⤢ {lang === 'en' ? 'Fit Inside Frame' : 'Muat ke Canvas'}</span>
            </button>
            <button style={{ ...menuBtn, color: '#dc2626' }} onClick={() => run(() => patchItem(mKey, { visible: false }))}>
              <span>✕ {lang === 'en' ? 'Hide Widget' : 'Sembunyikan'}</span>
            </button>
          </div>
        );
      })()}
    </div>
  );
}
