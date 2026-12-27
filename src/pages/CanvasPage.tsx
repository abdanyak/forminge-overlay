import { useEffect, useRef, useState } from 'react';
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

const WIDGET_META: Array<{ key: WidgetKey; labelId: string; labelEn: string; path: string }> = [
  { key: 'likes', labelId: 'Like Counter', labelEn: 'Like Counter', path: '/overlay/likes' },
  { key: 'alerts', labelId: 'Live Alerts', labelEn: 'Live Alerts', path: '/overlay/alerts?muted=1' },
  { key: 'valorant', labelId: 'Valorant Rank', labelEn: 'Valorant Rank', path: '/overlay/valorant' },
  { key: 'avatar', labelId: 'Reactive Avatar', labelEn: 'Reactive Avatar', path: '/overlay/avatar' },
];

const DEFAULT_LANDSCAPE: CanvasConfig = {
  orientation: 'landscape',
  likes: { visible: true, x: 20, y: 20, w: 500, h: 260, scale: 1, z: 2 },
  alerts: { visible: true, x: 650, y: 18, w: 610, h: 240, scale: 1, z: 4 },
  valorant: { visible: true, x: 20, y: 450, w: 500, h: 250, scale: 1, z: 2 },
  avatar: { visible: true, x: 896, y: 330, w: 360, h: 390, scale: 1, z: 3 },
};

const DEFAULT_PORTRAIT: CanvasConfig = {
  orientation: 'portrait',
  alerts: { visible: true, x: 55, y: 36, w: 610, h: 240, scale: 1, z: 4 },
  likes: { visible: true, x: 110, y: 280, w: 500, h: 260, scale: 1, z: 2 },
  valorant: { visible: true, x: 110, y: 600, w: 500, h: 250, scale: 1, z: 2 },
  avatar: { visible: true, x: 180, y: 890, w: 360, h: 390, scale: 1, z: 3 },
};

export function CanvasPage({ lang, config, onSaveConfig, notify }: Props) {
  const [draft, setDraft] = useState<CanvasConfig>(config.canvas);
  const [selected, setSelected] = useState<WidgetKey>('likes');
  const [bg, setBg] = useState<'checker' | 'dark' | 'light'>('checker');
  const [saving, setSaving] = useState(false);
  const containerRef = useRef<HTMLDivElement>(null);
  const [scale, setScale] = useState(0.6);

  const cw = draft.orientation === 'portrait' ? 720 : 1280;
  const ch = draft.orientation === 'portrait' ? 1280 : 720;

  useEffect(() => {
    const updateScale = () => {
      const el = containerRef.current;
      if (!el) return;
      const maxW = Math.max(280, el.clientWidth - 24);
      const maxH = draft.orientation === 'portrait' ? 620 : 520;
      setScale(Math.min(maxW / cw, maxH / ch));
    };
    updateScale();
    window.addEventListener('resize', updateScale);
    return () => window.removeEventListener('resize', updateScale);
  }, [cw, ch, draft.orientation]);

  function patchItem(key: WidgetKey, p: Partial<CanvasItem>) {
    setDraft((prev) => ({ ...prev, [key]: { ...prev[key], ...p } }));
  }

  function startDrag(e: React.PointerEvent, key: WidgetKey, mode: 'move' | 'resize') {
    e.preventDefault();
    e.stopPropagation();
    setSelected(key);
    const startX = e.clientX;
    const startY = e.clientY;
    const initial = draft[key];

    const onMove = (ev: PointerEvent) => {
      const dx = (ev.clientX - startX) / scale;
      const dy = (ev.clientY - startY) / scale;
      if (mode === 'move') {
        const nx = Math.round((initial.x + dx) / 4) * 4;
        const ny = Math.round((initial.y + dy) / 4) * 4;
        patchItem(key, {
          x: Math.max(-200, Math.min(cw - 40, nx)),
          y: Math.max(-100, Math.min(ch - 40, ny)),
        });
      } else {
        const nw = Math.round((initial.w + dx) / 4) * 4;
        const nh = Math.round((initial.h + dy) / 4) * 4;
        patchItem(key, {
          w: Math.max(180, Math.min(cw, nw)),
          h: Math.max(100, Math.min(ch, nh)),
        });
      }
    };

    const onUp = () => {
      window.removeEventListener('pointermove', onMove);
      window.removeEventListener('pointerup', onUp);
    };
    window.addEventListener('pointermove', onMove);
    window.addEventListener('pointerup', onUp);
  }

  function switchOrientation(next: 'landscape' | 'portrait') {
    if (next === draft.orientation) return;
    setDraft(next === 'portrait' ? { ...DEFAULT_PORTRAIT } : { ...DEFAULT_LANDSCAPE });
  }

  async function save() {
    setSaving(true);
    try {
      await onSaveConfig({ ...config, canvas: draft });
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

  return (
    <div className="page-inner">
      <div className="card">
        <div className="card-header" style={{ marginBottom: 12 }}>
          <div>
            <div className="card-title">{t(lang, 'canvas_title')}</div>
            <div className="card-desc">{t(lang, 'canvas_tip')}</div>
          </div>
          <div className="btn-row">
            <button
              id="canvas-copy-all"
              className="btn"
              onClick={() => void copyAllUrl()}
            >
              {t(lang, 'canvas_copy_all')}
            </button>
            <button
              className="btn"
              onClick={() =>
                setDraft(draft.orientation === 'portrait' ? { ...DEFAULT_PORTRAIT } : { ...DEFAULT_LANDSCAPE })
              }
            >
              {t(lang, 'canvas_reset')}
            </button>
            <button id="canvas-save-btn" className="btn btn-primary" onClick={save} disabled={saving}>
              {saving ? t(lang, 'saving') : t(lang, 'canvas_save')}
            </button>
          </div>
        </div>

        <div className="btn-row" style={{ justifyContent: 'space-between', marginBottom: 14 }}>
          <div className="btn-row">
            <button
              className={`btn btn-sm ${draft.orientation === 'landscape' ? 'btn-primary' : ''}`}
              onClick={() => switchOrientation('landscape')}
            >
              {t(lang, 'canvas_landscape')}
            </button>
            <button
              className={`btn btn-sm ${draft.orientation === 'portrait' ? 'btn-primary' : ''}`}
              onClick={() => switchOrientation('portrait')}
            >
              {t(lang, 'canvas_portrait')}
            </button>
          </div>
          <div className="btn-row">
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

        <div
          ref={containerRef}
          className={`preview-box ${bg === 'checker' ? 'checker' : bg === 'light' ? 'light' : ''}`}
          style={{
            display: 'flex',
            justifyContent: 'center',
            alignItems: 'center',
            padding: 12,
            minHeight: Math.round(ch * scale) + 28,
          }}
        >
          <div
            id="canvas-stage"
            style={{
              position: 'relative',
              width: cw * scale,
              height: ch * scale,
              border: '1.5px dashed rgba(113,113,122,0.55)',
              background: 'transparent',
              overflow: 'hidden',
              flexShrink: 0,
            }}
          >
            <div
              style={{
                position: 'absolute',
                top: 0,
                left: 0,
                width: cw,
                height: ch,
                transform: `scale(${scale})`,
                transformOrigin: 'top left',
              }}
            >
              {WIDGET_META.map((m) => {
                const wItem = draft[m.key];
                const isSel = selected === m.key;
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
                      outline: isSel ? '3px solid #09090b' : '1.5px dashed rgba(113,113,122,0.45)',
                      outlineOffset: 2,
                      borderRadius: 12,
                      userSelect: 'none',
                      touchAction: 'none',
                    }}
                  >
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
                    <div
                      onPointerDown={(e) => startDrag(e, m.key, 'move')}
                      style={{
                        position: 'absolute',
                        inset: 0,
                        cursor: 'grab',
                        background: isSel ? 'rgba(9,9,11,0.04)' : 'transparent',
                      }}
                    >
                      <span
                        style={{
                          position: 'absolute',
                          top: -26,
                          left: 0,
                          fontSize: 13,
                          fontWeight: 700,
                          padding: '2px 9px',
                          borderRadius: 6,
                          background: isSel ? '#09090b' : 'rgba(9,9,11,0.68)',
                          color: '#fff',
                          whiteSpace: 'nowrap',
                        }}
                      >
                        {lang === 'en' ? m.labelEn : m.labelId}
                      </span>
                    </div>
                    {isSel && (
                      <div
                        onPointerDown={(e) => startDrag(e, m.key, 'resize')}
                        title="Resize"
                        style={{
                          position: 'absolute',
                          right: -8,
                          bottom: -8,
                          width: 20,
                          height: 20,
                          borderRadius: 6,
                          background: '#09090b',
                          border: '2.5px solid #ffffff',
                          cursor: 'nwse-resize',
                          boxShadow: '0 2px 6px rgba(0,0,0,0.28)',
                        }}
                      />
                    )}
                  </div>
                );
              })}
            </div>
          </div>
        </div>
      </div>

      <div className="grid-split">
        <div className="card stack">
          <div className="card-title">
            {t(lang, 'canvas_selected')}: {lang === 'en' ? selMeta.labelEn : selMeta.labelId}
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
              <label className="label">W (px)</label>
              <input className="input input-mono" type="number" min={120} max={cw} value={Math.round(item.w)} onChange={(e) => patchItem(selected, { w: Math.max(120, Number(e.target.value) || 200) })} />
            </div>
            <div className="field">
              <label className="label">H (px)</label>
              <input className="input input-mono" type="number" min={80} max={ch} value={Math.round(item.h)} onChange={(e) => patchItem(selected, { h: Math.max(80, Number(e.target.value) || 160) })} />
            </div>
          </div>

          <div className="field-row">
            <div className="field">
              <label className="label">{t(lang, 'canvas_scale')} ({item.scale.toFixed(2)}×)</label>
              <input className="range" type="range" min={0.4} max={1.8} step={0.05} value={item.scale} onChange={(e) => patchItem(selected, { scale: Number(e.target.value) })} />
            </div>
            <div className="field">
              <label className="label">{t(lang, 'canvas_layer')}</label>
              <input className="input input-mono" type="number" min={0} max={20} value={item.z} onChange={(e) => patchItem(selected, { z: Number(e.target.value) || 1 })} />
            </div>
          </div>
        </div>

        <div className="card stack">
          <div className="card-title">{lang === 'en' ? 'Quick Position' : 'Posisi Cepat'}</div>
          <div className="btn-row">
            <button className="btn btn-sm" onClick={() => patchItem(selected, { x: 20, y: 20 })}>
              {lang === 'en' ? 'Top Left' : 'Kiri Atas'}
            </button>
            <button className="btn btn-sm" onClick={() => patchItem(selected, { x: Math.max(0, cw - item.w * item.scale - 20), y: 20 })}>
              {lang === 'en' ? 'Top Right' : 'Kanan Atas'}
            </button>
            <button className="btn btn-sm" onClick={() => patchItem(selected, { x: Math.round((cw - item.w * item.scale) / 2), y: Math.round((ch - item.h * item.scale) / 2) })}>
              {lang === 'en' ? 'Center' : 'Tengah'}
            </button>
            <button className="btn btn-sm" onClick={() => patchItem(selected, { x: 20, y: Math.max(0, ch - item.h * item.scale - 20) })}>
              {lang === 'en' ? 'Bottom Left' : 'Kiri Bawah'}
            </button>
            <button className="btn btn-sm" onClick={() => patchItem(selected, { x: Math.max(0, cw - item.w * item.scale - 20), y: Math.max(0, ch - item.h * item.scale - 20) })}>
              {lang === 'en' ? 'Bottom Right' : 'Kanan Bawah'}
            </button>
          </div>
          <div className="url-row">
            <span className="url-label">{t(lang, 'url_all')}</span>
            <span className="url-code">{overlayBaseUrl(config.server_port)}/overlay/all</span>
          </div>
          <div className="hint">
            {lang === 'en'
              ? `Canvas resolution: ${cw} × ${ch} px (auto-scales inside OBS Browser Source).`
              : `Resolusi canvas: ${cw} × ${ch} px (otomatis menyesuaikan ukuran Browser Source di OBS / TikTok Live Studio).`}
          </div>
        </div>
      </div>
    </div>
  );
}
