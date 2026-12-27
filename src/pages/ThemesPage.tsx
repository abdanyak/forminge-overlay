import { useState } from 'react';
import { API_BASE } from '../api';
import { t } from '../i18n';
import type { AppConfig, Language, ThemeConfig, ThemeId, ThemeOverride } from '../types';

interface Props {
  lang: Language;
  config: AppConfig;
  onSaveConfig: (next: AppConfig) => Promise<void>;
  notify: (msg: string) => void;
}

interface ThemeMeta {
  id: ThemeId;
  nameId: string;
  nameEn: string;
  descId: string;
  descEn: string;
  bgPreview: string;
  swatches: [string, string, string];
}

const THEME_LIST: ThemeMeta[] = [
  {
    id: 'flork-mono',
    nameId: 'Flork Comic Sticker',
    nameEn: 'Flork Comic Sticker',
    descId: 'Model stiker komik hitam-putih: border tinta tebal, bayangan offset tegas, bar belang diagonal, dan notif balon bicara miring.',
    descEn: 'Comic sticker model: thick ink outlines, hard offset shadows, striped bars, and tilted speech-bubble notifications.',
    bgPreview: 'radial-gradient(#d4d4d8 1px, #f4f4f5 1px) 0 0 / 12px 12px',
    swatches: ['#ffffff', '#111111', '#52525b'],
  },
  {
    id: 'neon-cyber',
    nameId: 'Cyber HUD Tactical',
    nameEn: 'Cyber HUD Tactical',
    descId: 'Model terminal sci-fi: sudut terpotong (chamfer), scanline CRT, rail laser kiri, ikon heksagon, bar LED putus-putus, dan notif banner HUD.',
    descEn: 'Sci-fi HUD model: chamfered cut-corners, CRT scanlines, hex icon bay, segmented LED bars, and slide-in tactical toast alerts.',
    bgPreview: 'radial-gradient(circle at top left, #172554 0%, #050814 75%)',
    swatches: ['#070b18', '#22d3ee', '#e879f9'],
  },
  {
    id: 'pastel-anime',
    nameId: 'Pastel Ribbon Cloud',
    nameEn: 'Pastel Ribbon Cloud',
    descId: 'Model awan imut: rounded renda putus-putus, bar permen glossy, sparkle ✦/♡, dan notif vertikal dengan medali bulat melayang di tengah.',
    descEn: 'Cute cloud ribbon model: dashed lace rounded cards, glossy candy bars, sparkles, and centered vertical alerts with a floating medallion.',
    bgPreview: 'linear-gradient(135deg, #fce7f3 0%, #ede9fe 100%)',
    swatches: ['#fff4f8', '#ec4899', '#a855f7'],
  },
];

const OVERLAY_KEYS: Array<{ key: keyof Omit<ThemeConfig, 'global'>; labelId: string; labelEn: string }> = [
  { key: 'likes', labelId: 'Like Counter', labelEn: 'Like Counter' },
  { key: 'alerts', labelId: 'Live Alerts', labelEn: 'Live Alerts' },
  { key: 'avatar', labelId: 'Reactive Avatar', labelEn: 'Reactive Avatar' },
  { key: 'valorant', labelId: 'Valorant Rank', labelEn: 'Valorant Rank' },
  { key: 'mlbb', labelId: 'Mobile Legends Rank', labelEn: 'Mobile Legends Rank' },
];

export function ThemesPage({ lang, config, onSaveConfig, notify }: Props) {
  const [themes, setThemes] = useState<ThemeConfig>(
    config.themes || {
      global: 'flork-mono',
      likes: 'inherit',
      alerts: 'inherit',
      avatar: 'inherit',
      valorant: 'inherit',
      mlbb: 'inherit',
    }
  );
  const [saving, setSaving] = useState(false);

  async function applyGlobal(id: ThemeId) {
    setSaving(true);
    try {
      const next: ThemeConfig = {
        global: id,
        likes: 'inherit',
        alerts: 'inherit',
        avatar: 'inherit',
        valorant: 'inherit',
        mlbb: 'inherit',
      };
      setThemes(next);
      await onSaveConfig({ ...config, themes: next });
      notify(
        lang === 'en'
          ? `Applied "${id}" to all overlays`
          : `Tema diterapkan ke seluruh overlay!`
      );
    } finally {
      setSaving(false);
    }
  }

  async function setSingle(key: keyof Omit<ThemeConfig, 'global'>, val: ThemeOverride) {
    setSaving(true);
    try {
      const next: ThemeConfig = { ...themes, [key]: val };
      setThemes(next);
      await onSaveConfig({ ...config, themes: next });
      notify(t(lang, 'saved'));
    } finally {
      setSaving(false);
    }
  }

  return (
    <div className="page-inner">
      <div className="card stack">
        <div>
          <div className="card-title">{lang === 'en' ? 'Choose a Global Theme (3 Distinct Models)' : 'Pilih Tema Keseluruhan (3 Model & CSS Berbeda)'}</div>
          <div className="card-desc">
            {lang === 'en'
              ? 'Each theme has a unique card structure, notification shape, progress bar style, typography, and entrance animation.'
              : 'Setiap tema punya struktur kartu, bentuk notifikasi, model progress bar, tipografi, dan animasi yang benar-benar berbeda.'}
          </div>
        </div>

        <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(295px, 1fr))', gap: 16 }}>
          {THEME_LIST.map((theme) => {
            const isActive = themes.global === theme.id;
            const alertBoxH = theme.id === 'pastel-anime' ? 116 : 86;
            const alertIframeH = theme.id === 'pastel-anime' ? 194 : 144;
            return (
              <div
                key={theme.id}
                id={`theme-card-${theme.id}`}
                style={{
                  border: isActive ? '2px solid var(--ink)' : '1px solid var(--border-color)',
                  borderRadius: 16,
                  overflow: 'hidden',
                  background: '#ffffff',
                  display: 'flex',
                  flexDirection: 'column',
                }}
              >
                <div
                  style={{
                    background: theme.bgPreview,
                    padding: 12,
                    borderBottom: '1px solid var(--border-color)',
                    display: 'flex',
                    flexDirection: 'column',
                    gap: 8,
                    overflow: 'hidden',
                  }}
                >
                  <div style={{ fontSize: 10.5, fontWeight: 800, letterSpacing: '0.08em', textTransform: 'uppercase', color: theme.id === 'neon-cyber' ? '#67e8f9' : '#52525b' }}>
                    {lang === 'en' ? 'Notification Shape' : 'Bentuk Notifikasi'}
                  </div>
                  <div style={{ width: '100%', height: alertBoxH, overflow: 'hidden', position: 'relative' }}>
                    <iframe
                      title={`${theme.id}-alert-preview`}
                      src={`${API_BASE}/overlay/alerts?demo=1&muted=1&tight=1&theme=${theme.id}`}
                      style={{
                        width: 440,
                        height: alertIframeH,
                        border: 0,
                        background: 'transparent',
                        pointerEvents: 'none',
                        transform: 'scale(0.60)',
                        transformOrigin: 'top left',
                      }}
                    />
                  </div>
                  <div style={{ width: '100%', height: 118, overflow: 'hidden', position: 'relative' }}>
                    <iframe
                      title={`${theme.id}-likes-preview`}
                      src={`${API_BASE}/overlay/likes?anchor=top&tight=1&theme=${theme.id}`}
                      style={{
                        width: 440,
                        height: 196,
                        border: 0,
                        background: 'transparent',
                        pointerEvents: 'none',
                        transform: 'scale(0.60)',
                        transformOrigin: 'top left',
                      }}
                    />
                  </div>
                  <div style={{ width: '100%', height: 92, overflow: 'hidden', position: 'relative' }}>
                    <iframe
                      title={`${theme.id}-mlbb-preview`}
                      src={`${API_BASE}/overlay/mlbb?tight=1&theme=${theme.id}`}
                      style={{
                        width: 440,
                        height: 152,
                        border: 0,
                        background: 'transparent',
                        pointerEvents: 'none',
                        transform: 'scale(0.60)',
                        transformOrigin: 'top left',
                      }}
                    />
                  </div>
                </div>

                <div style={{ padding: 14, display: 'flex', flexDirection: 'column', gap: 8, flex: 1 }}>
                  <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', gap: 8 }}>
                    <strong style={{ fontSize: 15 }}>{lang === 'en' ? theme.nameEn : theme.nameId}</strong>
                    <div style={{ display: 'flex', gap: 4 }}>
                      {theme.swatches.map((hex) => (
                        <span
                          key={hex}
                          style={{
                            width: 16,
                            height: 16,
                            borderRadius: 999,
                            background: hex,
                            border: '1px solid rgba(0,0,0,0.2)',
                          }}
                        />
                      ))}
                    </div>
                  </div>
                  <p style={{ fontSize: 12.5, color: 'var(--text-secondary)', lineHeight: 1.45, flex: 1 }}>
                    {lang === 'en' ? theme.descEn : theme.descId}
                  </p>
                  <button
                    id={`apply-theme-${theme.id}`}
                    className={`btn ${isActive ? '' : 'btn-primary'}`}
                    disabled={saving}
                    onClick={() => void applyGlobal(theme.id)}
                  >
                    {isActive
                      ? lang === 'en'
                        ? '✓ Active Global Theme'
                        : '✓ Tema Global Aktif'
                      : lang === 'en'
                        ? 'Apply to All Overlays'
                        : 'Terapkan ke Semua'}
                  </button>
                </div>
              </div>
            );
          })}
        </div>
      </div>

      <div className="card stack">
        <div>
          <div className="card-title">{lang === 'en' ? 'Per-Overlay Theme Override (Single)' : 'Ubah Tema Per Overlay (Satuan)'}</div>
          <div className="card-desc">
            {lang === 'en'
              ? 'Mix and match themes for individual overlays without affecting the others.'
              : 'Atur tema berbeda untuk masing-masing overlay secara satuan tanpa mengubah overlay lain.'}
          </div>
        </div>

        <div className="stack">
          {OVERLAY_KEYS.map((item) => {
            const val = themes[item.key] || 'inherit';
            return (
              <div
                key={item.key}
                style={{
                  display: 'flex',
                  alignItems: 'center',
                  justifyContent: 'space-between',
                  gap: 12,
                  padding: '12px 14px',
                  border: '1px solid var(--border-color)',
                  borderRadius: 12,
                  background: 'var(--bg-input)',
                  flexWrap: 'wrap',
                }}
              >
                <div style={{ fontWeight: 700, fontSize: 13.5 }}>
                  {lang === 'en' ? item.labelEn : item.labelId}
                </div>
                <div style={{ display: 'flex', gap: 8, alignItems: 'center' }}>
                  <select
                    id={`theme-select-${item.key}`}
                    className="select"
                    style={{ width: 285 }}
                    value={val}
                    disabled={saving}
                    onChange={(e) => void setSingle(item.key, e.target.value as ThemeOverride)}
                  >
                    <option value="inherit">
                      {lang === 'en' ? `Follow Global (${themes.global})` : `Ikuti Tema Global (${themes.global})`}
                    </option>
                    {THEME_LIST.map((th) => (
                      <option key={th.id} value={th.id}>
                        {lang === 'en' ? th.nameEn : th.nameId}
                      </option>
                    ))}
                  </select>
                </div>
              </div>
            );
          })}
        </div>
      </div>
    </div>
  );
}
