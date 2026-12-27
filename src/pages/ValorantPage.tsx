import { useState } from 'react';
import { api, API_BASE, overlayBaseUrl } from '../api';
import { PreviewBox } from '../components/PreviewBox';
import { t } from '../i18n';
import type { AppConfig, Language, ValorantOverlayConfig, ValorantState } from '../types';

interface Props {
  lang: Language;
  config: AppConfig;
  valorant: ValorantState;
  onSaveConfig: (next: AppConfig) => Promise<void>;
  notify: (msg: string) => void;
}

const RANKS: Array<{ id: number; name: string }> = [
  { id: 0, name: 'Unranked' },
  { id: 3, name: 'Iron 1' }, { id: 4, name: 'Iron 2' }, { id: 5, name: 'Iron 3' },
  { id: 6, name: 'Bronze 1' }, { id: 7, name: 'Bronze 2' }, { id: 8, name: 'Bronze 3' },
  { id: 9, name: 'Silver 1' }, { id: 10, name: 'Silver 2' }, { id: 11, name: 'Silver 3' },
  { id: 12, name: 'Gold 1' }, { id: 13, name: 'Gold 2' }, { id: 14, name: 'Gold 3' },
  { id: 15, name: 'Platinum 1' }, { id: 16, name: 'Platinum 2' }, { id: 17, name: 'Platinum 3' },
  { id: 18, name: 'Diamond 1' }, { id: 19, name: 'Diamond 2' }, { id: 20, name: 'Diamond 3' },
  { id: 21, name: 'Ascendant 1' }, { id: 22, name: 'Ascendant 2' }, { id: 23, name: 'Ascendant 3' },
  { id: 24, name: 'Immortal 1' }, { id: 25, name: 'Immortal 2' }, { id: 26, name: 'Immortal 3' },
  { id: 27, name: 'Radiant' },
];

export function ValorantPage({ lang, config, valorant, onSaveConfig, notify }: Props) {
  const [draft, setDraft] = useState<ValorantOverlayConfig>(config.valorant);
  const [saving, setSaving] = useState(false);
  const [refreshing, setRefreshing] = useState(false);
  const [rrDelta, setRrDelta] = useState(18);
  const [manualRankId, setManualRankId] = useState(valorant.tier_id || 15);
  const [manualRR, setManualRR] = useState(valorant.rr || 45);

  const patch = (p: Partial<ValorantOverlayConfig>) => setDraft((prev) => ({ ...prev, ...p }));

  async function save() {
    setSaving(true);
    try {
      await onSaveConfig({ ...config, valorant: draft });
      notify(t(lang, 'saved'));
    } finally {
      setSaving(false);
    }
  }

  async function refresh() {
    setRefreshing(true);
    try {
      await onSaveConfig({ ...config, valorant: draft });
      await api.refreshValorant();
    } catch (e) {
      notify(e instanceof Error ? e.message : String(e));
    } finally {
      setRefreshing(false);
    }
  }

  async function applyManualRank() {
    const found = RANKS.find((r) => r.id === manualRankId) || RANKS[0];
    await api.manualValorant({ action: 'set', tier_id: found.id, tier_name: found.name, rr: manualRR });
    notify(t(lang, 'saved'));
  }

  return (
    <div className="page-inner">
      <div className="grid-split">
        <div className="stack">
          <div className="card stack">
            <div className="card-header" style={{ marginBottom: 4 }}>
              <div className="card-title">{t(lang, 'val_title')}</div>
              <div className="btn-row">
                <button className="btn" onClick={refresh} disabled={refreshing}>
                  {refreshing ? '...' : t(lang, 'val_refresh_now')}
                </button>
                <button className="btn btn-primary" onClick={save} disabled={saving}>
                  {saving ? t(lang, 'saving') : t(lang, 'save')}
                </button>
              </div>
            </div>

            {valorant.last_error && <div className="notice warn">{valorant.last_error}</div>}

            <div className="field-row">
              <div className="field">
                <label className="label">{t(lang, 'val_riot_name')}</label>
                <input className="input" value={draft.riot_name} placeholder="Forminge" onChange={(e) => patch({ riot_name: e.target.value })} />
              </div>
              <div className="field">
                <label className="label">{t(lang, 'val_riot_tag')}</label>
                <input className="input input-mono" value={draft.riot_tag} placeholder="ID01" onChange={(e) => patch({ riot_tag: e.target.value })} />
              </div>
            </div>

            <div className="field-row-3">
              <div className="field">
                <label className="label">{t(lang, 'val_region')}</label>
                <select className="select" value={draft.region} onChange={(e) => patch({ region: e.target.value })}>
                  <option value="ap">AP (Asia-Pacific / ID)</option>
                  <option value="na">NA</option>
                  <option value="eu">EU</option>
                  <option value="kr">KR</option>
                  <option value="latam">LATAM</option>
                  <option value="br">BR</option>
                </select>
              </div>
              <div className="field">
                <label className="label">{t(lang, 'val_platform')}</label>
                <select className="select" value={draft.platform} onChange={(e) => patch({ platform: e.target.value })}>
                  <option value="pc">PC</option>
                  <option value="console">Console</option>
                </select>
              </div>
              <div className="field">
                <label className="label">{t(lang, 'val_poll_interval')}</label>
                <input className="input" type="number" min={30} max={3600} value={draft.poll_interval_secs} onChange={(e) => patch({ poll_interval_secs: Number(e.target.value) || 90 })} />
              </div>
            </div>

            <div className="field">
              <label className="label">{t(lang, 'val_api_key')}</label>
              <input className="input input-mono" type="password" value={draft.api_key} placeholder="HDEV-..." onChange={(e) => patch({ api_key: e.target.value })} />
              <span className="hint">{t(lang, 'val_api_key_hint')}</span>
            </div>

            <div className="switch-row">
              <span className="label">{t(lang, 'val_auto_poll')}</span>
              <label className="switch">
                <input type="checkbox" checked={draft.auto_poll} onChange={(e) => patch({ auto_poll: e.target.checked })} />
                <span className="switch-track" />
              </label>
            </div>
            <div className="switch-row">
              <span className="label">{t(lang, 'val_auto_track')}</span>
              <label className="switch">
                <input type="checkbox" checked={draft.auto_track_session} onChange={(e) => patch({ auto_track_session: e.target.checked })} />
                <span className="switch-track" />
              </label>
            </div>
          </div>

          <div className="card stack">
            <div className="card-title">{t(lang, 'style_card')}</div>
            <div className="field-row-3">
              <div className="field">
                <label className="label">{t(lang, 'val_layout')}</label>
                <select className="select" value={draft.layout} onChange={(e) => patch({ layout: e.target.value })}>
                  <option value="card">Card</option>
                  <option value="compact">Compact</option>
                  <option value="pill">Pill</option>
                </select>
              </div>
              <div className="field">
                <label className="label">{t(lang, 'accent_color')}</label>
                <div className="color-input-wrap">
                  <input className="color-swatch" type="color" value={draft.accent_color} onChange={(e) => patch({ accent_color: e.target.value })} />
                  <input className="input input-mono" value={draft.accent_color} onChange={(e) => patch({ accent_color: e.target.value })} />
                </div>
              </div>
              <div className="field">
                <label className="label">{t(lang, 'bg_opacity')} ({Math.round(draft.bg_opacity * 100)}%)</label>
                <input className="range" type="range" min={0} max={1} step={0.02} value={draft.bg_opacity} onChange={(e) => patch({ bg_opacity: Number(e.target.value) })} />
              </div>
            </div>

            <div className="field">
              <label className="label">{t(lang, 'font_size')} ({draft.font_size}px)</label>
              <input className="range" type="range" min={16} max={36} value={draft.font_size} onChange={(e) => patch({ font_size: Number(e.target.value) })} />
            </div>

            <div className="grid-2">
              {(
                [
                  ['show_rank_icon', 'val_show_icon'],
                  ['show_riot_id', 'val_show_id'],
                  ['show_rr_bar', 'val_show_rr_bar'],
                  ['show_wl', 'val_show_wl'],
                  ['show_net_rr', 'val_show_net'],
                  ['show_peak', 'val_show_peak'],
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
        </div>

        <div className="stack">
          <PreviewBox
            lang={lang}
            title="Valorant Rank Preview"
            src={`${API_BASE}/overlay/valorant`}
            openUrl={`${overlayBaseUrl(config.server_port)}/overlay/valorant`}
            height={220}
          />
          <div className="card stack">
            <div className="card-title">{t(lang, 'val_manual_card')}</div>
            <div className="field-row">
              <div className="field">
                <label className="label">{t(lang, 'val_rr_change')}</label>
                <input className="input" type="number" min={1} max={100} value={rrDelta} onChange={(e) => setRrDelta(Math.max(1, Number(e.target.value) || 18))} />
              </div>
              <div className="field">
                <label className="label">W / L / Net</label>
                <div className="stat-meta" style={{ fontSize: 16, fontWeight: 800, paddingTop: 6, color: '#111111' }}>
                  <span>{valorant.session_wins}W</span> ·{' '}
                  <span>{valorant.session_losses}L</span>{' '}
                  ({valorant.session_rr_delta > 0 ? `+${valorant.session_rr_delta}` : valorant.session_rr_delta} RR)
                </div>
              </div>
            </div>
            <div className="btn-row">
              <button className="btn btn-win" onClick={() => void api.manualValorant({ action: 'win', rr_delta: rrDelta })}>
                {t(lang, 'val_add_win')} (+{rrDelta})
              </button>
              <button className="btn btn-danger" onClick={() => void api.manualValorant({ action: 'loss', rr_delta: -rrDelta })}>
                {t(lang, 'val_add_loss')} (-{rrDelta})
              </button>
              <button className="btn btn-sm" onClick={() => void api.manualValorant({ action: 'undo_win' })}>{t(lang, 'val_undo_win')}</button>
              <button className="btn btn-sm" onClick={() => void api.manualValorant({ action: 'undo_loss' })}>{t(lang, 'val_undo_loss')}</button>
              <button className="btn btn-sm" onClick={() => void api.resetValorantSession()}>{t(lang, 'val_reset_session')}</button>
            </div>

            <hr style={{ border: 0, borderTop: '1px solid var(--border-subtle)' }} />

            <div className="field-row">
              <div className="field">
                <label className="label">Rank</label>
                <select className="select" value={manualRankId} onChange={(e) => setManualRankId(Number(e.target.value))}>
                  {RANKS.map((r) => (
                    <option key={r.id} value={r.id}>{r.name}</option>
                  ))}
                </select>
              </div>
              <div className="field">
                <label className="label">RR</label>
                <input className="input" type="number" min={0} max={999} value={manualRR} onChange={(e) => setManualRR(Math.max(0, Number(e.target.value) || 0))} />
              </div>
            </div>
            <button className="btn" onClick={() => void applyManualRank()}>{t(lang, 'val_set_manual')}</button>
          </div>
        </div>
      </div>
    </div>
  );
}
