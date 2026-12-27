import { useEffect, useRef, useState } from 'react';
import { api, API_BASE, overlayBaseUrl } from '../api';
import { GiftPicker } from '../components/GiftPicker';
import { PreviewBox } from '../components/PreviewBox';
import { t } from '../i18n';
import type {
  AlertEventRule,
  AlertKind,
  AlertsOverlayConfig,
  AppConfig,
  CustomGiftRule,
  Language,
  TikTokGiftItem,
} from '../types';

interface Props {
  lang: Language;
  config: AppConfig;
  onSaveConfig: (next: AppConfig) => Promise<void>;
  notify: (msg: string) => void;
}

const KINDS: AlertKind[] = ['join', 'follow', 'share', 'gift'];

function makeCustomRule(): CustomGiftRule {
  return {
    id: `${Date.now()}-${Math.random().toString(36).slice(2, 7)}`,
    enabled: true,
    gift_name: 'Rose',
    match_mode: 'exact',
    template: 'WAH! {user} mengirim {count}× {gift}!',
    accent_color: '#111111',
    duration_ms: 5500,
    animation: 'pop',
    sound_enabled: true,
    sound_volume: 0.85,
    sound_file: null,
    tts_enabled: true,
    tts_template: 'Terima kasih {user} sudah mengirim {count} {gift}!',
  };
}

export function AlertsPage({ lang, config, onSaveConfig, notify }: Props) {
  const [draft, setDraft] = useState<AlertsOverlayConfig>(config.alerts);
  const [active, setActive] = useState<AlertKind>('follow');
  const [saving, setSaving] = useState(false);
  const [uploading, setUploading] = useState<string | null>(null);
  const [gifts, setGifts] = useState<TikTokGiftItem[]>([]);
  const [giftSource, setGiftSource] = useState<string>('builtin');
  const [refreshingGifts, setRefreshingGifts] = useState(false);
  const fileRef = useRef<HTMLInputElement>(null);
  const cgFileRefs = useRef<Record<string, HTMLInputElement | null>>({});

  useEffect(() => {
    void api
      .getTikTokGifts()
      .then((cat) => {
        if (Array.isArray(cat.gifts)) setGifts(cat.gifts);
        if (cat.source) setGiftSource(cat.source);
      })
      .catch(() => {});
  }, []);

  async function refreshGiftsList() {
    setRefreshingGifts(true);
    try {
      const cat = await api.refreshTikTokGifts();
      setGifts(cat.gifts);
      setGiftSource(cat.source);
      notify(
        lang === 'en'
          ? `Updated ${cat.gifts.length} TikTok gifts!`
          : `Berhasil update ${cat.gifts.length} daftar gift TikTok!`
      );
    } catch (e) {
      notify(e instanceof Error ? e.message : String(e));
    } finally {
      setRefreshingGifts(false);
    }
  }

  const rule = draft[active];

  function patchGlobal(p: Partial<AlertsOverlayConfig>) {
    setDraft((prev) => ({ ...prev, ...p }));
  }

  function patchRule(p: Partial<AlertEventRule>) {
    setDraft((prev) => ({ ...prev, [active]: { ...prev[active], ...p } }));
  }

  function patchCustomGift(id: string, p: Partial<CustomGiftRule>) {
    setDraft((prev) => ({
      ...prev,
      custom_gifts: (prev.custom_gifts || []).map((g) => (g.id === id ? { ...g, ...p } : g)),
    }));
  }

  function addCustomGift() {
    setDraft((prev) => ({
      ...prev,
      custom_gifts: [...(prev.custom_gifts || []), makeCustomRule()],
    }));
  }

  function deleteCustomGift(id: string) {
    setDraft((prev) => ({
      ...prev,
      custom_gifts: (prev.custom_gifts || []).filter((g) => g.id !== id),
    }));
  }

  async function save() {
    setSaving(true);
    try {
      await onSaveConfig({ ...config, alerts: draft });
      notify(t(lang, 'saved'));
    } finally {
      setSaving(false);
    }
  }

  async function handleSoundUpload(file: File | undefined) {
    if (!file) return;
    setUploading(active);
    try {
      const res = await api.uploadAsset('sound', file);
      const next: AlertsOverlayConfig = {
        ...draft,
        [active]: { ...draft[active], sound_file: res.filename, sound_enabled: true },
      };
      setDraft(next);
      await onSaveConfig({ ...config, alerts: next });
      notify(t(lang, 'saved'));
    } catch (e) {
      notify(e instanceof Error ? e.message : String(e));
    } finally {
      setUploading(null);
      if (fileRef.current) fileRef.current.value = '';
    }
  }

  async function handleCustomGiftSoundUpload(id: string, file: File | undefined) {
    if (!file) return;
    setUploading(id);
    try {
      const res = await api.uploadAsset('sound', file);
      const next: AlertsOverlayConfig = {
        ...draft,
        custom_gifts: (draft.custom_gifts || []).map((g) =>
          g.id === id ? { ...g, sound_file: res.filename, sound_enabled: true } : g
        ),
      };
      setDraft(next);
      await onSaveConfig({ ...config, alerts: next });
      notify(t(lang, 'saved'));
    } catch (e) {
      notify(e instanceof Error ? e.message : String(e));
    } finally {
      setUploading(null);
      const el = cgFileRefs.current[id];
      if (el) el.value = '';
    }
  }

  function playSoundUrl(url: string, volume: number) {
    const audio = new Audio(url);
    audio.volume = Math.max(0, Math.min(1, volume));
    void audio.play().catch(() => {});
  }

  function playPreviewSound() {
    const url = rule.sound_file
      ? `${API_BASE}/api/assets/${rule.sound_file}`
      : `${API_BASE}/api/sounds/default/${active}`;
    playSoundUrl(url, rule.sound_volume);
  }

  async function fireTest() {
    playPreviewSound();
    await api.fireSim({ event: active });
  }

  async function testCustomGift(cg: CustomGiftRule) {
    await onSaveConfig({ ...config, alerts: draft });
    const url = cg.sound_file
      ? `${API_BASE}/api/assets/${cg.sound_file}`
      : `${API_BASE}/api/sounds/default/gift`;
    if (cg.sound_enabled) playSoundUrl(url, cg.sound_volume);
    await api.fireSim({
      event: 'gift',
      gift_name: cg.gift_name.trim() || 'Rose',
      count: 1,
      diamonds: 100,
    });
  }

  const labelKey = (k: AlertKind) => `ev_${k}` as const;

  return (
    <div className="page-inner">
      <div className="grid-split">
        <div className="card stack">
          <div className="card-header" style={{ marginBottom: 4 }}>
            <div className="card-title">{t(lang, 'alerts_title')}</div>
            <button className="btn btn-primary" onClick={save} disabled={saving}>
              {saving ? t(lang, 'saving') : t(lang, 'save')}
            </button>
          </div>

          <div className="switch-row">
            <span className="label">{t(lang, 'alerts_master')}</span>
            <label className="switch">
              <input type="checkbox" checked={draft.enabled} onChange={(e) => patchGlobal({ enabled: e.target.checked })} />
              <span className="switch-track" />
            </label>
          </div>

          <div className="field-row-3">
            <div className="field">
              <label className="label">{t(lang, 'alerts_delay')}</label>
              <input className="input" type="number" min={0} max={10000} value={draft.delay_between_ms} onChange={(e) => patchGlobal({ delay_between_ms: Number(e.target.value) || 0 })} />
            </div>
            <div className="field">
              <label className="label">{t(lang, 'likes_position')}</label>
              <select className="select" value={draft.position} onChange={(e) => patchGlobal({ position: e.target.value })}>
                <option value="top">Top</option>
                <option value="center">Center</option>
                <option value="bottom">Bottom</option>
              </select>
            </div>
            <div className="field">
              <label className="label">{t(lang, 'font_size')} ({draft.font_size}px)</label>
              <input className="range" type="range" min={16} max={38} value={draft.font_size} onChange={(e) => patchGlobal({ font_size: Number(e.target.value) })} />
            </div>
          </div>

          <div className="field-row-3">
            <div className="field">
              <label className="label">{t(lang, 'bg_color')}</label>
              <div className="color-input-wrap">
                <input className="color-swatch" type="color" value={draft.bg_color} onChange={(e) => patchGlobal({ bg_color: e.target.value })} />
                <input className="input input-mono" value={draft.bg_color} onChange={(e) => patchGlobal({ bg_color: e.target.value })} />
              </div>
            </div>
            <div className="field">
              <label className="label">{t(lang, 'text_color')}</label>
              <div className="color-input-wrap">
                <input className="color-swatch" type="color" value={draft.text_color} onChange={(e) => patchGlobal({ text_color: e.target.value })} />
                <input className="input input-mono" value={draft.text_color} onChange={(e) => patchGlobal({ text_color: e.target.value })} />
              </div>
            </div>
            <div className="field">
              <label className="label">{t(lang, 'bg_opacity')} ({Math.round(draft.bg_opacity * 100)}%)</label>
              <input className="range" type="range" min={0} max={1} step={0.02} value={draft.bg_opacity} onChange={(e) => patchGlobal({ bg_opacity: Number(e.target.value) })} />
            </div>
          </div>

          <div className="switch-row">
            <span className="label">{t(lang, 'alerts_show_avatar')}</span>
            <label className="switch">
              <input type="checkbox" checked={draft.show_avatar} onChange={(e) => patchGlobal({ show_avatar: e.target.checked })} />
              <span className="switch-track" />
            </label>
          </div>

          <hr style={{ border: 0, borderTop: '1px solid var(--border-color)' }} />

          <div className="tabs">
            {KINDS.map((k) => (
              <button key={k} id={`alert-tab-${k}`} className={`tab-btn ${active === k ? 'active' : ''}`} onClick={() => setActive(k)}>
                {t(lang, labelKey(k))}
              </button>
            ))}
          </div>

          <div className="switch-row">
            <span className="label">{t(lang, 'alerts_event_enabled')}</span>
            <label className="switch">
              <input type="checkbox" checked={rule.enabled} onChange={(e) => patchRule({ enabled: e.target.checked })} />
              <span className="switch-track" />
            </label>
          </div>

          <div className="field">
            <label className="label">{t(lang, 'alerts_template')}</label>
            <input className="input" value={rule.template} onChange={(e) => patchRule({ template: e.target.value })} />
            <span className="hint">{t(lang, 'alerts_template_hint')}</span>
          </div>

          <div className="field-row-3">
            <div className="field">
              <label className="label">{t(lang, 'accent_color')}</label>
              <div className="color-input-wrap">
                <input className="color-swatch" type="color" value={rule.accent_color} onChange={(e) => patchRule({ accent_color: e.target.value })} />
                <input className="input input-mono" value={rule.accent_color} onChange={(e) => patchRule({ accent_color: e.target.value })} />
              </div>
            </div>
            <div className="field">
              <label className="label">{t(lang, 'alerts_duration')}</label>
              <input className="input" type="number" min={800} max={30000} step={200} value={rule.duration_ms} onChange={(e) => patchRule({ duration_ms: Number(e.target.value) || 4000 })} />
            </div>
            <div className="field">
              <label className="label">{t(lang, 'alerts_animation')}</label>
              <select className="select" value={rule.animation} onChange={(e) => patchRule({ animation: e.target.value })}>
                <option value="slide-up">Slide Up</option>
                <option value="slide-down">Slide Down</option>
                <option value="pop">Pop</option>
                <option value="fade">Fade</option>
              </select>
            </div>
          </div>

          {active === 'gift' && (
            <div className="field">
              <label className="label">{t(lang, 'alerts_min_diamonds')}</label>
              <input className="input" type="number" min={0} value={rule.min_diamonds} onChange={(e) => patchRule({ min_diamonds: Math.max(0, Number(e.target.value) || 0) })} />
            </div>
          )}

          <div className="switch-row">
            <span className="label">{t(lang, 'alerts_sound_enabled')}</span>
            <label className="switch">
              <input type="checkbox" checked={rule.sound_enabled} onChange={(e) => patchRule({ sound_enabled: e.target.checked })} />
              <span className="switch-track" />
            </label>
          </div>

          <div className="field">
            <label className="label">{t(lang, 'alerts_sound_volume')} ({Math.round(rule.sound_volume * 100)}%)</label>
            <input className="range" type="range" min={0} max={1} step={0.05} value={rule.sound_volume} onChange={(e) => patchRule({ sound_volume: Number(e.target.value) })} />
          </div>

          <div className="field">
            <label className="label">{t(lang, 'alerts_sound_custom')}</label>
            <div className="btn-row">
              <input
                ref={fileRef}
                type="file"
                accept=".mp3,.wav,.ogg,.m4a,audio/*"
                style={{ display: 'none' }}
                onChange={(e) => void handleSoundUpload(e.target.files?.[0])}
              />
              <button className="btn" disabled={uploading === active} onClick={() => fileRef.current?.click()}>
                {uploading === active ? '...' : t(lang, 'upload')}
              </button>
              <button className="btn" onClick={playPreviewSound}>▶ {t(lang, 'test')}</button>
              {rule.sound_file && (
                <button
                  className="btn btn-sm"
                  onClick={async () => {
                    const next = { ...draft, [active]: { ...draft[active], sound_file: null } };
                    setDraft(next);
                    await onSaveConfig({ ...config, alerts: next });
                  }}
                >
                  {t(lang, 'restore_default')}
                </button>
              )}
            </div>
            <span className="hint">
              {rule.sound_file ? `${t(lang, 'alerts_sound_using_custom')}: ${rule.sound_file}` : t(lang, 'alerts_sound_using_default')}
            </span>
          </div>

          <hr style={{ border: 0, borderTop: '1px solid var(--border-color)' }} />

          <div className="switch-row">
            <span className="label">{t(lang, 'alerts_tts_enabled')}</span>
            <label className="switch">
              <input type="checkbox" checked={rule.tts_enabled ?? false} onChange={(e) => patchRule({ tts_enabled: e.target.checked })} />
              <span className="switch-track" />
            </label>
          </div>
          {rule.tts_enabled && (
            <div className="field">
              <label className="label">{t(lang, 'alerts_tts_template')}</label>
              <input
                className="input"
                value={rule.tts_template || ''}
                placeholder={rule.template}
                onChange={(e) => patchRule({ tts_template: e.target.value })}
              />
              <span className="hint">{t(lang, 'alerts_tts_hint')}</span>
            </div>
          )}
        </div>

        <div className="stack">
          <PreviewBox
            lang={lang}
            title="Live Alerts Preview"
            src={`${API_BASE}/overlay/alerts?muted=1`}
            openUrl={`${overlayBaseUrl(config.server_port)}/overlay/alerts`}
            height={230}
          />
          <div className="card stack">
            <div className="btn-row">
              <button className="btn btn-primary" onClick={() => void fireTest()}>
                {t(lang, 'test')} {t(lang, labelKey(active))}
              </button>
              <button className="btn" onClick={() => void api.skipAlert()}>{t(lang, 'alerts_skip')}</button>
              <button className="btn btn-danger" onClick={() => void api.clearAlerts()}>{t(lang, 'alerts_clear')}</button>
            </div>
            <div className="notice">{t(lang, 'alerts_preview_note')}</div>
          </div>
        </div>
      </div>

      {/* Custom Gift Rules */}
      <div className="card stack">
        <div className="card-header" style={{ marginBottom: 4 }}>
          <div>
            <div className="card-title">{t(lang, 'cg_title')}</div>
            <div className="card-desc">
              {t(lang, 'cg_desc')}{' '}
              <span className="sim-pill" style={{ marginLeft: 6 }}>
                {gifts.length} gift ({giftSource === 'live' ? 'Live' : giftSource === 'cache' ? 'Cache' : 'Built-in'})
              </span>
            </div>
          </div>
          <div className="btn-row">
            <button
              id="refresh-gifts-btn"
              className="btn"
              disabled={refreshingGifts}
              onClick={() => void refreshGiftsList()}
            >
              {refreshingGifts ? '...' : lang === 'en' ? '↻ Update Gift List' : '↻ Update List Gift'}
            </button>
            <button id="add-custom-gift-btn" className="btn btn-primary" onClick={addCustomGift}>
              {t(lang, 'cg_add')}
            </button>
            <button className="btn" onClick={save} disabled={saving}>
              {saving ? t(lang, 'saving') : t(lang, 'save')}
            </button>
          </div>
        </div>

        {(draft.custom_gifts || []).length === 0 ? (
          <div className="notice">{t(lang, 'cg_empty')}</div>
        ) : (
          <div className="stack">
            {(draft.custom_gifts || []).map((cg) => (
              <div
                key={cg.id}
                style={{
                  border: '1px solid var(--border-color)',
                  borderRadius: 12,
                  padding: 16,
                  background: 'var(--bg-input)',
                  display: 'flex',
                  flexDirection: 'column',
                  gap: 12,
                }}
              >
                <div className="card-header" style={{ marginBottom: 0 }}>
                  <div className="btn-row">
                    <label className="switch">
                      <input
                        type="checkbox"
                        checked={cg.enabled}
                        onChange={(e) => patchCustomGift(cg.id, { enabled: e.target.checked })}
                      />
                      <span className="switch-track" />
                    </label>
                    <strong>{cg.gift_name || 'Gift Rule'}</strong>
                  </div>
                  <div className="btn-row">
                    <button className="btn btn-sm" onClick={() => void testCustomGift(cg)}>
                      ▶ {t(lang, 'test')}
                    </button>
                    <button className="btn btn-sm btn-danger" onClick={() => deleteCustomGift(cg.id)}>
                      {t(lang, 'cg_delete')}
                    </button>
                  </div>
                </div>

                <div className="field-row-3">
                  <div className="field">
                    <label className="label">{t(lang, 'cg_gift_name')}</label>
                    <GiftPicker
                      lang={lang}
                      value={cg.gift_name}
                      gifts={gifts}
                      onChange={(name) => patchCustomGift(cg.id, { gift_name: name })}
                    />
                  </div>
                  <div className="field">
                    <label className="label">{t(lang, 'cg_match_mode')}</label>
                    <select
                      className="select"
                      value={cg.match_mode}
                      onChange={(e) =>
                        patchCustomGift(cg.id, { match_mode: e.target.value === 'contains' ? 'contains' : 'exact' })
                      }
                    >
                      <option value="exact">{t(lang, 'cg_match_exact')}</option>
                      <option value="contains">{t(lang, 'cg_match_contains')}</option>
                    </select>
                  </div>
                  <div className="field">
                    <label className="label">{t(lang, 'accent_color')}</label>
                    <div className="color-input-wrap">
                      <input className="color-swatch" type="color" value={cg.accent_color} onChange={(e) => patchCustomGift(cg.id, { accent_color: e.target.value })} />
                      <input className="input input-mono" value={cg.accent_color} onChange={(e) => patchCustomGift(cg.id, { accent_color: e.target.value })} />
                    </div>
                  </div>
                </div>

                <div className="field-row">
                  <div className="field">
                    <label className="label">{t(lang, 'alerts_template')}</label>
                    <input className="input" value={cg.template} onChange={(e) => patchCustomGift(cg.id, { template: e.target.value })} />
                  </div>
                  <div className="field">
                    <label className="label">{t(lang, 'alerts_tts_template')}</label>
                    <input className="input" value={cg.tts_template} onChange={(e) => patchCustomGift(cg.id, { tts_template: e.target.value })} />
                  </div>
                </div>

                <div className="field-row-3">
                  <div className="field">
                    <label className="label">{t(lang, 'alerts_duration')}</label>
                    <input className="input" type="number" min={800} max={30000} value={cg.duration_ms} onChange={(e) => patchCustomGift(cg.id, { duration_ms: Number(e.target.value) || 5000 })} />
                  </div>
                  <div className="field">
                    <label className="label">{t(lang, 'alerts_animation')}</label>
                    <select className="select" value={cg.animation} onChange={(e) => patchCustomGift(cg.id, { animation: e.target.value })}>
                      <option value="pop">Pop</option>
                      <option value="slide-up">Slide Up</option>
                      <option value="slide-down">Slide Down</option>
                      <option value="fade">Fade</option>
                    </select>
                  </div>
                  <div className="field">
                    <label className="label">{t(lang, 'alerts_sound_volume')} ({Math.round(cg.sound_volume * 100)}%)</label>
                    <input className="range" type="range" min={0} max={1} step={0.05} value={cg.sound_volume} onChange={(e) => patchCustomGift(cg.id, { sound_volume: Number(e.target.value) })} />
                  </div>
                </div>

                <div className="btn-row" style={{ justifyContent: 'space-between' }}>
                  <div className="btn-row">
                    <input
                      ref={(el) => {
                        cgFileRefs.current[cg.id] = el;
                      }}
                      type="file"
                      accept=".mp3,.wav,.ogg,.m4a,audio/*"
                      style={{ display: 'none' }}
                      onChange={(e) => void handleCustomGiftSoundUpload(cg.id, e.target.files?.[0])}
                    />
                    <button
                      className="btn btn-sm"
                      disabled={uploading === cg.id}
                      onClick={() => cgFileRefs.current[cg.id]?.click()}
                    >
                      {uploading === cg.id ? '...' : t(lang, 'cg_sound_label')}
                    </button>
                    {cg.sound_file && (
                      <button
                        className="btn btn-sm"
                        onClick={() =>
                          patchCustomGift(cg.id, { sound_file: null })
                        }
                      >
                        {t(lang, 'restore_default')}
                      </button>
                    )}
                    <span className="hint">
                      {cg.sound_file ? cg.sound_file : t(lang, 'alerts_sound_using_default')}
                    </span>
                  </div>
                  <div className="switch-row" style={{ padding: 0 }}>
                    <span className="label">{t(lang, 'alerts_tts_enabled')}</span>
                    <label className="switch">
                      <input
                        type="checkbox"
                        checked={cg.tts_enabled}
                        onChange={(e) => patchCustomGift(cg.id, { tts_enabled: e.target.checked })}
                      />
                      <span className="switch-track" />
                    </label>
                  </div>
                </div>
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
