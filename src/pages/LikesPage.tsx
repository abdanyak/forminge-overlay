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
  const [draft, setDraft] = useState<LikesOverlayConfig>(config.likes);
  const [saving, setSaving] = useState(false);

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

          <div className="field-row">
            <div className="field">
              <label className="label">{t(lang, 'likes_bar_height')} ({draft.bar_height}px)</label>
              <input className="range" type="range" min={6} max={32} value={draft.bar_height} onChange={(e) => patch({ bar_height: Number(e.target.value) })} />
            </div>
            <div className="field">
              <label className="label">{t(lang, 'likes_position')}</label>
              <select className="select" value={draft.position} onChange={(e) => patch({ position: e.target.value })}>
                <option value="center">Center</option>
                <option value="top-left">Top Left</option>
                <option value="top-right">Top Right</option>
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
            height={240}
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
          </div>
        </div>
      </div>
    </div>
  );
}
