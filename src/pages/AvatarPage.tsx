import { useEffect, useRef, useState } from 'react';
import { api, API_BASE, overlayBaseUrl } from '../api';
import { PreviewBox } from '../components/PreviewBox';
import { t } from '../i18n';
import type { AppConfig, AudioState, AvatarOverlayConfig, Language } from '../types';

interface Props {
  lang: Language;
  config: AppConfig;
  audio: AudioState;
  onSaveConfig: (next: AppConfig) => Promise<void>;
  notify: (msg: string) => void;
}

export function AvatarPage({ lang, config, audio, onSaveConfig, notify }: Props) {
  const [draft, setDraft] = useState<AvatarOverlayConfig>(config.avatar);
  const [devices, setDevices] = useState<string[]>(audio.devices || []);
  const [saving, setSaving] = useState(false);
  const [dragSlot, setDragSlot] = useState<'idle' | 'talking' | null>(null);
  const idleInput = useRef<HTMLInputElement>(null);
  const talkInput = useRef<HTMLInputElement>(null);

  useEffect(() => {
    void refreshDevices();
  }, []);

  async function refreshDevices() {
    try {
      const res = await api.getAudioDevices();
      setDevices(res.devices);
    } catch {
      // ignore if offline
    }
  }

  const patch = (p: Partial<AvatarOverlayConfig>) => setDraft((prev) => ({ ...prev, ...p }));

  async function save() {
    setSaving(true);
    try {
      await onSaveConfig({ ...config, avatar: draft });
      notify(t(lang, 'saved'));
    } finally {
      setSaving(false);
    }
  }

  async function handleUpload(slot: 'idle' | 'talking', file: File | undefined) {
    if (!file) return;
    try {
      const res = await api.uploadAsset('image', file);
      const next: AvatarOverlayConfig = {
        ...draft,
        ...(slot === 'idle' ? { idle_image: res.filename } : { talking_image: res.filename }),
      };
      setDraft(next);
      await onSaveConfig({ ...config, avatar: next });
      notify(t(lang, 'saved'));
    } catch (e) {
      notify(e instanceof Error ? e.message : String(e));
    }
  }

  async function resetSlot(slot: 'idle' | 'talking') {
    const next: AvatarOverlayConfig = {
      ...draft,
      ...(slot === 'idle' ? { idle_image: null } : { talking_image: null }),
    };
    setDraft(next);
    await onSaveConfig({ ...config, avatar: next });
    notify(t(lang, 'saved'));
  }

  const idlePreview = draft.idle_image
    ? `${API_BASE}/api/assets/${draft.idle_image}`
    : `${API_BASE}/overlay/defaults/avatar-idle.png`;
  const talkPreview = draft.talking_image
    ? `${API_BASE}/api/assets/${draft.talking_image}`
    : draft.idle_image
    ? `${API_BASE}/api/assets/${draft.idle_image}`
    : `${API_BASE}/overlay/defaults/avatar-talking.png`;

  const meterPct = Math.min(100, Math.round(audio.level * 100));
  const threshPct = Math.min(100, Math.round(draft.threshold * 100));

  return (
    <div className="page-inner">
      <div className="grid-split">
        <div className="stack">
          <div className="card stack">
            <div className="card-header" style={{ marginBottom: 4 }}>
              <div className="card-title">{t(lang, 'avatar_images_card')}</div>
            </div>
            <div className="grid-2">
              {(['idle', 'talking'] as const).map((slot) => {
                const isIdle = slot === 'idle';
                const hasCustom = isIdle ? !!draft.idle_image : !!draft.talking_image;
                const ref = isIdle ? idleInput : talkInput;
                return (
                  <div
                    key={slot}
                    className={`upload-slot ${dragSlot === slot ? 'dragging' : ''}`}
                    onDragOver={(e) => {
                      e.preventDefault();
                      setDragSlot(slot);
                    }}
                    onDragLeave={() => setDragSlot(null)}
                    onDrop={(e) => {
                      e.preventDefault();
                      setDragSlot(null);
                      void handleUpload(slot, e.dataTransfer.files?.[0]);
                    }}
                  >
                    <div className="label">{t(lang, isIdle ? 'avatar_idle_label' : 'avatar_talking_label')}</div>
                    <img className="upload-thumb" src={isIdle ? idlePreview : talkPreview} alt={slot} />
                    <span className="hint">{hasCustom ? t(lang, 'avatar_custom_active') : t(lang, 'avatar_default_active')}</span>
                    <span className="hint">{t(lang, 'avatar_drop_hint')}</span>
                    <input
                      ref={ref}
                      type="file"
                      accept=".png,.jpg,.jpeg,.gif,.webp,image/*"
                      style={{ display: 'none' }}
                      onChange={(e) => {
                        void handleUpload(slot, e.target.files?.[0]);
                        e.target.value = '';
                      }}
                    />
                    <div className="btn-row">
                      <button className="btn btn-sm btn-primary" onClick={() => ref.current?.click()}>
                        {t(lang, 'upload')}
                      </button>
                      {hasCustom && (
                        <button className="btn btn-sm" onClick={() => void resetSlot(slot)}>
                          {t(lang, 'restore_default')}
                        </button>
                      )}
                    </div>
                  </div>
                );
              })}
            </div>
          </div>

          <div className="card stack">
            <div className="card-header" style={{ marginBottom: 4 }}>
              <div className="card-title">{t(lang, 'avatar_mic_card')}</div>
              <button className="btn btn-primary" onClick={save} disabled={saving}>
                {saving ? t(lang, 'saving') : t(lang, 'save')}
              </button>
            </div>

            <div className={audio.device_active ? 'notice ok' : 'notice warn'}>
              {audio.device_active
                ? `${t(lang, 'avatar_mic_active')}: ${audio.active_device || 'Default'}`
                : `${t(lang, 'avatar_mic_inactive')}${audio.error ? ` — ${audio.error}` : ''}`}
            </div>

            <div className="field">
              <label className="label">{t(lang, 'avatar_mic_device')}</label>
              <div style={{ display: 'flex', gap: 8 }}>
                <select
                  className="select"
                  value={draft.mic_device || ''}
                  onChange={(e) => patch({ mic_device: e.target.value || null })}
                >
                  <option value="">{t(lang, 'avatar_mic_default')}</option>
                  {devices.map((d) => (
                    <option key={d} value={d}>{d}</option>
                  ))}
                </select>
                <button
                  className="btn"
                  onClick={async () => {
                    await refreshDevices();
                    await api.reloadAudio();
                  }}
                >
                  {t(lang, 'avatar_mic_refresh')}
                </button>
              </div>
            </div>

            <div className="field">
              <label className="label">Level: {meterPct}% {audio.speaking ? '• SPEAKING' : '• IDLE'}</label>
              <div className="meter-track">
                <div
                  className={`meter-fill ${audio.speaking ? '' : 'idle'}`}
                  style={{ width: `${meterPct}%` }}
                />
                <div className="meter-threshold" style={{ left: `${threshPct}%` }} />
              </div>
            </div>

            <div className="field-row">
              <div className="field">
                <label className="label">{t(lang, 'avatar_threshold')} ({Math.round(draft.threshold * 100)}%)</label>
                <input className="range" type="range" min={0.005} max={0.5} step={0.005} value={draft.threshold} onChange={(e) => patch({ threshold: Number(e.target.value) })} />
              </div>
              <div className="field">
                <label className="label">{t(lang, 'avatar_gain')} ({draft.gain.toFixed(1)}×)</label>
                <input className="range" type="range" min={0.4} max={5} step={0.1} value={draft.gain} onChange={(e) => patch({ gain: Number(e.target.value) })} />
              </div>
            </div>

            <div className="field-row">
              <div className="field">
                <label className="label">{t(lang, 'avatar_release')} ({draft.release_ms}ms)</label>
                <input className="range" type="range" min={60} max={1000} step={20} value={draft.release_ms} onChange={(e) => patch({ release_ms: Number(e.target.value) })} />
              </div>
              <div className="field">
                <label className="label">{t(lang, 'avatar_smoothing')} ({Math.round(draft.smoothing * 100)}%)</label>
                <input className="range" type="range" min={0} max={0.9} step={0.05} value={draft.smoothing} onChange={(e) => patch({ smoothing: Number(e.target.value) })} />
              </div>
            </div>
          </div>

          <div className="card stack">
            <div className="card-title">{t(lang, 'avatar_style_card')}</div>
            <div className="field-row-3">
              <div className="field">
                <label className="label">{t(lang, 'avatar_size')} ({draft.size_px}px)</label>
                <input className="range" type="range" min={100} max={480} step={10} value={draft.size_px} onChange={(e) => patch({ size_px: Number(e.target.value) })} />
              </div>
              <div className="field">
                <label className="label">{t(lang, 'avatar_bounce_px')} ({draft.bounce_px}px)</label>
                <input className="range" type="range" min={0} max={48} value={draft.bounce_px} onChange={(e) => patch({ bounce_px: Number(e.target.value) })} />
              </div>
              <div className="field">
                <label className="label">{t(lang, 'avatar_glow_color')}</label>
                <div className="color-input-wrap">
                  <input className="color-swatch" type="color" value={draft.glow_color} onChange={(e) => patch({ glow_color: e.target.value })} />
                  <input className="input input-mono" value={draft.glow_color} onChange={(e) => patch({ glow_color: e.target.value })} />
                </div>
              </div>
            </div>

            <div className="field-row">
              <div className="field">
                <label className="label">{t(lang, 'avatar_idle_opacity')} ({Math.round(draft.idle_opacity * 100)}%)</label>
                <input className="range" type="range" min={0.15} max={1} step={0.05} value={draft.idle_opacity} onChange={(e) => patch({ idle_opacity: Number(e.target.value) })} />
              </div>
              <div className="field">
                <label className="label">{t(lang, 'avatar_name_tag')}</label>
                <input className="input" value={draft.name_tag} onChange={(e) => patch({ name_tag: e.target.value })} placeholder="StreamerName" />
              </div>
            </div>

            <div>
              {(
                [
                  ['bounce_enabled', 'avatar_bounce'],
                  ['glow_enabled', 'avatar_glow'],
                  ['dim_when_idle', 'avatar_dim_idle'],
                  ['grayscale_when_idle', 'avatar_grayscale_idle'],
                  ['flip_x', 'avatar_flip_x'],
                  ['show_name_tag', 'avatar_show_tag'],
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
            title="Reactive Avatar Preview"
            src={`${API_BASE}/overlay/avatar`}
            openUrl={`${overlayBaseUrl(config.server_port)}/overlay/avatar`}
            height={360}
          />
          <div className="card">
            <div className="btn-row">
              <button className="btn btn-primary" onClick={() => void api.testTalk(2200)}>
                🎤 {t(lang, 'avatar_test_talk')}
              </button>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
