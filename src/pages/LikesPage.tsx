import { useState } from 'react';
import { api, API_BASE, overlayBaseUrl } from '../api';
import { PreviewBox } from '../components/PreviewBox';
import { t } from '../i18n';
import type { AppConfig, Language, LikesOverlayConfig } from '../types';

interface Props {
  lang: Language;
  config: AppConfig;
  likeCount: number;
  onSaveConfig: (next: AppConfig) => Promise<void>;
  notify: (msg: string) => void;
}

export function LikesPage({ lang, config, likeCount, onSaveConfig, notify }: Props) {
  const [draft, setDraft] = useState<LikesOverlayConfig>({
    ...config.likes,
    show_top_likers: config.likes.show_top_likers ?? true,
    top_likers_count: config.likes.top_likers_count ?? 5,
  });
  const [saving, setSaving] = useState(false);
  const [simulating, setSimulating] = useState(false);
  const [simUsers, setSimUsers] = useState(Math.max(5, config.likes.top_likers_count ?? 5));

  const patch = (p: Partial<LikesOverlayConfig>) => setDraft((prev) => ({ ...prev, ...p }));

  async function save() {
    setSaving(true);
    try {
      await onSaveConfig({ ...config, likes: draft });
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

  return (
    <div className="page-inner">
      <div className="grid-split">
        <div className="card stack">
          <div className="card-header" style={{ marginBottom: 4 }}>
            <div className="card-title">{t(lang, 'style_card')}</div>
            <button className="btn btn-primary" onClick={save} disabled={saving}>
              {saving ? t(lang, 'saving') : t(lang, 'save')}
            </button>
          </div>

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
                <option value="top">{lang === 'en' ? 'Top (Grow Down)' : 'Atas (Melar ke Bawah)'}</option>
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
        </div>

        <div className="stack">
          <PreviewBox
            lang={lang}
            title="Likes Overlay Preview"
            src={`${API_BASE}/overlay/likes`}
            openUrl={`${overlayBaseUrl(config.server_port)}/overlay/likes`}
            height={draft.show_top_likers ? 490 : 240}
          />
          <div className="card stack">
            <div className="card-title">{t(lang, 'likes_manual_title')}</div>
            <div className="stat-value">{likeCount.toLocaleString('en-US')}</div>
            <div className="btn-row">
              <button className="btn" onClick={() => void api.adjustLikes(10)}>+10</button>
              <button className="btn" onClick={() => void api.adjustLikes(100)}>+100</button>
              <button className="btn" onClick={() => void api.adjustLikes(1000)}>+1,000</button>
              <button className="btn" onClick={() => void api.adjustLikes(-100)}>-100</button>
              <button className="btn btn-danger" onClick={() => void api.resetLikes()}>{t(lang, 'reset')}</button>
            </div>
            <div style={{ borderTop: '1px solid var(--border)', paddingTop: 12, marginTop: 4 }} className="stack">
              <div className="btn-row" style={{ alignItems: 'center', justifyContent: 'space-between' }}>
                <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
                  <label className="label" htmlFor="sim-likers-count" style={{ margin: 0 }}>
                    {lang === 'en' ? 'Simulated Users' : 'Jumlah Orang'}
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
                  className="btn btn-primary"
                  disabled={simulating}
                  onClick={() => void runMultiSim()}
                >
                  {simulating ? '...' : `♥ ${t(lang, 'likes_sim_multi')}`}
                </button>
              </div>
              <div className="hint">
                {lang === 'en'
                  ? 'Simulated likers show on the overlay for testing and auto-clear when you Reset or connect to a real TikTok Live stream.'
                  : 'Data simulasi tampil di overlay untuk tes dan otomatis dibersihkan saat Reset atau saat tersambung ke TikTok Live asli.'}
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
