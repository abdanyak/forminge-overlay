import { useCallback, useEffect, useState } from 'react';
import { api } from '../api';
import { t } from '../i18n';
import type { AppConfig, ChatEntry, Language, TtsConfig } from '../types';

interface Props {
  lang: Language;
  config: AppConfig;
  chats: ChatEntry[];
  onSaveConfig: (next: AppConfig) => Promise<void>;
  notify: (msg: string) => void;
}

interface TtsStatusInfo {
  playing: boolean;
  paused: boolean;
  queued: number;
  active_device: string | null;
  last_spoken: string | null;
  last_error: string | null;
  backend: string;
}

const VOICE_OPTIONS: Array<{ value: string; labelId: string; labelEn: string }> = [
  { value: 'default', labelId: 'Normal / Standar (Jernih)', labelEn: 'Normal / Standard (Clear)' },
  { value: 'anime-cute', labelId: 'Anime / Cute (Chibi +5.5st)', labelEn: 'Anime / Cute (Chibi +5.5st)' },
  { value: 'anime-jp', labelId: 'Anime Jepang (Kawaii JP)', labelEn: 'Anime Japanese (Kawaii JP)' },
  { value: 'kawaii-soft', labelId: 'Soft Girl / VTuber (+3st)', labelEn: 'Soft Girl / VTuber (+3st)' },
  { value: 'energetic', labelId: 'Host / Energetic (+1.8st)', labelEn: 'Host / Energetic (+1.8st)' },
  { value: 'deep-narrator', labelId: 'Narrator / Suara Berat (-4.5st)', labelEn: 'Deep Narrator (-4.5st)' },
  { value: 'demon-boss', labelId: 'Boss / Epic Deep (-7st)', labelEn: 'Boss / Epic Deep (-7st)' },
  { value: 'robot-mecha', labelId: 'Robot / Mecha AI', labelEn: 'Robot / Mecha AI' },
  { value: 'en-brian', labelId: 'Brian AI (StreamElements EN)', labelEn: 'Brian AI (StreamElements EN)' },
];

export function VoicePage({ lang, config, chats, onSaveConfig, notify }: Props) {
  const [draft, setDraft] = useState<TtsConfig>(config.tts);
  const [outputs, setOutputs] = useState<string[]>([]);
  const [defaultOutput, setDefaultOutput] = useState<string | null>(null);
  const [outputLoading, setOutputLoading] = useState(false);
  const [ttsStatus, setTtsStatus] = useState<TtsStatusInfo | null>(null);
  const [testing, setTesting] = useState<'alert' | 'comment' | null>(null);
  const [saving, setSaving] = useState(false);

  const patch = (p: Partial<TtsConfig>) => setDraft((prev) => ({ ...prev, ...p }));

  const loadOutputs = useCallback(async () => {
    setOutputLoading(true);
    try {
      const res = await api.getAudioOutputs();
      setOutputs(Array.isArray(res.devices) ? res.devices : []);
      setDefaultOutput(res.default_device ?? null);
    } catch (e) {
      notify(e instanceof Error ? e.message : String(e));
    } finally {
      setOutputLoading(false);
    }
  }, [notify]);

  const refreshStatus = useCallback(async () => {
    try {
      const st = await api.getTtsStatus();
      setTtsStatus(st);
    } catch {
      // ignore transient offline state
    }
  }, []);

  useEffect(() => {
    void loadOutputs();
    void refreshStatus();
    const timer = window.setInterval(() => {
      void refreshStatus();
    }, 1500);
    return () => window.clearInterval(timer);
  }, [loadOutputs, refreshStatus]);

  async function save() {
    setSaving(true);
    try {
      await onSaveConfig({ ...config, tts: draft });
      notify(t(lang, 'saved'));
    } finally {
      setSaving(false);
    }
  }

  async function testAlertVoice() {
    setTesting('alert');
    try {
      const sample =
        draft.alert_tts_voice === 'anime-jp'
          ? 'Arigatou gozaimasu! Galaxy wo arigatou!'
          : draft.alert_tts_lang === 'en' || draft.alert_tts_voice === 'en-brian'
          ? 'Thank you Viewer for sending a Galaxy!'
          : 'Terima kasih sudah mengirim Galaxy di live ini!';
      await api.playTts({
        text: sample,
        lang: draft.alert_tts_lang,
        voice: draft.alert_tts_voice || 'default',
        volume: draft.alert_tts_volume,
        rate: draft.alert_tts_rate,
        output_device: draft.comment_tts_output_device,
        bypass_pause: true,
      });
      notify(lang === 'en' ? 'Playing AI alert voice...' : 'Memutar suara AI alert...');
      window.setTimeout(() => void refreshStatus(), 600);
    } catch (e) {
      notify(e instanceof Error ? e.message : String(e));
    } finally {
      setTesting(null);
    }
  }

  async function testCommentVoice() {
    setTesting('comment');
    try {
      const sample =
        draft.comment_tts_voice === 'anime-jp'
          ? 'Budi-san, konnichiwa! Haishin ganbatte ne!'
          : draft.comment_tts_lang === 'en' || draft.comment_tts_voice === 'en-brian'
          ? draft.comment_tts_template.replace('{user}', 'Budi').replace('{comment}', 'Keep up the awesome stream!')
          : draft.comment_tts_template.replace('{user}', 'Budi').replace('{comment}', 'Halo bang, semangat live nya!');
      await api.playTts({
        text: sample,
        lang: draft.comment_tts_lang,
        voice: draft.comment_tts_voice || 'default',
        volume: draft.comment_tts_volume,
        rate: draft.comment_tts_rate,
        output_device: draft.comment_tts_output_device,
        bypass_pause: true,
      });
      notify(lang === 'en' ? 'Playing private comment voice...' : 'Memutar suara baca komentar...');
      window.setTimeout(() => void refreshStatus(), 600);
    } catch (e) {
      notify(e instanceof Error ? e.message : String(e));
    } finally {
      setTesting(null);
    }
  }

  async function togglePause() {
    const nextPaused = !(ttsStatus?.paused ?? false);
    try {
      await api.pauseTts(nextPaused);
      await refreshStatus();
    } catch (e) {
      notify(e instanceof Error ? e.message : String(e));
    }
  }

  async function clearQueue() {
    try {
      await api.clearTts();
      await refreshStatus();
      notify(lang === 'en' ? 'Voice queue cleared' : 'Antrean suara dibersihkan');
    } catch (e) {
      notify(e instanceof Error ? e.message : String(e));
    }
  }

  const paused = Boolean(ttsStatus?.paused);
  const selectedMissing =
    draft.comment_tts_output_device.trim() !== '' &&
    outputs.length > 0 &&
    !outputs.includes(draft.comment_tts_output_device);

  return (
    <div className="page-inner">
      {ttsStatus?.last_error && (
        <div className="notice error" id="tts-error-banner">
          <strong>{lang === 'en' ? 'Audio / TTS Error:' : 'Error Suara / TTS:'}</strong> {ttsStatus.last_error}
        </div>
      )}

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

          <div className="field">
            <label className="label">{lang === 'en' ? 'Voice Character / Style (AI)' : 'Gaya Suara / Karakter AI'}</label>
            <select
              id="voice-alert-style-select"
              className="select"
              value={draft.alert_tts_voice || 'default'}
              onChange={(e) => patch({ alert_tts_voice: e.target.value })}
            >
              {VOICE_OPTIONS.map((v) => (
                <option key={v.value} value={v.value}>
                  {lang === 'en' ? v.labelEn : v.labelId}
                </option>
              ))}
            </select>
            <span className="hint">
              {lang === 'en'
                ? 'Anime/Deep/Robot styles use real-time Rust pitch-shifting (preserves speaking speed, zero API key needed).'
                : 'Efek Anime/Suara Berat/Robot diproses real-time oleh engine DSP Rust (tempo tetap normal, tanpa API key).'}
            </span>
          </div>

          <div className="field-row">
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
          </div>
          <div className="field">
            <label className="label">{t(lang, 'voice_rate')} ({draft.alert_tts_rate.toFixed(2)}×)</label>
            <input className="range" type="range" min={0.7} max={1.4} step={0.05} value={draft.alert_tts_rate} onChange={(e) => patch({ alert_tts_rate: Number(e.target.value) })} />
          </div>

          <div className="btn-row">
            <button id="tts-test-alert-btn" className="btn" disabled={testing !== null} onClick={() => void testAlertVoice()}>
              {testing === 'alert' ? '...' : `▶ ${t(lang, 'voice_test_alert')}`}
            </button>
          </div>
          <div className="hint">
            {lang === 'en'
              ? 'Private alerts and comments now play natively via Rust audio (works even when minimized to System Tray — no browser autoplay blocking).'
              : 'Suara alert privat & komentar diputar langsung lewat engine audio Rust (tetap bersuara meski diminimalkan ke System Tray, bebas blokir autoplay WebView2).'}
          </div>
        </div>

        <div className="card stack">
          <div className="card-header" style={{ marginBottom: 4 }}>
            <div>
              <div className="card-title">{t(lang, 'voice_comment_card')}</div>
              <div className="card-desc">{t(lang, 'voice_comment_desc')}</div>
            </div>
            <button id="voice-save-btn" className="btn btn-primary" onClick={save} disabled={saving}>
              {saving ? t(lang, 'saving') : t(lang, 'save')}
            </button>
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
                id="voice-output-select"
                className="select"
                value={draft.comment_tts_output_device}
                onChange={(e) => patch({ comment_tts_output_device: e.target.value })}
              >
                <option value="">
                  {t(lang, 'voice_output_default')}
                  {defaultOutput ? ` (${defaultOutput})` : ''}
                </option>
                {selectedMissing && (
                  <option value={draft.comment_tts_output_device}>
                    {draft.comment_tts_output_device} ({lang === 'en' ? 'not found' : 'tidak terdeteksi'})
                  </option>
                )}
                {outputs.map((name) => (
                  <option key={name} value={name}>
                    {name}
                  </option>
                ))}
              </select>
              <button className="btn" disabled={outputLoading} onClick={() => void loadOutputs()}>
                {outputLoading ? '...' : t(lang, 'voice_output_refresh')}
              </button>
            </div>
            <span className="hint" id="voice-output-count">
              {outputs.length > 0
                ? lang === 'en'
                  ? `${outputs.length} native Windows/OS audio output driver(s) detected.`
                  : `${outputs.length} driver output audio terdeteksi langsung dari sistem.`
                : lang === 'en'
                  ? 'No output audio driver detected on this machine.'
                  : 'Belum ada driver output audio yang terdeteksi di sistem.'}
              {ttsStatus?.playing ? (lang === 'en' ? ' · Speaking now' : ' · Sedang membaca...') : ''}
              {ttsStatus && ttsStatus.queued > 0 ? (lang === 'en' ? ` · Queue: ${ttsStatus.queued}` : ` · Antrean: ${ttsStatus.queued}`) : ''}
            </span>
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

          <div className="field">
            <label className="label">{lang === 'en' ? 'Voice Character / Style (AI)' : 'Gaya Suara / Karakter AI'}</label>
            <select
              id="voice-comment-style-select"
              className="select"
              value={draft.comment_tts_voice || 'default'}
              onChange={(e) => patch({ comment_tts_voice: e.target.value })}
            >
              {VOICE_OPTIONS.map((v) => (
                <option key={v.value} value={v.value}>
                  {lang === 'en' ? v.labelEn : v.labelId}
                </option>
              ))}
            </select>
          </div>

          <div className="field-row">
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
          </div>
          <div className="field">
            <label className="label">{t(lang, 'voice_rate')} ({draft.comment_tts_rate.toFixed(2)}×)</label>
            <input className="range" type="range" min={0.7} max={1.4} step={0.05} value={draft.comment_tts_rate} onChange={(e) => patch({ comment_tts_rate: Number(e.target.value) })} />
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
            <button id="tts-test-comment-btn" className="btn btn-primary" disabled={testing !== null} onClick={() => void testCommentVoice()}>
              {testing === 'comment' ? '...' : `▶ ${t(lang, 'voice_test_comment')}`}
            </button>
            <button className="btn" onClick={() => void togglePause()}>
              {paused ? t(lang, 'voice_resume') : t(lang, 'voice_pause')}
            </button>
            <button className="btn btn-danger" onClick={() => void clearQueue()}>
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
