import { useState } from 'react';
import { api, API_BASE, overlayBaseUrl } from '../api';
import { PreviewBox } from '../components/PreviewBox';
import { t } from '../i18n';
import type { AppConfig, Language, MlbbOverlayConfig, MlbbState } from '../types';

interface Props {
  lang: Language;
  config: AppConfig;
  mlbb: MlbbState;
  onSaveConfig: (next: AppConfig) => Promise<void>;
  notify: (msg: string) => void;
}

const MLBB_TIERS = [
  { id: 0, name: 'Warrior', hasDiv: true },
  { id: 1, name: 'Elite', hasDiv: true },
  { id: 2, name: 'Master', hasDiv: true },
  { id: 3, name: 'Grandmaster', hasDiv: true },
  { id: 4, name: 'Epic', hasDiv: true },
  { id: 5, name: 'Legend', hasDiv: true },
  { id: 6, name: 'Mythic', hasDiv: false },
  { id: 7, name: 'Mythical Honor', hasDiv: false },
  { id: 8, name: 'Mythical Glory', hasDiv: false },
  { id: 9, name: 'Mythical Immortal', hasDiv: false },
];

const DIVISIONS = ['V', 'IV', 'III', 'II', 'I'];

export function MlbbPage({ lang, config, mlbb, onSaveConfig, notify }: Props) {
  const [draft, setDraft] = useState<MlbbOverlayConfig>(config.mlbb);
  const [saving, setSaving] = useState(false);
  const [manualTier, setManualTier] = useState(mlbb.tier_id ?? 4);
  const [manualDiv, setManualDiv] = useState(mlbb.division || 'III');
  const [manualStars, setManualStars] = useState(mlbb.stars ?? 3);
  const [manualPeak, setManualPeak] = useState(mlbb.peak_tier_name || 'Mythic');
  const [starStep, setStarStep] = useState(1);

  const patch = (p: Partial<MlbbOverlayConfig>) => setDraft((prev) => ({ ...prev, ...p }));
  const tierObj = MLBB_TIERS.find((x) => x.id === manualTier) || MLBB_TIERS[4];

  async function save() {
    setSaving(true);
    try {
      await onSaveConfig({ ...config, mlbb: draft });
      notify(t(lang, 'saved'));
    } finally {
      setSaving(false);
    }
  }

  async function applyManual() {
    await api.manualMlbb({
      action: 'set',
      tier_id: manualTier,
      division: tierObj.hasDiv ? manualDiv : '',
      stars: manualStars,
      peak_tier_name: manualPeak,
    });
    notify(t(lang, 'saved'));
  }

  return (
    <div className="page-inner">
      <div className="grid-split">
        <div className="stack">
          <div className="card stack">
            <div className="card-header" style={{ marginBottom: 4 }}>
              <div>
                <div className="card-title">{lang === 'en' ? 'Mobile Legends (MLBB) Rank Overlay' : 'Overlay Rank Mobile Legends (MLBB)'}</div>
                <div className="card-desc">
                  {lang === 'en'
                    ? 'Customize nickname, Server ID, layout, and visible stats.'
                    : 'Atur nickname, Server ID, tampilan kartu, dan elemen bintang/Win-Lose.'}
                </div>
              </div>
              <button id="mlbb-save-btn" className="btn btn-primary" onClick={save} disabled={saving}>
                {saving ? t(lang, 'saving') : t(lang, 'save')}
              </button>
            </div>

            <div className="notice">
              {lang === 'en'
                ? 'Note: Mobile Legends does not offer a stable public rank API, so win/lose & star updates use quick buttons on the right panel (zero ban risk & instant).'
                : 'Catatan: Mobile Legends belum memiliki API rank publik resmi yang stabil, jadi update Win/Lose & bintang memakai tombol cepat di panel kanan (instan & 100% aman).'}
            </div>

            <div className="field-row">
              <div className="field">
                <label className="label">Nickname MLBB</label>
                <input className="input" value={draft.nickname} placeholder="Forminge" onChange={(e) => patch({ nickname: e.target.value })} />
              </div>
              <div className="field">
                <label className="label">Server ID</label>
                <input className="input input-mono" value={draft.server_id} placeholder="2048" onChange={(e) => patch({ server_id: e.target.value })} />
              </div>
            </div>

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
                  ['show_rank_icon', lang === 'en' ? 'Show Rank Crest' : 'Tampilkan Logo Rank'],
                  ['show_nickname', lang === 'en' ? 'Show Nickname / ID' : 'Tampilkan Nickname / ID'],
                  ['show_stars', lang === 'en' ? 'Show Stars (★)' : 'Tampilkan Bintang (★)'],
                  ['show_wl', lang === 'en' ? 'Show Win / Lose' : 'Tampilkan Win / Lose'],
                  ['show_net_stars', lang === 'en' ? 'Show Net Stars (±★)' : 'Tampilkan Net Bintang (±★)'],
                  ['show_peak', lang === 'en' ? 'Show Peak Rank' : 'Tampilkan Peak Rank'],
                ] as const
              ).map(([k, lbl]) => (
                <div className="switch-row" key={k}>
                  <span className="label">{lbl}</span>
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
            title="Mobile Legends Rank Preview"
            src={`${API_BASE}/overlay/mlbb`}
            openUrl={`${overlayBaseUrl(config.server_port)}/overlay/mlbb`}
            height={220}
          />
          <div className="card stack">
            <div className="card-title">{lang === 'en' ? 'Match & Star Controls' : 'Kontrol Cepat Win/Lose & Bintang'}</div>
            <div className="field-row">
              <div className="field">
                <label className="label">{lang === 'en' ? 'Stars per match' : 'Bintang per match'}</label>
                <input className="input" type="number" min={1} max={10} value={starStep} onChange={(e) => setStarStep(Math.max(1, Number(e.target.value) || 1))} />
              </div>
              <div className="field">
                <label className="label">W / L / Net</label>
                <div className="stat-meta" style={{ fontSize: 16, fontWeight: 800, paddingTop: 6, color: '#111111' }}>
                  <span>{mlbb.session_wins}W</span> · <span>{mlbb.session_losses}L</span> (
                  {mlbb.session_star_delta > 0 ? `+${mlbb.session_star_delta}` : mlbb.session_star_delta} ★)
                </div>
              </div>
            </div>
            <div className="btn-row">
              <button id="mlbb-win-btn" className="btn btn-win" onClick={() => void api.manualMlbb({ action: 'win', stars: starStep })}>
                +1 Win (+{starStep} ★)
              </button>
              <button id="mlbb-loss-btn" className="btn btn-danger" onClick={() => void api.manualMlbb({ action: 'loss', stars: starStep })}>
                +1 Lose (-{starStep} ★)
              </button>
              <button className="btn btn-sm" onClick={() => void api.manualMlbb({ action: 'undo_win' })}>{t(lang, 'val_undo_win')}</button>
              <button className="btn btn-sm" onClick={() => void api.manualMlbb({ action: 'undo_loss' })}>{t(lang, 'val_undo_loss')}</button>
              <button className="btn btn-sm" onClick={() => void api.resetMlbbSession()}>{t(lang, 'val_reset_session')}</button>
            </div>

            <hr style={{ border: 0, borderTop: '1px solid var(--border-subtle)' }} />

            <div
              style={{
                display: 'grid',
                gridTemplateColumns: tierObj.hasDiv ? '1.8fr 0.7fr 0.9fr' : '1.9fr 1fr',
                gap: 12,
              }}
            >
              <div className="field">
                <label className="label">Rank Tier</label>
                <select className="select" value={manualTier} onChange={(e) => setManualTier(Number(e.target.value))}>
                  {MLBB_TIERS.map((ti) => (
                    <option key={ti.id} value={ti.id}>{ti.name}</option>
                  ))}
                </select>
              </div>
              {tierObj.hasDiv && (
                <div className="field">
                  <label className="label">{lang === 'en' ? 'Division' : 'Divisi'}</label>
                  <select className="select" value={manualDiv} onChange={(e) => setManualDiv(e.target.value)}>
                    {DIVISIONS.map((d) => (
                      <option key={d} value={d}>{d}</option>
                    ))}
                  </select>
                </div>
              )}
              <div className="field">
                <label className="label">{lang === 'en' ? 'Stars (★)' : 'Bintang (★)'}</label>
                <input className="input" type="number" min={0} max={9999} value={manualStars} onChange={(e) => setManualStars(Math.max(0, Number(e.target.value) || 0))} />
              </div>
            </div>
            <div className="field">
              <label className="label">Peak Rank</label>
              <input className="input" value={manualPeak} placeholder="Mythical Glory" onChange={(e) => setManualPeak(e.target.value)} />
            </div>
            <button id="mlbb-apply-rank-btn" className="btn" onClick={() => void applyManual()}>{t(lang, 'val_set_manual')}</button>
          </div>
        </div>
      </div>
    </div>
  );
}
