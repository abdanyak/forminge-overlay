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
    nameId: 'Flork Minimal (B&W)',
    nameEn: 'Flork Minimal (B&W)',
    descId: 'Gaya studio hitam-putih bersih, tegas, modern, dan kontras tinggi.',
    descEn: 'Crisp black-and-white monochrome studio look with clean borders.',
    bgPreview: 'linear-gradient(135deg, #f4f4f5 0%, #e4e4e7 100%)',
    swatches: ['#ffffff', '#18181b', '#52525b'],
  },
  {
    id: 'neon-cyber',
    nameId: 'Cyber Neon',
    nameEn: 'Cyber Neon',
    descId: 'Mode gelap obsidian dengan aksen cyan/magenta elektrik, border glow, dan sudut tajam.',
    descEn: 'Dark obsidian glass with electric cyan/magenta glow and crisp gaming edges.',
    bgPreview: 'radial-gradient(circle at top left, #1e1b4b 0%, #090d1a 70%)',
    swatches: ['#0b1020', '#22d3ee', '#e879f9'],
  },
  {
    id: 'pastel-anime',
    nameId: 'Soft Pastel / Cute',
    nameEn: 'Soft Pastel / Cute',
    descId: 'Nuansa sakura pink & lavender yang manis, sudut pill lembut, cocok untuk vibe anime/vtuber.',
    descEn: 'Sweet sakura pink and lavender palette with soft rounded pills for anime/vtuber vibes.',
    bgPreview: 'linear-gradient(135deg, #fdf2f8 0%, #f3e8ff 100%)',
    swatches: ['#fff5f8', '#ec4899', '#a855f7'],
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
          <div className="card-title">{lang === 'en' ? 'Choose a Global Theme (3 Complete Styles)' : 'Pilih Tema Keseluruhan (3 Tema Lengkap)'}</div>
          <div className="card-desc">
            {lang === 'en'
              ? 'Click "Apply to All Overlays" to instantly switch every overlay, or customize each overlay individually below.'
              : 'Klik "Terapkan ke Semua" untuk langsung mengubah tampilan seluruh overlay sekaligus via WebSocket tanpa refresh OBS.'}
          </div>
        </div>

        <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(290px, 1fr))', gap: 16 }}>
          {THEME_LIST.map((theme) => {
            const isActive = themes.global === theme.id;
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
                    gap: 10,
                    overflow: 'hidden',
                  }}
                >
                  <div style={{ width: '100%', height: 120, overflow: 'hidden', position: 'relative' }}>
                    <iframe
                      title={`${theme.id}-likes-preview`}
                      src={`${API_BASE}/overlay/likes?anchor=top&tight=1&theme=${theme.id}`}
                      style={{
                        width: 440,
                        height: 194,
                        border: 0,
                        background: 'transparent',
                        pointerEvents: 'none',
                        transform: 'scale(0.62)',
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
                        height: 148,
                        border: 0,
                        background: 'transparent',
                        pointerEvents: 'none',
                        transform: 'scale(0.62)',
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
