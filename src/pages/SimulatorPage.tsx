import { useState } from 'react';
import { api, API_BASE, overlayBaseUrl } from '../api';
import { PreviewBox } from '../components/PreviewBox';
import { t } from '../i18n';
import type { AppConfig, Language, RuntimeState } from '../types';

interface Props {
  lang: Language;
  config: AppConfig;
  state: RuntimeState;
  notify: (msg: string) => void;
}

export function SimulatorPage({ lang, config, state, notify }: Props) {
  const [user, setUser] = useState('');
  const [giftName, setGiftName] = useState('Galaxy');
  const [count, setCount] = useState(5);
  const [diamonds, setDiamonds] = useState(500);
  const [commentText, setCommentText] = useState('Halo bang, semangat live nya!');
  const [intervalMs, setIntervalMs] = useState(2400);

  async function fire(event: string) {
    try {
      await api.fireSim({
        event,
        user: user.trim() || undefined,
        gift_name: event === 'gift' ? giftName : event === 'chat' ? commentText : undefined,
        count: event === 'gift' || event === 'like_burst' ? count : undefined,
        diamonds: event === 'gift' ? diamonds : undefined,
      });
    } catch (e) {
      notify(e instanceof Error ? e.message : String(e));
    }
  }

  return (
    <div className="page-inner">
      <div className="grid-2">
        <div className="card stack">
          <div>
            <div className="card-title">{t(lang, 'sim_title')}</div>
            <div className="card-desc">{t(lang, 'sim_desc')}</div>
          </div>

          <div className="field-row">
            <div className="field">
              <label className="label">{t(lang, 'sim_custom_user')}</label>
              <input
                className="input"
                value={user}
                placeholder={lang === 'en' ? 'Optional (random if empty)' : 'Opsional (kosong = acak)'}
                onChange={(e) => setUser(e.target.value)}
              />
            </div>
            <div className="field">
              <label className="label">{t(lang, 'sim_gift_name')}</label>
              <input className="input" value={giftName} onChange={(e) => setGiftName(e.target.value)} />
            </div>
          </div>

          <div className="field-row">
            <div className="field">
              <label className="label">{t(lang, 'sim_count')}</label>
              <input className="input" type="number" min={1} max={10000} value={count} onChange={(e) => setCount(Math.max(1, Number(e.target.value) || 1))} />
            </div>
            <div className="field">
              <label className="label">{t(lang, 'sim_diamonds')}</label>
              <input className="input" type="number" min={1} value={diamonds} onChange={(e) => setDiamonds(Math.max(1, Number(e.target.value) || 1))} />
            </div>
          </div>

          <div className="field">
            <label className="label">{lang === 'en' ? 'Comment Text (Private Reader Test)' : 'Isi Komentar (Tes Baca Privat)'}</label>
            <input className="input" value={commentText} onChange={(e) => setCommentText(e.target.value)} />
          </div>

          <div className="btn-row">
            <button className="btn" onClick={() => void fire('like_burst')}>♥ Like Burst (+{count})</button>
            <button id="sim-like-multi-btn" className="btn" onClick={() => void api.simulateMultiLikes({ users_count: Math.max(5, config.likes.top_likers_count ?? 5), min_likes: 30, max_likes: 480 })}>
              👥 {t(lang, 'likes_sim_multi')}
            </button>
            <button className="btn" onClick={() => void fire('join')}>{t(lang, 'ev_join')}</button>
            <button className="btn" onClick={() => void fire('follow')}>{t(lang, 'ev_follow')}</button>
            <button className="btn" onClick={() => void fire('share')}>{t(lang, 'ev_share')}</button>
            <button className="btn" onClick={() => void fire('chat')}>💬 {lang === 'en' ? 'Comment' : 'Komentar'}</button>
            <button className="btn btn-primary" onClick={() => void fire('gift')}>🎁 {t(lang, 'ev_gift')}</button>
          </div>
        </div>

        <div className="card stack">
          <div>
            <div className="card-title">{t(lang, 'sim_auto_title')}</div>
            <div className="card-desc">{t(lang, 'sim_auto_desc')}</div>
          </div>
          <div className="field" style={{ maxWidth: 240 }}>
            <label className="label">{t(lang, 'sim_interval')}</label>
            <input className="input" type="number" min={800} max={15000} step={200} value={intervalMs} onChange={(e) => setIntervalMs(Math.max(800, Number(e.target.value) || 2400))} />
          </div>
          <div className="btn-row">
            {state.auto_sim_running ? (
              <button className="btn btn-danger" onClick={() => void api.setAutoSim(false)}>
                {t(lang, 'sim_auto_stop')}
              </button>
            ) : (
              <button className="btn btn-primary" onClick={() => void api.setAutoSim(true, intervalMs)}>
                {t(lang, 'sim_auto_start')}
              </button>
            )}
            <button className="btn" onClick={() => void api.testTalk(2400)}>
              🎤 {t(lang, 'avatar_test_talk')}
            </button>
          </div>
        </div>
      </div>

      <PreviewBox
        lang={lang}
        title="All Overlays Stage Preview"
        src={`${API_BASE}/overlay/all`}
        openUrl={`${overlayBaseUrl(config.server_port)}/overlay/all`}
        height={510}
      />
    </div>
  );
}
