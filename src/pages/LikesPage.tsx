import { useState } from 'react';
import { api, API_BASE, overlayBaseUrl } from '../api';
import { PreviewBox } from '../components/PreviewBox';
import { t } from '../i18n';
import type {
  AppConfig,
  GoalItemConfig,
  GoalKey,
  GoalsConfig,
  Language,
  LikesOverlayConfig,
  RuntimeState,
} from '../types';

interface Props {
  lang: Language;
  config: AppConfig;
  likeCount: number;
  state: RuntimeState;
  onSaveConfig: (next: AppConfig) => Promise<void>;
  notify: (msg: string) => void;
}

const DEFAULT_GOALS: GoalsConfig = {
  likes: {
    title: 'TARGET LIKES',
    target: 10000,
    unit: 'Likes',
    accent_color: '#0ea5e9',
    use_theme_color: false,
    show_percent: true,
    bar_height: 26,
  },
  followers: {
    title: 'NEW FOLLOWERS',
    target: 200,
    unit: 'Followers',
    accent_color: '#0d9488',
    use_theme_color: false,
    show_percent: true,
    bar_height: 26,
  },
  shares: {
    title: 'TARGET SHARED',
    target: 10,
    unit: 'Shares',
    accent_color: '#f97316',
    use_theme_color: false,
    show_percent: true,
    bar_height: 26,
  },
  subscribers: {
    title: 'NEW SUBSCRIBERS',
    target: 100,
    unit: 'Subscribers',
    accent_color: '#9333ea',
    use_theme_color: false,
    show_percent: true,
    bar_height: 26,
  },
  coins: {
    title: 'TARGET COINS',
    target: 100,
    unit: 'Coins',
    accent_color: '#eab308',
    use_theme_color: false,
    show_percent: true,
    bar_height: 26,
  },
  viewers: {
    title: 'VIEWER COUNTS',
    target: 10,
    unit: 'Viewers',
    accent_color: '#1d4ed8',
    use_theme_color: false,
    show_percent: true,
    bar_height: 26,
  },
};

const GOAL_META: { key: GoalKey; labelId: string; labelEn: string }[] = [
  { key: 'followers', labelId: 'New Followers', labelEn: 'New Followers' },
  { key: 'shares', labelId: 'Shares', labelEn: 'Shares' },
  { key: 'subscribers', labelId: 'New Subscribers', labelEn: 'New Subscribers' },
  { key: 'coins', labelId: 'Coins', labelEn: 'Coins' },
  { key: 'viewers', labelId: 'Viewer Count', labelEn: 'Viewer Count' },
];

interface GoalThemeChrome {
  cardBg: string;
  countColor: string;
  border: string;
  radius: number;
  shadow: string;
  trackBg: string;
  trackBorder: string;
  trackRadius: number;
  barRadius: number;
  font: string;
  accent: string;
  barGrad: string;
  skew?: string;
  innerSkew?: string;
  transparent?: boolean;
}

const GOAL_THEME_MAP: Record<string, GoalThemeChrome> = {
  'flork-mono': {
    cardBg: '#ffffff',
    countColor: '#52525b',
    border: '2.5px solid #111111',
    radius: 12,
    shadow: '4px 4px 0 #111111',
    trackBg: '#e4e4e7',
    trackBorder: '2px solid #111111',
    trackRadius: 999,
    barRadius: 999,
    font: "'Plus Jakarta Sans', 'Segoe UI', system-ui, sans-serif",
    accent: '#111111',
    barGrad: 'repeating-linear-gradient(-45deg, #111111 0 8px, #3f3f46 8px 16px)',
  },
  'neon-cyber': {
    cardBg: '#070b18',
    countColor: '#bae6fd',
    border: '1.5px solid #22d3ee',
    radius: 4,
    shadow: '0 0 14px rgba(34,211,238,0.2)',
    trackBg: 'rgba(15,23,42,0.95)',
    trackBorder: '1px solid rgba(34,211,238,0.45)',
    trackRadius: 3,
    barRadius: 2,
    font: "'JetBrains Mono', 'Cascadia Code', monospace",
    accent: '#22d3ee',
    barGrad: 'repeating-linear-gradient(90deg, #22d3ee 0 10px, #070b18 10px 13px)',
  },
  'pastel-anime': {
    cardBg: '#fff4f8',
    countColor: '#86198f',
    border: '2px solid #f9a8d4',
    radius: 20,
    shadow: '0 6px 16px rgba(236,72,153,0.16)',
    trackBg: '#fce7f3',
    trackBorder: '0',
    trackRadius: 999,
    barRadius: 999,
    font: "'Nunito', 'Plus Jakarta Sans', sans-serif",
    accent: '#ec4899',
    barGrad: 'linear-gradient(90deg, #f472b6, #c084fc, #93c5fd)',
  },
  'manga-shonen': {
    cardBg: '#fafafa',
    countColor: '#27272a',
    border: '2.5px solid #0a0a0a',
    radius: 2,
    shadow: '5px 5px 0 #dc2626',
    trackBg: '#18181b',
    trackBorder: '2px solid #0a0a0a',
    trackRadius: 2,
    barRadius: 0,
    font: "'Bahnschrift', 'Plus Jakarta Sans', sans-serif",
    accent: '#dc2626',
    barGrad: 'repeating-linear-gradient(-55deg, #dc2626 0 10px, #f59e0b 10px 18px)',
    skew: 'skewX(-3deg)',
    innerSkew: 'skewX(3deg)',
  },
  'eva-mecha': {
    cardBg: '#110a1f',
    countColor: '#ddd6fe',
    border: '2px solid #84cc16',
    radius: 0,
    shadow: '0 0 12px rgba(168,85,247,0.28)',
    trackBg: '#090612',
    trackBorder: '1px solid #84cc16',
    trackRadius: 0,
    barRadius: 0,
    font: "'JetBrains Mono', 'Cascadia Code', monospace",
    accent: '#f97316',
    barGrad: 'repeating-linear-gradient(-45deg, #f97316 0 9px, #84cc16 9px 14px, #0b0714 14px 17px)',
  },
  'ghibli-botanical': {
    cardBg: '#fbf6ec',
    countColor: '#4a3b2c',
    border: '2px solid #5f7f67',
    radius: 14,
    shadow: '0 6px 16px rgba(63,106,79,0.16)',
    trackBg: '#efe5d2',
    trackBorder: '0',
    trackRadius: 999,
    barRadius: 999,
    font: "'Palatino Linotype', 'Georgia', serif",
    accent: '#3f6a4f',
    barGrad: 'linear-gradient(90deg, #3f6a4f, #6b9a72, #c9a86a)',
  },
  'bc-asta': {
    cardBg: '#141114',
    countColor: '#e7e5e4',
    border: '2px solid #dc2626',
    radius: 2,
    shadow: '0 0 14px rgba(220,38,38,0.28)',
    trackBg: '#090708',
    trackBorder: '1px solid rgba(220,38,38,0.55)',
    trackRadius: 2,
    barRadius: 1,
    font: "'Plus Jakarta Sans', 'Bahnschrift', sans-serif",
    accent: '#ef4444',
    barGrad: 'repeating-linear-gradient(-60deg, #dc2626 0 10px, #7f1d1d 10px 15px, #141114 15px 19px)',
  },
  'bc-yuno': {
    cardBg: '#f2fbf7',
    countColor: '#115e4b',
    border: '2px solid #10b981',
    radius: 12,
    shadow: '0 6px 16px rgba(16,185,129,0.2)',
    trackBg: '#d8f3e6',
    trackBorder: '0',
    trackRadius: 999,
    barRadius: 999,
    font: "'Plus Jakarta Sans', 'Segoe UI', sans-serif",
    accent: '#059669',
    barGrad: 'linear-gradient(90deg, #059669, #34d399, #d4af37)',
  },
  'bc-yami': {
    cardBg: '#08050f',
    countColor: '#e9d5ff',
    border: '2px solid #eab308',
    radius: 4,
    shadow: '0 0 14px rgba(147,51,234,0.3)',
    trackBg: '#030206',
    trackBorder: '1px solid rgba(234,179,8,0.45)',
    trackRadius: 999,
    barRadius: 999,
    font: "'Plus Jakarta Sans', 'Segoe UI', sans-serif",
    accent: '#eab308',
    barGrad: 'linear-gradient(90deg, #581c87, #a855f7, #eab308)',
  },
  'transparent-minimal': {
    cardBg: 'transparent',
    countColor: '#111111',
    border: '0',
    radius: 0,
    shadow: 'none',
    trackBg: 'rgba(0,0,0,0.42)',
    trackBorder: '1px solid rgba(255,255,255,0.4)',
    trackRadius: 999,
    barRadius: 999,
    font: "'Plus Jakarta Sans', 'Segoe UI', sans-serif",
    accent: '#f59e0b',
    barGrad: 'linear-gradient(90deg, #f59e0b, #fde047)',
    transparent: true,
  },
};

function isBrightHex(hex: string): boolean {
  const clean = hex.replace('#', '').trim();
  if (clean.length < 6) return false;
  const r = parseInt(clean.slice(0, 2), 16) || 0;
  const g = parseInt(clean.slice(2, 4), 16) || 0;
  const b = parseInt(clean.slice(4, 6), 16) || 0;
  return (r * 299 + g * 587 + b * 114) / 1000 > 180;
}

function mergeGoals(raw?: GoalsConfig): GoalsConfig {
  return {
    likes: { ...DEFAULT_GOALS.likes, ...(raw?.likes || {}) },
    followers: { ...DEFAULT_GOALS.followers, ...(raw?.followers || {}) },
    shares: { ...DEFAULT_GOALS.shares, ...(raw?.shares || {}) },
    subscribers: { ...DEFAULT_GOALS.subscribers, ...(raw?.subscribers || {}) },
    coins: { ...DEFAULT_GOALS.coins, ...(raw?.coins || {}) },
    viewers: { ...DEFAULT_GOALS.viewers, ...(raw?.viewers || {}) },
  };
}

function getGoalCurrent(key: GoalKey, st: RuntimeState, likeCount: number): number {
  switch (key) {
    case 'likes': return likeCount;
    case 'followers': return st.counters?.follows ?? 0;
    case 'shares': return st.counters?.shares ?? 0;
    case 'subscribers': return st.counters?.subscribes ?? 0;
    case 'coins': return st.counters?.diamonds ?? 0;
    case 'viewers': return st.viewer_count ?? 0;
  }
}

export function LikesPage({ lang, config, likeCount, state, onSaveConfig, notify }: Props) {
  const en = lang === 'en';
  const [goalsDraft, setGoalsDraft] = useState<GoalsConfig>(() => mergeGoals(config.goals));
  const [selectedGoal, setSelectedGoal] = useState<GoalKey | null>(null);
  const [savingGoal, setSavingGoal] = useState(false);

  const [showClassicLikes, setShowClassicLikes] = useState(false);
  const [draft, setDraft] = useState<LikesOverlayConfig>({
    ...config.likes,
    show_top_likers: config.likes.show_top_likers ?? true,
    top_likers_count: config.likes.top_likers_count ?? 5,
  });
  const [saving, setSaving] = useState(false);
  const [simulating, setSimulating] = useState(false);
  const [simUsers, setSimUsers] = useState(Math.max(5, config.likes.top_likers_count ?? 5));

  const patch = (p: Partial<LikesOverlayConfig>) => setDraft((prev) => ({ ...prev, ...p }));
  const patchGoal = (key: GoalKey, p: Partial<GoalItemConfig>) =>
    setGoalsDraft((prev) => ({ ...prev, [key]: { ...prev[key], ...p } }));

  const theme = GOAL_THEME_MAP[config.themes?.global || 'flork-mono'] || GOAL_THEME_MAP['flork-mono'];
  const baseUrl = overlayBaseUrl(config.server_port);

  async function saveGoals(nextGoals: GoalsConfig = goalsDraft) {
    setSavingGoal(true);
    try {
      await onSaveConfig({ ...config, goals: nextGoals });
      notify(t(lang, 'saved'));
    } finally {
      setSavingGoal(false);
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

  async function save() {
    setSaving(true);
    try {
      await onSaveConfig({ ...config, likes: draft, goals: goalsDraft });
      notify(t(lang, 'saved'));
    } finally {
      setSaving(false);
    }
  }

  async function runMultiSim() {
    setSimulating(true);
    try {
      await api.simulateMultiLikes({
        users_count: Math.max(1, Math.min(12, simUsers)),
        min_likes: 30,
        max_likes: 480,
      });
      notify(t(lang, 'likes_sim_multi_done'));
    } catch (e) {
      notify(e instanceof Error ? e.message : String(e));
    } finally {
      setSimulating(false);
    }
  }

  const editing = selectedGoal ? goalsDraft[selectedGoal] : null;
  const editingMeta = selectedGoal ? GOAL_META.find((m) => m.key === selectedGoal) : null;

  const likesUrl = `${baseUrl}/overlay/likes`;
  const goalsAllUrl = `${baseUrl}/overlay/goals`;
  const likesRatio = Math.min(1, Math.max(0, likeCount) / Math.max(1, draft.goal || 10000));
  const likesPct = Math.min(100, Math.floor((Math.max(0, likeCount) / Math.max(1, draft.goal || 10000)) * 100));

  return (
    <div className="page-inner" style={{ maxWidth: 1520 }}>
      <div className="card" style={{ display: 'flex', flexWrap: 'wrap', alignItems: 'center', justifyContent: 'space-between', gap: 12, padding: '12px 16px' }}>
        <div>
          <div className="card-title" style={{ fontSize: 14 }}>
            {en ? 'Unified Goals Overlay (5-in-1)' : 'Overlay Goals Gabungan (5-in-1)'}
          </div>
          <div className="card-desc">
            {en
              ? 'Use 1 URL for all enabled Goals below (auto-fit height). Toggle each Goal ON/OFF here or in Canvas Overlay.'
              : 'Cukup 1 URL untuk semua Goal aktif di bawah (tinggi otomatis pas tanpa area bolong). Atur ON/OFF tiap Goal di sini atau di Canvas Overlay.'}
          </div>
        </div>
        <div className="url-row" style={{ gap: 8, maxWidth: 520, flex: '1 1 320px' }}>
          <span className="url-label" style={{ minWidth: 58 }}>Goals</span>
          <span className="url-code" title={goalsAllUrl}>{goalsAllUrl}</span>
          <button className="btn btn-sm" onClick={() => void copyUrl(goalsAllUrl)}>
            {en ? 'Copy' : 'Salin'}
          </button>
          <a className="btn btn-sm" href={goalsAllUrl} target="_blank" rel="noreferrer" style={{ textDecoration: 'none' }}>
            {en ? 'Open' : 'Buka'}
          </a>
        </div>
      </div>

      <div className="goals-grid">
        {/* Slot #1: Classic Like Counter (always keeps /overlay/likes link & Copy button visible) */}
        <div
          className="card stack"
          style={{
            gap: 12,
            borderColor: showClassicLikes ? '#09090b' : undefined,
          }}
        >
          <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', gap: 8 }}>
            <div className="card-title">Like Counter</div>
            <span className="pill" style={{ fontSize: 10.5, fontWeight: 700 }}>
              {en ? 'Top N + Bar' : 'Top N + Bar'}
            </span>
          </div>

          <div className="goal-checker">
            <div
              style={{
                background: theme.cardBg,
                border: theme.border,
                borderRadius: theme.radius,
                boxShadow: theme.shadow,
                padding: '13px 16px 15px',
                fontFamily: theme.font,
                transform: theme.skew,
              }}
            >
              <div
                style={{
                  display: 'flex',
                  alignItems: 'baseline',
                  justifyContent: 'space-between',
                  gap: 10,
                  marginBottom: 9,
                  transform: theme.innerSkew,
                }}
              >
                <span
                  style={{
                    fontWeight: 900,
                    fontSize: 15,
                    letterSpacing: '0.03em',
                    textTransform: 'uppercase',
                    color: theme.accent,
                    whiteSpace: 'nowrap',
                    overflow: 'hidden',
                    textOverflow: 'ellipsis',
                  }}
                >
                  {draft.title || 'LIKE GOAL'}
                </span>
                <span
                  style={{
                    fontWeight: 800,
                    fontSize: 14,
                    color: theme.countColor,
                    fontVariantNumeric: 'tabular-nums',
                    whiteSpace: 'nowrap',
                    flexShrink: 0,
                  }}
                >
                  {likeCount.toLocaleString('en-US')} / {Math.max(1, draft.goal || 10000).toLocaleString('en-US')} {en ? 'likes' : 'tap'}
                </span>
              </div>

              <div
                style={{
                  position: 'relative',
                  width: '100%',
                  height: 24,
                  borderRadius: theme.trackRadius,
                  background: theme.trackBg,
                  border: theme.trackBorder,
                  overflow: 'hidden',
                  transform: theme.innerSkew,
                }}
              >
                <div
                  style={{
                    position: 'relative',
                    height: '100%',
                    width: `${(likesRatio * 100).toFixed(2)}%`,
                    borderRadius: theme.barRadius,
                    background: theme.barGrad,
                    display: 'flex',
                    alignItems: 'center',
                    justifyContent: 'flex-end',
                    transition: 'width 280ms ease',
                  }}
                >
                  {likeCount > 0 && (
                    <span
                      style={{
                        fontWeight: 900,
                        fontSize: 12,
                        lineHeight: 1,
                        color: likesRatio < 0.14 ? theme.countColor : '#ffffff',
                        padding: likesRatio < 0.14 ? 0 : '0 10px',
                        position: likesRatio < 0.14 ? 'absolute' : 'static',
                        left: likesRatio < 0.14 ? 'calc(100% + 6px)' : undefined,
                        textShadow: likesRatio < 0.14 ? 'none' : '0 1px 2px rgba(0,0,0,0.45)',
                        whiteSpace: 'nowrap',
                      }}
                    >
                      {likesPct}%
                    </span>
                  )}
                </div>
              </div>
            </div>
          </div>

          <div className="url-row" style={{ gap: 8 }}>
            <span className="url-label" style={{ minWidth: 48 }}>Overlay</span>
            <span className="url-code" title={likesUrl}>{likesUrl}</span>
            <button className="btn btn-sm" onClick={() => void copyUrl(likesUrl)}>
              {t(lang, 'copy')}
            </button>
            <a className="btn btn-sm" href={likesUrl} target="_blank" rel="noreferrer" style={{ textDecoration: 'none' }}>
              {t(lang, 'open')}
            </a>
            <button
              className={`btn btn-sm ${showClassicLikes ? 'btn-primary' : ''}`}
              onClick={() => setShowClassicLikes((v) => !v)}
            >
              {showClassicLikes ? (en ? 'Close' : 'Tutup') : (en ? 'Configure' : 'Atur')}
            </button>
          </div>
        </div>

        {GOAL_META.map((meta) => {
          const item = goalsDraft[meta.key];
          const current = Math.max(0, getGoalCurrent(meta.key, state, likeCount));
          const target = Math.max(1, Number(item.target) || 1);
          const ratio = Math.min(1, current / target);
          const pct = Math.min(100, Math.floor((current / target) * 100));
          const accent = item.use_theme_color ? theme.accent : item.accent_color;
          const barBg = item.use_theme_color ? theme.barGrad : item.accent_color;
          const url = `${baseUrl}/overlay/goals/${meta.key}`;
          const isEditing = selectedGoal === meta.key;

          return (
            <div
              className="card stack"
              key={meta.key}
              style={{
                gap: 12,
                borderColor: isEditing ? '#09090b' : undefined,
              }}
            >
              <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', gap: 8 }}>
                <div className="card-title">{en ? meta.labelEn : meta.labelId}</div>
                <label
                  style={{ display: 'inline-flex', alignItems: 'center', gap: 7, cursor: 'pointer', fontSize: 11, fontWeight: 700, color: item.enabled !== false ? '#09090b' : '#71717a' }}
                  title={en ? 'Include in unified /overlay/goals' : 'Tampilkan di overlay /overlay/goals'}
                >
                  <span>{item.enabled !== false ? 'ON' : 'OFF'}</span>
                  <span className="switch">
                    <input
                      type="checkbox"
                      checked={item.enabled !== false}
                      onChange={async (e) => {
                        const checked = e.target.checked;
                        const nextGoals: GoalsConfig = {
                          ...goalsDraft,
                          [meta.key]: { ...item, enabled: checked },
                        };
                        setGoalsDraft(nextGoals);
                        await onSaveConfig({ ...config, goals: nextGoals });
                        notify(`${en ? meta.labelEn : meta.labelId}: ${checked ? 'ON' : 'OFF'}`);
                      }}
                    />
                    <span className="switch-track" />
                  </span>
                </label>
              </div>

              <div className="goal-checker">
                <div
                  style={{
                    background: theme.cardBg,
                    border: theme.border,
                    borderRadius: theme.radius,
                    boxShadow: theme.shadow,
                    padding: '13px 16px 15px',
                    fontFamily: theme.font,
                    transform: theme.skew,
                  }}
                >
                  <div
                    style={{
                      display: 'flex',
                      alignItems: 'baseline',
                      justifyContent: 'space-between',
                      gap: 10,
                      marginBottom: 9,
                      transform: theme.innerSkew,
                    }}
                  >
                    <span
                      style={{
                        fontWeight: 900,
                        fontSize: 15,
                        letterSpacing: '0.03em',
                        textTransform: 'uppercase',
                        color: accent,
                        whiteSpace: 'nowrap',
                        overflow: 'hidden',
                        textOverflow: 'ellipsis',
                      }}
                    >
                      {item.title}
                    </span>
                    <span
                      style={{
                        fontWeight: 800,
                        fontSize: 14,
                        color: theme.countColor,
                        fontVariantNumeric: 'tabular-nums',
                        whiteSpace: 'nowrap',
                        flexShrink: 0,
                      }}
                    >
                      {current.toLocaleString('en-US')} / {target.toLocaleString('en-US')} {item.unit}
                    </span>
                  </div>

                  <div
                    style={{
                      position: 'relative',
                      width: '100%',
                      height: Math.max(16, Math.min(40, item.bar_height || 26)),
                      borderRadius: theme.trackRadius,
                      background: theme.trackBg,
                      border: theme.trackBorder,
                      overflow: 'hidden',
                      transform: theme.innerSkew,
                    }}
                  >
                    <div
                      style={{
                        position: 'relative',
                        height: '100%',
                        width: `${(ratio * 100).toFixed(2)}%`,
                        borderRadius: theme.barRadius,
                        background: barBg,
                        display: 'flex',
                        alignItems: 'center',
                        justifyContent: 'flex-end',
                        transition: 'width 280ms ease',
                      }}
                    >
                      {item.show_percent && current > 0 && (
                        <span
                          style={{
                            fontWeight: 900,
                            fontSize: 12.5,
                            lineHeight: 1,
                            color:
                              ratio < 0.14
                                ? theme.countColor
                                : !item.use_theme_color && isBrightHex(accent)
                                ? '#111111'
                                : '#ffffff',
                            padding: ratio < 0.14 ? 0 : '0 10px',
                            position: ratio < 0.14 ? 'absolute' : 'static',
                            left: ratio < 0.14 ? 'calc(100% + 6px)' : undefined,
                            textShadow:
                              ratio < 0.14 || (!item.use_theme_color && isBrightHex(accent))
                                ? 'none'
                                : '0 1px 2px rgba(0,0,0,0.45)',
                            whiteSpace: 'nowrap',
                          }}
                        >
                          {pct}%
                        </span>
                      )}
                    </div>
                  </div>
                </div>
              </div>

              <div className="url-row" style={{ gap: 8 }}>
                <span className="url-label" style={{ minWidth: 48 }}>Overlay</span>
                <span className="url-code" title={url}>{url}</span>
                <button className="btn btn-sm" onClick={() => void copyUrl(url)}>
                  {t(lang, 'copy')}
                </button>
                <button
                  className={`btn btn-sm ${isEditing ? 'btn-primary' : ''}`}
                  onClick={() => setSelectedGoal(isEditing ? null : meta.key)}
                >
                  {isEditing ? (en ? 'Close' : 'Tutup') : 'Customize'}
                </button>
              </div>
            </div>
          );
        })}
      </div>

      {selectedGoal && editing && editingMeta && (
        <div className="card stack">
          <div className="card-header" style={{ flexWrap: 'wrap', gap: 10 }}>
            <div>
              <div className="card-title">
                Customize • {en ? editingMeta.labelEn : editingMeta.labelId}
              </div>
              <div className="card-desc">
                {en
                  ? 'Changes apply live to the Browser Source overlay after clicking Save.'
                  : 'Perubahan langsung diterapkan ke Browser Source overlay setelah klik Simpan.'}
              </div>
            </div>
            <div className="btn-row">
              <button className="btn btn-sm" onClick={() => setSelectedGoal(null)}>
                {en ? 'Close' : 'Tutup'}
              </button>
              <button className="btn btn-primary btn-sm" disabled={savingGoal} onClick={() => void saveGoals()}>
                {savingGoal ? t(lang, 'saving') : t(lang, 'save')}
              </button>
            </div>
          </div>

          <div className="field-row-3">
            <div className="field">
              <label className="label">{en ? 'Title' : 'Judul'}</label>
              <input
                className="input"
                value={editing.title}
                onChange={(e) => patchGoal(selectedGoal, { title: e.target.value })}
              />
            </div>
            <div className="field">
              <label className="label">{en ? 'Target' : 'Target'}</label>
              <input
                className="input input-mono"
                type="number"
                min={1}
                value={editing.target}
                onChange={(e) =>
                  patchGoal(selectedGoal, { target: Math.max(1, Number(e.target.value) || 1) })
                }
              />
            </div>
            <div className="field">
              <label className="label">Unit</label>
              <input
                className="input"
                value={editing.unit}
                onChange={(e) => patchGoal(selectedGoal, { unit: e.target.value })}
              />
            </div>
          </div>

          <div className="field-row-3">
            <div className="field">
              <label className="label">{en ? 'Accent Color' : 'Warna Aksen'}</label>
              <div className="color-input-wrap">
                <input
                  className="color-swatch"
                  type="color"
                  value={editing.accent_color}
                  onChange={(e) => patchGoal(selectedGoal, { accent_color: e.target.value })}
                />
                <input
                  className="input input-mono"
                  value={editing.accent_color}
                  onChange={(e) => patchGoal(selectedGoal, { accent_color: e.target.value })}
                />
              </div>
            </div>
            <div className="field">
              <label className="label">{en ? 'Bar Height' : 'Tinggi Bar'} ({editing.bar_height}px)</label>
              <input
                className="range"
                type="range"
                min={14}
                max={48}
                value={editing.bar_height}
                onChange={(e) => patchGoal(selectedGoal, { bar_height: Number(e.target.value) })}
              />
            </div>
            <div className="field" style={{ justifyContent: 'flex-end', gap: 10 }}>
              <label style={{ display: 'flex', alignItems: 'center', gap: 8, cursor: 'pointer', fontSize: 12.5, fontWeight: 600 }}>
                <input
                  type="checkbox"
                  checked={editing.use_theme_color}
                  onChange={(e) => patchGoal(selectedGoal, { use_theme_color: e.target.checked })}
                />
                <span>{en ? 'Follow Active Theme Color' : 'Ikuti Warna Tema Aktif'}</span>
              </label>
              <label style={{ display: 'flex', alignItems: 'center', gap: 8, cursor: 'pointer', fontSize: 12.5, fontWeight: 600 }}>
                <input
                  type="checkbox"
                  checked={editing.show_percent}
                  onChange={(e) => patchGoal(selectedGoal, { show_percent: e.target.checked })}
                />
                <span>{en ? 'Show Percentage (%)' : 'Tampilkan Persentase (%)'}</span>
              </label>
            </div>
          </div>

          <div className="btn-row" style={{ borderTop: '1px solid var(--border-color)', paddingTop: 12 }}>
            <span className="label" style={{ margin: 0, alignSelf: 'center', marginRight: 6 }}>
              {en ? 'Manual Test:' : 'Tes Manual:'}
            </span>
            <button className="btn btn-sm" onClick={() => void api.adjustGoal(selectedGoal, 1)}>+1</button>
            <button className="btn btn-sm" onClick={() => void api.adjustGoal(selectedGoal, 10)}>+10</button>
            <button className="btn btn-sm" onClick={() => void api.adjustGoal(selectedGoal, 100)}>+100</button>
            <button className="btn btn-sm" onClick={() => void api.adjustGoal(selectedGoal, 1000)}>+1,000</button>
            <button className="btn btn-sm" onClick={() => void api.adjustGoal(selectedGoal, -10)}>-10</button>
            <button className="btn btn-sm btn-danger" onClick={() => void api.resetGoal(selectedGoal)}>
              {t(lang, 'reset')}
            </button>
          </div>
        </div>
      )}

      {/* Collapsible Classic Like Counter & Top N Likers (/overlay/likes) */}
      <div className="card stack">
        <div className="card-header" style={{ marginBottom: 0 }}>
          <div>
            <div className="card-title">
              {en ? 'Classic Like Counter & Top N Likers' : 'Like Counter Klasik & Top N Likers'}
            </div>
            <div className="card-desc">
              {en
                ? 'Preserves /overlay/likes with Top N leaderboard and multi-liker simulator.'
                : 'Tetap menjaga /overlay/likes lengkap dengan leaderboard Top N dan simulasi banyak orang.'}
            </div>
          </div>
          <button className="btn btn-sm" onClick={() => setShowClassicLikes((v) => !v)}>
            {showClassicLikes ? (en ? 'Hide' : 'Sembunyikan') : (en ? 'Configure' : 'Atur')}
          </button>
        </div>

        {showClassicLikes && (
          <div className="grid-split" style={{ marginTop: 12 }}>
            <div className="stack">
              <div className="field-row">
                <div className="field">
                  <label className="label">{t(lang, 'likes_heading')}</label>
                  <input className="input" value={draft.title} onChange={(e) => patch({ title: e.target.value })} />
                </div>
                <div className="field">
                  <label className="label">{t(lang, 'likes_goal')}</label>
                  <input
                    className="input"
                    type="number"
                    min={1}
                    value={draft.goal}
                    onChange={(e) => patch({ goal: Math.max(1, Number(e.target.value) || 1) })}
                  />
                </div>
              </div>

              <div className="field-row-3">
                <div className="field">
                  <label className="label">{t(lang, 'accent_color')}</label>
                  <div className="color-input-wrap">
                    <input className="color-swatch" type="color" value={draft.accent_color} onChange={(e) => patch({ accent_color: e.target.value })} />
                    <input className="input input-mono" value={draft.accent_color} onChange={(e) => patch({ accent_color: e.target.value })} />
                  </div>
                </div>
                <div className="field">
                  <label className="label">{t(lang, 'bg_color')}</label>
                  <div className="color-input-wrap">
                    <input className="color-swatch" type="color" value={draft.bg_color} onChange={(e) => patch({ bg_color: e.target.value })} />
                    <input className="input input-mono" value={draft.bg_color} onChange={(e) => patch({ bg_color: e.target.value })} />
                  </div>
                </div>
                <div className="field">
                  <label className="label">{t(lang, 'text_color')}</label>
                  <div className="color-input-wrap">
                    <input className="color-swatch" type="color" value={draft.text_color} onChange={(e) => patch({ text_color: e.target.value })} />
                    <input className="input input-mono" value={draft.text_color} onChange={(e) => patch({ text_color: e.target.value })} />
                  </div>
                </div>
              </div>

              <div className="field-row-3">
                <div className="field">
                  <label className="label">{t(lang, 'bg_opacity')} ({Math.round(draft.bg_opacity * 100)}%)</label>
                  <input className="range" type="range" min={0} max={1} step={0.02} value={draft.bg_opacity} onChange={(e) => patch({ bg_opacity: Number(e.target.value) })} />
                </div>
                <div className="field">
                  <label className="label">{t(lang, 'font_size')} ({draft.font_size}px)</label>
                  <input className="range" type="range" min={16} max={44} value={draft.font_size} onChange={(e) => patch({ font_size: Number(e.target.value) })} />
                </div>
                <div className="field">
                  <label className="label">{t(lang, 'border_radius')} ({draft.border_radius}px)</label>
                  <input className="range" type="range" min={0} max={36} value={draft.border_radius} onChange={(e) => patch({ border_radius: Number(e.target.value) })} />
                </div>
              </div>

              <div className="field-row-3">
                <div className="field">
                  <label className="label">{t(lang, 'likes_bar_height')} ({draft.bar_height}px)</label>
                  <input className="range" type="range" min={6} max={32} value={draft.bar_height} onChange={(e) => patch({ bar_height: Number(e.target.value) })} />
                </div>
                <div className="field">
                  <label className="label">{t(lang, 'likes_top_count')}</label>
                  <input
                    id="likes-top-count"
                    className="input input-mono"
                    type="number"
                    min={1}
                    max={10}
                    value={draft.top_likers_count}
                    onChange={(e) => {
                      const v = Math.max(1, Math.min(10, Number(e.target.value) || 5));
                      patch({ top_likers_count: v });
                      setSimUsers((prev) => Math.max(prev, v));
                    }}
                  />
                </div>
                <div className="field">
                  <label className="label">{t(lang, 'likes_position')}</label>
                  <select className="select" value={draft.position} onChange={(e) => patch({ position: e.target.value })}>
                    <option value="top">{en ? 'Top (Grow Down)' : 'Atas (Melar ke Bawah)'}</option>
                    <option value="top-left">Top Left</option>
                    <option value="top-right">Top Right</option>
                    <option value="center">Center</option>
                    <option value="bottom-left">Bottom Left</option>
                    <option value="bottom-right">Bottom Right</option>
                  </select>
                </div>
              </div>

              <div>
                {(
                  [
                    ['show_goal_bar', 'likes_show_bar'],
                    ['show_viewer_count', 'likes_show_viewers'],
                    ['show_recent_liker', 'likes_show_recent'],
                    ['show_top_likers', 'likes_show_top'],
                    ['heart_particles', 'likes_particles'],
                  ] as const
                ).map(([k, lk]) => (
                  <div className="switch-row" key={k}>
                    <span className="label">{t(lang, lk)}</span>
                    <label className="switch">
                      <input type="checkbox" checked={draft[k]} onChange={(e) => patch({ [k]: e.target.checked })} />
                      <span className="switch-track" />
                    </label>
                  </div>
                ))}
              </div>

              <div className="btn-row">
                <button className="btn btn-primary" onClick={save} disabled={saving}>
                  {saving ? t(lang, 'saving') : t(lang, 'save')}
                </button>
              </div>
            </div>

            <div className="stack">
              <PreviewBox
                lang={lang}
                title="Likes Overlay Preview"
                src={`${API_BASE}/overlay/likes`}
                openUrl={`${baseUrl}/overlay/likes`}
                height={draft.show_top_likers ? 440 : 220}
              />
              <div className="btn-row" style={{ alignItems: 'center', justifyContent: 'space-between' }}>
                <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
                  <label className="label" htmlFor="sim-likers-count" style={{ margin: 0 }}>
                    {en ? 'Simulated Users' : 'Jumlah Orang'}
                  </label>
                  <input
                    id="sim-likers-count"
                    className="input input-mono"
                    type="number"
                    min={1}
                    max={12}
                    style={{ width: 68 }}
                    value={simUsers}
                    onChange={(e) => setSimUsers(Math.max(1, Math.min(12, Number(e.target.value) || 5)))}
                  />
                </div>
                <button
                  id="likes-sim-multi-btn"
                  className="btn btn-primary btn-sm"
                  disabled={simulating}
                  onClick={() => void runMultiSim()}
                >
                  {simulating ? '...' : `♥ ${t(lang, 'likes_sim_multi')}`}
                </button>
              </div>
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
