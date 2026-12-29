import { useState } from 'react';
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
  { key: 'gifters', labelId: 'Record Gifter', labelEn: 'Gifter Records' },
  { key: 'avatar', labelId: 'Reactive Avatar', labelEn: 'Reactive Avatar' },
  { key: 'valorant', labelId: 'Valorant Rank', labelEn: 'Valorant Rank' },
  { key: 'mlbb', labelId: 'Mobile Legends Rank', labelEn: 'Mobile Legends Rank' },
  { key: 'music', labelId: 'Musik & Request', labelEn: 'Music & Request' },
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
  if ((target === 'all' || target === 'gifters') && next.gifters) {
    next.gifters = { ...next.gifters, bg_color: p.bg, text_color: p.text, accent_color: p.accent, border_radius: p.radius, bg_opacity: p.opacity };
  }
  if (target === 'all' || target === 'valorant') {
    next.valorant = { ...next.valorant, bg_color: p.bg, text_color: p.text, accent_color: p.accent, border_radius: p.radius, bg_opacity: p.opacity };
  }
  if (target === 'all' || target === 'mlbb') {
    next.mlbb = { ...next.mlbb, bg_color: p.bg, text_color: p.text, accent_color: p.accent, border_radius: p.radius, bg_opacity: p.opacity };
  }
  if ((target === 'all' || target === 'music') && next.music) {
    next.music = { ...next.music, bg_color: p.bg, text_color: p.text, accent_color: p.accent, border_radius: p.radius, bg_opacity: p.opacity };
  }
  return next;
}

export function ThemesPage({ lang, config, onSaveConfig, notify }: Props) {
  const [themes, setThemes] = useState<ThemeConfig>(
    config.themes || {
      global: 'flork-mono',
      likes: 'inherit',
      alerts: 'inherit',
      gifters: 'inherit',
      avatar: 'inherit',
      valorant: 'inherit',
      mlbb: 'inherit',
      music: 'inherit',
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
        gifters: 'inherit',
        avatar: 'inherit',
        valorant: 'inherit',
        mlbb: 'inherit',
        music: 'inherit',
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

        <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fill, minmax(220px, 1fr))', gap: 12 }}>
          {THEME_LIST.map((theme) => {
            const isActive = themes.global === theme.id;
            const isDark = ['neon-cyber', 'eva-mecha', 'bc-asta', 'bc-yami'].includes(theme.id);
            const isTrans = theme.id === 'transparent-minimal';
            const cardBg = isTrans ? 'transparent' : theme.swatches[0];
            const accent = theme.swatches[1];
            const accent2 = theme.swatches[2];
            const borderCol =
              theme.id === 'neon-cyber'
                ? '#22d3ee'
                : theme.id === 'pastel-anime'
                ? '#f9a8d4'
                : theme.id === 'eva-mecha'
                ? '#84cc16'
                : theme.id === 'ghibli-botanical'
                ? '#5f7f67'
                : theme.id === 'bc-asta'
                ? '#dc2626'
                : theme.id === 'bc-yuno'
                ? '#10b981'
                : theme.id === 'bc-yami'
                ? '#eab308'
                : '#111111';
            const textCol = isTrans || isDark ? '#ffffff' : '#111111';
            const radius =
              theme.id === 'pastel-anime'
                ? 16
                : theme.id === 'ghibli-botanical' || theme.id === 'bc-yuno'
                ? 10
                : theme.id === 'flork-mono'
                ? 8
                : 2;
            const shadow =
              theme.id === 'flork-mono'
                ? '3px 3px 0 #111111'
                : theme.id === 'manga-shonen'
                ? '3px 3px 0 #dc2626'
                : 'none';
            return (
              <div
                key={theme.id}
                id={`theme-card-${theme.id}`}
                style={{
                  border: isActive ? '2px solid var(--ink)' : '1px solid var(--border-color)',
                  borderRadius: 12,
                  overflow: 'hidden',
                  background: '#ffffff',
                  display: 'flex',
                  flexDirection: 'column',
                }}
              >
                {/* Compact pure-CSS visual mockup (replaces 3 heavy iframes) */}
                <div
                  style={{
                    background: theme.bgPreview,
                    height: 92,
                    padding: 10,
                    borderBottom: '1px solid var(--border-color)',
                    display: 'grid',
                    placeItems: 'center',
                  }}
                >
                  <div
                    style={{
                      position: 'relative',
                      width: '100%',
                      background: cardBg,
                      border: isTrans ? 'none' : `2px solid ${borderCol}`,
                      borderRadius: radius,
                      boxShadow: shadow,
                      padding: '8px 10px',
                      overflow: 'hidden',
                      textShadow: isTrans ? '0 1px 4px rgba(0,0,0,0.9)' : 'none',
                    }}
                  >
                    {(theme.id === 'neon-cyber' || theme.id === 'bc-asta') && (
                      <div style={{ position: 'absolute', left: 0, top: 0, bottom: 0, width: 3, background: accent }} />
                    )}
                    {(theme.id === 'eva-mecha' || theme.id === 'bc-yami') && (
                      <div style={{ position: 'absolute', left: 0, right: 0, top: 0, height: 3, background: accent }} />
                    )}
                    <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: 6 }}>
                      <span style={{ fontSize: 9, fontWeight: 800, letterSpacing: '0.06em', color: accent, textTransform: 'uppercase' }}>
                        {isTrans ? 'BOXLESS' : theme.id === 'bc-asta' ? 'ANTI-MAGIC' : theme.id === 'neon-cyber' ? 'SYS // LIVE' : 'LIKE GOAL'}
                      </span>
                      <span style={{ fontSize: 9, fontWeight: 700, color: textCol, opacity: 0.72 }}>
                        {isTrans ? '★ 500' : '3,500'}
                      </span>
                    </div>
                    <div style={{ fontSize: 12, fontWeight: 800, color: textCol, marginTop: 2, whiteSpace: 'nowrap', overflow: 'hidden', textOverflow: 'ellipsis' }}>
                      {isTrans ? 'Mythical Immortal' : 'Budi · Galaxy ×1'}
                    </div>
                    <div style={{ height: 5, marginTop: 6, borderRadius: radius > 6 ? 99 : 1, background: isTrans ? 'rgba(0,0,0,0.45)' : 'rgba(128,128,128,0.25)', overflow: 'hidden' }}>
                      <div style={{ width: '62%', height: '100%', background: `linear-gradient(90deg, ${accent}, ${accent2})` }} />
                    </div>
                  </div>
                </div>

                <div style={{ padding: 10, display: 'flex', flexDirection: 'column', gap: 6, flex: 1 }}>
                  <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', gap: 6 }}>
                    <strong style={{ fontSize: 13, lineHeight: 1.2 }}>{lang === 'en' ? theme.nameEn : theme.nameId}</strong>
                    <div style={{ display: 'flex', gap: 3, flexShrink: 0 }}>
                      {theme.swatches.map((hex) => (
                        <span
                          key={hex}
                          style={{
                            width: 11,
                            height: 11,
                            borderRadius: 999,
                            background: hex,
                            border: '1px solid rgba(0,0,0,0.22)',
                          }}
                        />
                      ))}
                    </div>
                  </div>
                  <p
                    style={{
                      fontSize: 11,
                      color: 'var(--text-secondary)',
                      lineHeight: 1.35,
                      flex: 1,
                      display: '-webkit-box',
                      WebkitLineClamp: 2,
                      WebkitBoxOrient: 'vertical',
                      overflow: 'hidden',
                    }}
                  >
                    {lang === 'en' ? theme.descEn : theme.descId}
                  </p>
                  <button
                    id={`apply-theme-${theme.id}`}
                    className={`btn btn-sm ${isActive ? '' : 'btn-primary'}`}
                    disabled={saving}
                    onClick={() => void applyGlobal(theme.id)}
                  >
                    {isActive
                      ? lang === 'en'
                        ? '✓ Active'
                        : '✓ Aktif'
                      : lang === 'en'
                        ? 'Apply All'
                        : 'Pakai Semua'}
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
