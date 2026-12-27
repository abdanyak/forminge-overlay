import { useEffect, useState } from 'react';
import { t } from '../i18n';
import { privateTts } from '../lib/privateTts';
import type { AppConfig, ChatEntry, Language, TtsConfig } from '../types';

interface Props {
  lang: Language;
  config: AppConfig;
  chats: ChatEntry[];
  onSaveConfig: (next: AppConfig) => Promise<void>;
  notify: (msg: string) => void;
}

export function VoicePage({ lang, config, chats, onSaveConfig, notify }: Props) {
  const [draft, setDraft] = useState<TtsConfig>(config.tts);
  const [outputs, setOutputs] = useState<Array<{ deviceId: string; label: string }>>([]);
  const [paused, setPaused] = useState(false);
  const [saving, setSaving] = useState(false);

  const patch = (p: Partial<TtsConfig>) => setDraft((prev) => ({ ...prev, ...p }));

  async function loadOutputs() {
    if (typeof navigator === 'undefined' || !navigator.mediaDevices?.enumerateDevices) return;
    try {
      const list = await navigator.mediaDevices.enumerateDevices();
      const audioOuts = list
        .filter((d) => d.kind === 'audiooutput')
        .map((d, idx) => ({
          deviceId: d.deviceId,
          label: d.label || `Audio Output ${idx + 1}`,
        }));
      setOutputs(audioOuts);
    } catch {
      // ignore if permission restricted
    }
  }

  useEffect(() => {
    void loadOutputs();
  }, []);

  async function save() {
    setSaving(true);
    try {
      await onSaveConfig({ ...config, tts: draft });
      notify(t(lang, 'saved'));
    } finally {
      setSaving(false);
    }
  }

  function testAlertVoice() {
    const sample =
      draft.alert_tts_lang === 'en'
        ? 'Thank you Viewer for sending a Galaxy!'
        : 'Terima kasih sudah mengirim Galaxy di live ini!';
    privateTts.enqueue({
      text: sample,
      lang: draft.alert_tts_lang,
      volume: draft.alert_tts_volume,
      rate: draft.alert_tts_rate,
      sinkId: draft.alert_tts_private ? draft.comment_tts_output_device : '',
    });
  }

  function testCommentVoice() {
    const sample =
      draft.comment_tts_lang === 'en'
        ? draft.comment_tts_template.replace('{user}', 'Budi').replace('{comment}', 'Keep up the awesome stream!')
        : draft.comment_tts_template.replace('{user}', 'Budi').replace('{comment}', 'Halo bang, semangat live nya!');
    privateTts.enqueue({
      text: sample,
      lang: draft.comment_tts_lang,
      volume: draft.comment_tts_volume,
      rate: draft.comment_tts_rate,
      sinkId: draft.comment_tts_output_device,
    });
  }

  return (
    <div className="page-inner">
      <div className="grid-2">
        <div className="card stack">
          <div className="card-header" style={{ marginBottom: 4 }}>
            <div>
              <div className="card-title">{t(lang, 'voice_alert_card')}</div>
              <div className="card-desc">{t(lang, 'voice_alert_desc')}</div>
            </div>
            <button className="btn btn-primary" onClick={save} disabled={saving}>
              {saving ? t(lang, 'saving') : t(lang, 'save')}
            </button>
          </div>

          <div className="switch-row">
            <span className="label">{t(lang, 'voice_alert_enable')}</span>
            <label className="switch">
              <input
                type="checkbox"
                checked={draft.alert_tts_enabled}
                onChange={(e) => patch({ alert_tts_enabled: e.target.checked })}
              />
              <span className="switch-track" />
            </label>
          </div>

          <div className="switch-row">
            <span className="label">{t(lang, 'voice_alert_private')}</span>
            <label className="switch">
              <input
                type="checkbox"
                checked={draft.alert_tts_private}
                onChange={(e) => patch({ alert_tts_private: e.target.checked })}
              />
              <span className="switch-track" />
            </label>
          </div>

          <div className="field-row-3">
            <div className="field">
              <label className="label">{t(lang, 'voice_lang')}</label>
              <select
                className="select"
                value={draft.alert_tts_lang}
                onChange={(e) => patch({ alert_tts_lang: e.target.value as 'id' | 'en' })}
              >
                <option value="id">Indonesia (ID)</option>
                <option value="en">English (EN)</option>
              </select>
            </div>
            <div className="field">
              <label className="label">{t(lang, 'voice_volume')} ({Math.round(draft.alert_tts_volume * 100)}%)</label>
              <input className="range" type="range" min={0} max={1} step={0.05} value={draft.alert_tts_volume} onChange={(e) => patch({ alert_tts_volume: Number(e.target.value) })} />
            </div>
            <div className="field">
              <label className="label">{t(lang, 'voice_rate')} ({draft.alert_tts_rate.toFixed(2)}×)</label>
              <input className="range" type="range" min={0.7} max={1.4} step={0.05} value={draft.alert_tts_rate} onChange={(e) => patch({ alert_tts_rate: Number(e.target.value) })} />
            </div>
          </div>

          <div className="btn-row">
            <button className="btn" onClick={testAlertVoice}>
              ▶ {t(lang, 'voice_test_alert')}
            </button>
          </div>
          <div className="hint">{t(lang, 'alerts_tts_hint')}</div>
        </div>

        <div className="card stack">
          <div className="card-header" style={{ marginBottom: 4 }}>
            <div>
              <div className="card-title">{t(lang, 'voice_comment_card')}</div>
              <div className="card-desc">{t(lang, 'voice_comment_desc')}</div>
            </div>
          </div>

          <div className="switch-row">
            <span className="label">{t(lang, 'voice_comment_enable')}</span>
            <label className="switch">
              <input
                type="checkbox"
                checked={draft.comment_tts_enabled}
                onChange={(e) => patch({ comment_tts_enabled: e.target.checked })}
              />
              <span className="switch-track" />
            </label>
          </div>

          <div className="field">
            <label className="label">{t(lang, 'voice_output_device')}</label>
            <div style={{ display: 'flex', gap: 8 }}>
              <select
                className="select"
                value={draft.comment_tts_output_device}
                onChange={(e) => patch({ comment_tts_output_device: e.target.value })}
              >
                <option value="">{t(lang, 'voice_output_default')}</option>
                {outputs.map((o) => (
                  <option key={o.deviceId} value={o.deviceId}>
                    {o.label}
                  </option>
                ))}
              </select>
              <button className="btn" onClick={() => void loadOutputs()}>
                {t(lang, 'voice_output_refresh')}
              </button>
            </div>
          </div>

          <div className="notice warn">{t(lang, 'voice_output_guide')}</div>

          <div className="field">
            <label className="label">{t(lang, 'voice_comment_tpl')}</label>
            <input
              className="input"
              value={draft.comment_tts_template}
              onChange={(e) => patch({ comment_tts_template: e.target.value })}
            />
            <span className="hint">{t(lang, 'voice_comment_tpl_hint')}</span>
          </div>

          <div className="field-row-3">
            <div className="field">
              <label className="label">{t(lang, 'voice_lang')}</label>
              <select
                className="select"
                value={draft.comment_tts_lang}
                onChange={(e) => patch({ comment_tts_lang: e.target.value as 'id' | 'en' })}
              >
                <option value="id">Indonesia (ID)</option>
                <option value="en">English (EN)</option>
              </select>
            </div>
            <div className="field">
              <label className="label">{t(lang, 'voice_volume')} ({Math.round(draft.comment_tts_volume * 100)}%)</label>
              <input className="range" type="range" min={0} max={1} step={0.05} value={draft.comment_tts_volume} onChange={(e) => patch({ comment_tts_volume: Number(e.target.value) })} />
            </div>
            <div className="field">
              <label className="label">{t(lang, 'voice_rate')} ({draft.comment_tts_rate.toFixed(2)}×)</label>
              <input className="range" type="range" min={0.7} max={1.4} step={0.05} value={draft.comment_tts_rate} onChange={(e) => patch({ comment_tts_rate: Number(e.target.value) })} />
            </div>
          </div>

          <div className="field-row">
            <div className="field">
              <label className="label">{t(lang, 'voice_min_len')}</label>
              <input className="input" type="number" min={1} max={40} value={draft.comment_tts_min_len} onChange={(e) => patch({ comment_tts_min_len: Number(e.target.value) || 2 })} />
            </div>
            <div className="field">
              <label className="label">{t(lang, 'voice_cooldown')}</label>
              <input className="input" type="number" min={200} max={15000} step={200} value={draft.comment_tts_cooldown_ms} onChange={(e) => patch({ comment_tts_cooldown_ms: Number(e.target.value) || 1200 })} />
            </div>
          </div>

          <div className="switch-row">
            <span className="label">{t(lang, 'voice_ignore_cmd')}</span>
            <label className="switch">
              <input
                type="checkbox"
                checked={draft.comment_tts_ignore_commands}
                onChange={(e) => patch({ comment_tts_ignore_commands: e.target.checked })}
              />
              <span className="switch-track" />
            </label>
          </div>

          <div className="btn-row">
            <button className="btn btn-primary" onClick={testCommentVoice}>
              ▶ {t(lang, 'voice_test_comment')}
            </button>
            <button
              className="btn"
              onClick={() => {
                const next = !paused;
                setPaused(next);
                privateTts.setPaused(next);
              }}
            >
              {paused ? t(lang, 'voice_resume') : t(lang, 'voice_pause')}
            </button>
            <button className="btn btn-danger" onClick={() => privateTts.clear()}>
              {t(lang, 'voice_clear_queue')}
            </button>
          </div>
        </div>
      </div>

      <div className="card stack">
        <div className="card-title">{t(lang, 'voice_chat_feed')}</div>
        {chats.length === 0 ? (
          <div className="notice">{t(lang, 'voice_chat_empty')}</div>
        ) : (
          <div className="feed-list">
            {chats.map((c) => (
              <div className="feed-item" key={c.id}>
                <span className="feed-tag">chat</span>
                <span className="feed-user">{c.user}</span>
                <span className="feed-detail">{c.comment}</span>
                {c.simulated && <span className="sim-pill">SIM</span>}
                <span className="feed-time">{new Date(c.timestamp).toLocaleTimeString()}</span>
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
