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
  {
    id: 'manga-shonen',
    nameId: 'Manga Shonen Action',
    nameEn: 'Manga Shonen Action',
    descId: 'Gaya panel manga shonen: frame miring (skew), speedline & halftone, shadow merah tegas, tab kuning miring, dan notif hentakan aksi.',
    descEn: 'Shonen manga panel: skewed ink frame, speedlines & halftone dots, crimson offset shadow, yellow action tag, and slam-in alerts.',
    bgPreview: 'radial-gradient(rgba(10,10,10,0.16) 1.2px, #f4f4f5 1.2px) 0 0 / 10px 10px',
    swatches: ['#fafafa', '#0a0a0a', '#dc2626'],
  },
  {
    id: 'eva-mecha',
    nameId: 'Mecha Sync Unit',
    nameEn: 'Mecha Sync Unit',
    descId: 'Gaya kokpit mecha anime: obsidian ungu gelap, pita hazard oranye-hitam, rail vertikal ALERT, retikel hijau neon, dan bar sinkronisasi.',
    descEn: 'Mecha cockpit console: dark bio-violet obsidian, hazard caution stripes, vertical ALERT rail, lime reticle, and sync gauge.',
    bgPreview: 'linear-gradient(135deg, #1b0f30 0%, #090612 100%)',
    swatches: ['#110a1f', '#f97316', '#84cc16'],
  },
  {
    id: 'ghibli-botanical',
    nameId: 'Botanical Stationery',
    nameEn: 'Botanical Stationery',
    descId: 'Gaya surat anime fantasi/slice-of-life: kertas perkamen hangat, tipografi serif klasik, border ganda sage-emas, dan notif segel lilin.',
    descEn: 'Fantasy/cozy stationery: warm cream parchment, classic serif type, double sage-brass border, and crimson wax-seal alert medallions.',
    bgPreview: 'linear-gradient(135deg, #f5ecd9 0%, #e5ede2 100%)',
    swatches: ['#fbf6ec', '#3f6a4f', '#8f3a35'],
  },
  {
    id: 'bc-asta',
    nameId: 'Asta • Anti-Magic Grimoire',
    nameEn: 'Asta • Anti-Magic Grimoire',
    descId: 'Black Clover (Asta): grimoire hitam hangus berpotongan sudut bilah, goresan merah crimson, tanda ♣, bar tebasan diagonal, & notif slash.',
    descEn: 'Black Clover (Asta): charred grimoire with notched blade corners, crimson energy slashes, ♣ mark, jagged anti-magic bar, & slash alert.',
    bgPreview: 'linear-gradient(135deg, #1d0c0e 0%, #090608 100%)',
    swatches: ['#141114', '#dc2626', '#7f1d1d'],
  },
  {
    id: 'bc-yuno',
    nameId: 'Yuno • Four-Leaf Wind',
    nameEn: 'Yuno • Four-Leaf Wind',
    descId: 'Black Clover (Yuno): nuansa Golden Dawn emerald-putih-emas, bingkai ganda royal, ikon wajik 45°, & notif pennant sayap angin runcing.',
    descEn: 'Black Clover (Yuno): Golden Dawn emerald-white-gold aesthetic, royal double frame, 45° diamond crest, & winged pennant wind alert.',
    bgPreview: 'linear-gradient(135deg, #dcfce7 0%, #fef9c3 100%)',
    swatches: ['#f2fbf7', '#10b981', '#d4af37'],
  },
  {
    id: 'bc-yami',
    nameId: 'Capt. Yami • Dark Magic',
    nameEn: 'Capt. Yami • Dark Magic',
    descId: 'Black Clover (Capt. Yami): void hitam pekat, retakan Dimension Slash ungu menyala di atas, bingkai emas kapten Black Bulls, & bar void-emas.',
    descEn: 'Black Clover (Capt. Yami): abyssal void black, glowing violet Dimension Slash top rift, brushed gold Black Bulls trim, & void-gold bar.',
    bgPreview: 'radial-gradient(circle at top right, #3b0764 0%, #06030b 75%)',
    swatches: ['#08050f', '#9333ea', '#eab308'],
  },
  {
    id: 'transparent-minimal',
    nameId: 'Transparan (Tanpa Kotak)',
    nameEn: 'Transparent (Boxless)',
    descId: '100% transparan tanpa kotak/border/background — teks dan logo rank mengambang tegas dengan bayangan lembut di atas gameplay.',
    descEn: '100% boxless transparent overlay — crisp text and rank crests float directly over gameplay with soft shadows.',
    bgPreview: 'repeating-conic-gradient(#cbd5e1 0% 25%, #e2e8f0 0% 50%) 0 0 / 16px 16px',
    swatches: ['#0f172a', '#f5c84b', '#ffffff'],
  },
];

const OVERLAY_KEYS: Array<{ key: keyof Omit<ThemeConfig, 'global'>; labelId: string; labelEn: string }> = [
  { key: 'likes', labelId: 'Like Counter', labelEn: 'Like Counter' },
  { key: 'alerts', labelId: 'Live Alerts', labelEn: 'Live Alerts' },
  { key: 'avatar', labelId: 'Reactive Avatar', labelEn: 'Reactive Avatar' },
  { key: 'valorant', labelId: 'Valorant Rank', labelEn: 'Valorant Rank' },
  { key: 'mlbb', labelId: 'Mobile Legends Rank', labelEn: 'Mobile Legends Rank' },
];

const THEME_PALETTES: Record<ThemeId, { bg: string; text: string; accent: string; radius: number; opacity: number }> = {
  'flork-mono': { bg: '#ffffff', text: '#111111', accent: '#111111', radius: 10, opacity: 0.96 },
  'neon-cyber': { bg: '#070b18', text: '#e0f2fe', accent: '#22d3ee', radius: 0, opacity: 0.96 },
  'pastel-anime': { bg: '#fff4f8', text: '#581c59', accent: '#ec4899', radius: 28, opacity: 0.96 },
  'manga-shonen': { bg: '#fafafa', text: '#0a0a0a', accent: '#dc2626', radius: 0, opacity: 0.96 },
  'eva-mecha': { bg: '#110a1f', text: '#f5f3ff', accent: '#f97316', radius: 0, opacity: 0.96 },
  'ghibli-botanical': { bg: '#fbf6ec', text: '#2f2419', accent: '#3f6a4f', radius: 14, opacity: 0.96 },
  'bc-asta': { bg: '#141114', text: '#f5f5f4', accent: '#dc2626', radius: 0, opacity: 0.96 },
  'bc-yuno': { bg: '#f2fbf7', text: '#0f3d32', accent: '#10b981', radius: 12, opacity: 0.96 },
  'bc-yami': { bg: '#08050f', text: '#f8f5ff', accent: '#eab308', radius: 2, opacity: 0.96 },
  'transparent-minimal': { bg: '#0c1426', text: '#ffffff', accent: '#f5c84b', radius: 0, opacity: 0.0 },
};

function applyPaletteToConfig(cfg: AppConfig, target: keyof Omit<ThemeConfig, 'global'> | 'all', themeId: ThemeId): AppConfig {
  const p = THEME_PALETTES[themeId];
  const next: AppConfig = { ...cfg };
  if (target === 'all' || target === 'likes') {
    next.likes = { ...next.likes, bg_color: p.bg, text_color: p.text, accent_color: p.accent, border_radius: p.radius, bg_opacity: p.opacity };
  }
  if (target === 'all' || target === 'alerts') {
    next.alerts = { ...next.alerts, bg_color: p.bg, text_color: p.text, border_radius: p.radius, bg_opacity: p.opacity };
  }
  if (target === 'all' || target === 'valorant') {
    next.valorant = { ...next.valorant, bg_color: p.bg, text_color: p.text, accent_color: p.accent, border_radius: p.radius, bg_opacity: p.opacity };
  }
  if (target === 'all' || target === 'mlbb') {
    next.mlbb = { ...next.mlbb, bg_color: p.bg, text_color: p.text, accent_color: p.accent, border_radius: p.radius, bg_opacity: p.opacity };
  }
  return next;
}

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
      const nextCfg = applyPaletteToConfig({ ...config, themes: next }, 'all', id);
      await onSaveConfig(nextCfg);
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
      const effectiveTheme: ThemeId = val === 'inherit' ? themes.global : val;
      const nextCfg = applyPaletteToConfig({ ...config, themes: next }, key, effectiveTheme);
      await onSaveConfig(nextCfg);
      notify(t(lang, 'saved'));
    } finally {
      setSaving(false);
    }
  }

  return (
    <div className="page-inner">
      <div className="card stack">
        <div>
          <div className="card-title">{lang === 'en' ? 'Choose a Global Theme (10 Distinct Models)' : 'Pilih Tema Keseluruhan (10 Model & CSS Berbeda)'}</div>
          <div className="card-desc">
            {lang === 'en'
              ? 'Includes 3 classic styles, 3 anime genre styles, 3 Black Clover themes, and Boxless Transparent. Applying a theme resets all overlays uniformly so colors never mismatch.'
              : 'Termasuk 3 tema dasar, 3 tema anime, 3 tema Black Clover, dan Transparan Tanpa Kotak. Saat diterapkan ke semua, seluruh overlay otomatis seragam dan tidak belang-belang.'}
          </div>
        </div>

        <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(295px, 1fr))', gap: 16 }}>
          {THEME_LIST.map((theme) => {
            const isActive = themes.global === theme.id;
            const alertBoxH = theme.id === 'pastel-anime' ? 116 : 86;
            const alertIframeH = theme.id === 'pastel-anime' ? 194 : 144;
            const labelColor =
              theme.id === 'eva-mecha'
                ? '#fb923c'
                : theme.id === 'bc-asta'
                ? '#f87171'
                : theme.id === 'bc-yami'
                ? '#fde047'
                : theme.id === 'neon-cyber'
                ? '#67e8f9'
                : theme.id === 'bc-yuno'
                ? '#047857'
                : '#52525b';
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
                  <div style={{ fontSize: 10.5, fontWeight: 800, letterSpacing: '0.08em', textTransform: 'uppercase', color: labelColor }}>
                    {lang === 'en' ? 'Notification Shape' : 'Bentuk Notifikasi'}
                  </div>
                  <div style={{ width: '100%', height: alertBoxH, overflow: 'hidden', position: 'relative' }}>
                    <iframe
                      title={`${theme.id}-alert-preview`}
                      src={`${API_BASE}/overlay/alerts?demo=1&muted=1&tight=1&preview=1&theme=${theme.id}`}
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
                      src={`${API_BASE}/overlay/likes?anchor=top&tight=1&preview=1&theme=${theme.id}`}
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
                      src={`${API_BASE}/overlay/mlbb?tight=1&preview=1&theme=${theme.id}`}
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
