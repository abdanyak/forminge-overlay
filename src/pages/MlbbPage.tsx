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
  { id: 0, name: 'Warrior', hasDiv: true, maxStars: 3, divs: ['III', 'II', 'I'] },
  { id: 1, name: 'Elite', hasDiv: true, maxStars: 4, divs: ['IV', 'III', 'II', 'I'] },
  { id: 2, name: 'Master', hasDiv: true, maxStars: 4, divs: ['IV', 'III', 'II', 'I'] },
  { id: 3, name: 'Grandmaster', hasDiv: true, maxStars: 5, divs: ['V', 'IV', 'III', 'II', 'I'] },
  { id: 4, name: 'Epic', hasDiv: true, maxStars: 5, divs: ['V', 'IV', 'III', 'II', 'I'] },
  { id: 5, name: 'Legend', hasDiv: true, maxStars: 5, divs: ['V', 'IV', 'III', 'II', 'I'] },
  { id: 6, name: 'Mythic', hasDiv: false, maxStars: 9999, divs: [] as string[] },
  { id: 7, name: 'Mythical Honor', hasDiv: false, maxStars: 9999, divs: [] as string[] },
  { id: 8, name: 'Mythical Glory', hasDiv: false, maxStars: 9999, divs: [] as string[] },
  { id: 9, name: 'Mythical Immortal', hasDiv: false, maxStars: 9999, divs: [] as string[] },
];

export function MlbbPage({ lang, config, mlbb, onSaveConfig, notify }: Props) {
  const [draft, setDraft] = useState<MlbbOverlayConfig>(config.mlbb);
  const [saving, setSaving] = useState(false);
  const [manualTier, setManualTier] = useState(mlbb.tier_id ?? 9);
  const [manualDiv, setManualDiv] = useState(mlbb.division || 'III');
  const [manualStars, setManualStars] = useState(mlbb.stars ?? 0);
  const [manualPeak, setManualPeak] = useState(mlbb.peak_tier_name || 'Mythical Immortal');
  const [starStep, setStarStep] = useState(1);
  const [otpCode, setOtpCode] = useState('');
  const [otpBusy, setOtpBusy] = useState<'send' | 'login' | 'sync' | 'logout' | null>(null);
  const [otpFeedback, setOtpFeedback] = useState<{ text: string; err: boolean } | null>(null);

  const patch = (p: Partial<MlbbOverlayConfig>) => setDraft((prev) => ({ ...prev, ...p }));
  const tierObj = MLBB_TIERS.find((x) => x.id === manualTier) || MLBB_TIERS[9];

  async function handleSendOtp() {
    setOtpBusy('send');
    setOtpFeedback(null);
    try {
      const res = await api.sendMlbbOtp(draft.role_id || '', draft.server_id || '');
      setOtpFeedback({ text: res.message, err: false });
      notify(res.message);
    } catch (e) {
      const msg = e instanceof Error ? e.message : String(e);
      setOtpFeedback({ text: msg, err: true });
      notify(msg);
    } finally {
      setOtpBusy(null);
    }
  }

  async function handleLoginOtp() {
    setOtpBusy('login');
    setOtpFeedback(null);
    try {
      const res = await api.loginMlbbOtp(draft.role_id || '', draft.server_id || '', otpCode.trim());
      setOtpCode('');
      setOtpFeedback({
        text: res.mlbb.sync_message || (lang === 'en' ? 'Signed in & synced!' : 'Login & sinkron berhasil!'),
        err: false,
      });
      notify(lang === 'en' ? 'MLBB account synced!' : 'Akun MLBB tersinkron!');
    } catch (e) {
      const msg = e instanceof Error ? e.message : String(e);
      setOtpFeedback({ text: msg, err: true });
      notify(msg);
    } finally {
      setOtpBusy(null);
    }
  }

  async function handleSyncNow() {
    setOtpBusy('sync');
    setOtpFeedback(null);
    try {
      const res = await api.syncMlbb();
      setOtpFeedback({
        text: res.mlbb.sync_message || 'Sinkron selesai.',
        err: res.mlbb.sync_status === 'error',
      });
    } catch (e) {
      const msg = e instanceof Error ? e.message : String(e);
      setOtpFeedback({ text: msg, err: true });
    } finally {
      setOtpBusy(null);
    }
  }

  async function handleLogoutOtp() {
    setOtpBusy('logout');
    setOtpFeedback(null);
    try {
      await api.logoutMlbb();
      setOtpFeedback({
        text: lang === 'en' ? 'Logged out from MLBB.' : 'Berhasil logout dari sesi MLBB.',
        err: false,
      });
    } finally {
      setOtpBusy(null);
    }
  }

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
    const safeStars = tierObj.hasDiv ? Math.min(tierObj.maxStars, Math.max(0, manualStars)) : Math.max(0, manualStars);
    const safeDiv = tierObj.hasDiv ? (tierObj.divs.includes(manualDiv) ? manualDiv : tierObj.divs[0]) : '';
    setManualStars(safeStars);
    setManualDiv(safeDiv);
    await api.manualMlbb({
      action: 'set',
      tier_id: manualTier,
      division: safeDiv,
      stars: safeStars,
      peak_tier_name: manualPeak,
    });
    notify(t(lang, 'saved'));
  }

  async function applyPresetGold() {
    const nextMlbb: MlbbOverlayConfig = {
      ...draft,
      bg_color: '#0e1526',
      text_color: '#ffffff',
      accent_color: '#f5c84b',
      border_radius: 18,
      bg_opacity: 0.96,
    };
    setDraft(nextMlbb);
    await onSaveConfig({ ...config, mlbb: nextMlbb });
    notify(lang === 'en' ? 'Applied Dark Gold preset to MLBB' : 'Preset Gelap Emas diterapkan ke MLBB');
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
                    ? 'Customize nickname, Server ID, star target 1000+, font, scale, and visible stats.'
                    : 'Atur nickname, Server ID, target bintang 1000+, font, skala, dan tampilan kartu.'}
                </div>
              </div>
              <div className="btn-row">
                <button className="btn btn-sm" onClick={() => void applyPresetGold()}>
                  {lang === 'en' ? 'Preset: Dark Gold' : 'Preset: Gelap Emas'}
                </button>
                <button id="mlbb-save-btn" className="btn btn-primary" onClick={save} disabled={saving}>
                  {saving ? t(lang, 'saving') : t(lang, 'save')}
                </button>
              </div>
            </div>

            <div className="notice">
              {lang === 'en'
                ? 'Sign in with a 4-digit in-game MLBB Mail OTP (no password!) to auto-sync nickname, rank, stars & peak. Honest note: Moonton still closed battlereport/* (match history & auto W/L, error 10407) on June 30, 2026 — use +1 Win/+1 Lose for session W/L. Data from Rone Arena API. Game data © Moonton.'
                : 'Login pakai kode OTP 4 digit dari Mail in-game MLBB (tanpa password!) untuk sinkron otomatis Nickname, Rank, Bintang & Peak. Info jujur: riwayat match & W/L otomatis (battlereport/*) masih ditutup Moonton (error 10407) sejak 30 Juni 2026 — pakai tombol +1 Win/+1 Lose untuk W/L sesi. Data from Rone Arena API. Game data © Moonton.'}
            </div>

            <div className="field-row-3">
              <div className="field">
                <label className="label">Nickname MLBB</label>
                <input className="input" value={draft.nickname} placeholder="Forminge" onChange={(e) => patch({ nickname: e.target.value })} />
              </div>
              <div className="field">
                <label className="label">Server ID</label>
                <input className="input input-mono" value={draft.server_id} placeholder="2048" onChange={(e) => patch({ server_id: e.target.value })} />
              </div>
              <div className="field">
                <label className="label">{lang === 'en' ? 'Star Target (Mythic+)' : 'Target Bintang (Mythic+)'}</label>
                <input className="input input-mono" type="number" min={1} max={100000} value={draft.target_stars ?? 1000} onChange={(e) => patch({ target_stars: Math.max(1, Number(e.target.value) || 1000) })} />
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

            <div className="field-row">
              <div className="field">
                <label className="label">{t(lang, 'font_size')} ({draft.font_size}px)</label>
                <input className="range" type="range" min={14} max={48} value={draft.font_size} onChange={(e) => patch({ font_size: Number(e.target.value) })} />
              </div>
              <div className="field">
                <label className="label">{lang === 'en' ? 'Scale' : 'Skala'} ({Math.round((draft.scale ?? 1) * 100)}%)</label>
                <input className="range" type="range" min={0.5} max={2.5} step={0.05} value={draft.scale ?? 1} onChange={(e) => patch({ scale: Number(e.target.value) })} />
              </div>
            </div>

            <div className="grid-2">
              {(
                [
                  ['show_rank_icon', lang === 'en' ? 'Show Rank Crest' : 'Tampilkan Logo Rank'],
                  ['show_nickname', lang === 'en' ? 'Show Nickname / ID' : 'Tampilkan Nickname / ID'],
                  ['show_stars', lang === 'en' ? 'Show Stars (★)' : 'Tampilkan Bintang (★)'],
                  ['show_star_target', lang === 'en' ? 'Show Star Target' : 'Tampilkan Target Bintang'],
                  ['show_star_bar', lang === 'en' ? 'Show Star Progress Bar' : 'Tampilkan Bar Bintang'],
                  ['show_wl', lang === 'en' ? 'Show Win / Lose' : 'Tampilkan Win / Lose'],
                  ['show_net_stars', lang === 'en' ? 'Show Net Stars (±★)' : 'Tampilkan Net Bintang (±★)'],
                  ['show_peak', lang === 'en' ? 'Show Peak Rank' : 'Tampilkan Peak Rank'],
                ] as const
              ).map(([k, lbl]) => (
                <div className="switch-row" key={k}>
                  <span className="label">{lbl}</span>
                  <label className="switch">
                    <input type="checkbox" checked={Boolean(draft[k] ?? true)} onChange={(e) => patch({ [k]: e.target.checked })} />
                    <span className="switch-track" />
                  </label>
                </div>
              ))}
            </div>
          </div>

          <div className="card stack">
            <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: 8, flexWrap: 'wrap' }}>
              <div>
                <div className="card-title">{lang === 'en' ? 'MLBB Account Login (In-Game Mail OTP)' : 'Login Akun MLBB (Kode OTP Mail In-Game)'}</div>
                <div className="card-desc">
                  {lang === 'en'
                    ? 'No password requested or stored. 4-digit code is sent straight to your MLBB in-game mail (valid 5 mins).'
                    : 'Tanpa password. Kode 4 digit dikirim langsung ke Mail dalam game MLBB (berlaku 5 menit).'}
                </div>
              </div>
              <span className="status-badge">
                <span className="dot" style={{ background: mlbb.auth_logged_in ? '#16a34a' : '#71717a' }} />
                <span>{mlbb.auth_logged_in ? (lang === 'en' ? 'LOGGED IN' : 'TERHUBUNG') : (lang === 'en' ? 'LOGGED OUT' : 'BELUM LOGIN')}</span>
              </span>
            </div>

            <div className="field-row-3">
              <div className="field">
                <label className="label">Game ID (Role ID)</label>
                <input className="input input-mono" value={draft.role_id || ''} placeholder="123456789" onChange={(e) => patch({ role_id: e.target.value })} />
              </div>
              <div className="field">
                <label className="label">Server ID (Zone ID)</label>
                <input className="input input-mono" value={draft.server_id || ''} placeholder="2048" onChange={(e) => patch({ server_id: e.target.value })} />
              </div>
              <div className="field">
                <label className="label">{lang === 'en' ? '4-Digit OTP Code' : 'Kode OTP 4 Digit'}</label>
                <input
                  className="input input-mono"
                  maxLength={4}
                  value={otpCode}
                  placeholder="1234"
                  onChange={(e) => setOtpCode(e.target.value.replace(/\D/g, '').slice(0, 4))}
                />
              </div>
            </div>

            <div className="btn-row" style={{ flexWrap: 'wrap' }}>
              <button className="btn btn-sm" disabled={otpBusy !== null} onClick={() => void handleSendOtp()}>
                {otpBusy === 'send' ? '...' : lang === 'en' ? '1. Send OTP to Mail' : '1. Kirim Kode OTP'}
              </button>
              <button className="btn btn-sm btn-primary" disabled={otpBusy !== null || otpCode.length !== 4} onClick={() => void handleLoginOtp()}>
                {otpBusy === 'login' ? '...' : lang === 'en' ? '2. Login & Sync' : '2. Login & Sinkron'}
              </button>
              <button className="btn btn-sm" disabled={otpBusy !== null} onClick={() => void handleSyncNow()}>
                {otpBusy === 'sync' ? '...' : lang === 'en' ? 'Sync Profile Now' : 'Sinkron Sekarang'}
              </button>
              {mlbb.auth_logged_in && (
                <button className="btn btn-sm btn-danger" disabled={otpBusy !== null} onClick={() => void handleLogoutOtp()}>
                  {otpBusy === 'logout' ? '...' : 'Logout'}
                </button>
              )}
            </div>

            {(otpFeedback?.text || mlbb.sync_message) && (
              <div style={{ fontSize: 11.5, lineHeight: 1.4, color: otpFeedback?.err || mlbb.sync_status === 'error' ? '#dc2626' : '#3f3f46' }}>
                {otpFeedback?.text || mlbb.sync_message}
              </div>
            )}

            <div className="field" style={{ paddingTop: 4, borderTop: '1px solid var(--border-subtle)' }}>
              <label className="label">{lang === 'en' ? 'Optional Custom JSON Bridge URL' : 'URL Sync JSON Kustom (opsional)'}</label>
              <input
                className="input input-mono"
                value={draft.sync_url || ''}
                placeholder="https://.../mlbb?id={role_id}&server={server_id}"
                onChange={(e) => patch({ sync_url: e.target.value })}
              />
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
                <select className="select" value={manualTier} onChange={(e) => {
                  const nextId = Number(e.target.value);
                  const nextTier = MLBB_TIERS.find((x) => x.id === nextId) || MLBB_TIERS[9];
                  setManualTier(nextId);
                  if (nextTier.hasDiv) {
                    if (!nextTier.divs.includes(manualDiv)) setManualDiv(nextTier.divs[0]);
                    if (manualStars > nextTier.maxStars) setManualStars(nextTier.maxStars);
                  }
                }}>
                  {MLBB_TIERS.map((ti) => (
                    <option key={ti.id} value={ti.id}>{ti.name}</option>
                  ))}
                </select>
              </div>
              {tierObj.hasDiv && (
                <div className="field">
                  <label className="label">{lang === 'en' ? 'Division' : 'Divisi'}</label>
                  <select className="select" value={manualDiv} onChange={(e) => setManualDiv(e.target.value)}>
                    {tierObj.divs.map((d) => (
                      <option key={d} value={d}>{d}</option>
                    ))}
                  </select>
                </div>
              )}
              <div className="field">
                <label className="label">{tierObj.hasDiv ? `${lang === 'en' ? 'Stars' : 'Bintang'} (0-${tierObj.maxStars})` : (lang === 'en' ? 'Stars (★)' : 'Bintang (★)')}</label>
                <input className="input" type="number" min={0} max={tierObj.maxStars} value={manualStars} onChange={(e) => setManualStars(Math.max(0, Math.min(tierObj.maxStars, Number(e.target.value) || 0)))} />
              </div>
            </div>
            {tierObj.hasDiv && (
              <div className="hint">
                {lang === 'en'
                  ? `Warrior max 3★, Elite/Master max 4★, Grandmaster–Legend max 5★ per division (auto promotes on +1 Win).`
                  : `Warrior maks 3★, Elite/Master maks 4★, Grandmaster–Legend maks 5★ per divisi (naik/turun divisi otomatis saat +1 Win/Lose).`}
              </div>
            )}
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
