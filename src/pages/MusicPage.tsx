import { useState } from 'react';
import { api, overlayBaseUrl } from '../api';
import type { AppConfig, Language, MusicOverlayConfig, MusicState } from '../types';

interface Props {
  lang: Language;
  config: AppConfig;
  music: MusicState;
  onSaveConfig: (next: AppConfig) => Promise<void>;
  notify: (msg: string) => void;
}

const DEFAULT_MUSIC_CFG: MusicOverlayConfig = {
  enabled: false,
  requests_enabled: true,
  aeri_ws_url: 'ws://127.0.0.1:26540',
  req_prefix: '!req',
  skip_prefix: '!skip',
  remove_prefix: '!remove',
  allow_everyone: true,
  allow_follower: true,
  allow_friend: true,
  allow_subscriber: true,
  allow_moderator: true,
  allow_gift: false,
  gift_min_coins: 1,
  gift_required_name: '',
  gift_consume_credit: true,
  skip_allow_requester: true,
  skip_allow_moderator: true,
  skip_allow_subscriber: false,
  skip_allow_everyone: false,
  cooldown_secs: 15,
  max_queue_size: 20,
  max_duration_secs: 600,
  anti_duplicate: true,
  show_cover: true,
  show_progress: true,
  show_requester: true,
  show_queue: true,
  queue_visible_count: 5,
  layout: 'card',
  accent_color: '#111111',
  bg_color: '#ffffff',
  bg_opacity: 0.96,
  text_color: '#111111',
  border_radius: 18,
  font_size: 18,
};

function fmtTime(secs: number): string {
  const s = Math.max(0, Math.floor(secs || 0));
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`;
}

export function MusicPage({ lang, config, music, onSaveConfig, notify }: Props) {
  const en = lang === 'en';
  const [draft, setDraft] = useState<MusicOverlayConfig>(() => ({ ...DEFAULT_MUSIC_CFG, ...(config.music || {}) }));
  const [saving, setSaving] = useState(false);
  const [query, setQuery] = useState('');
  const [simUser, setSimUser] = useState('RizkyGaming');
  const [simRole, setSimRole] = useState('everyone');
  const [busyReq, setBusyReq] = useState(false);

  const patch = <K extends keyof MusicOverlayConfig>(key: K, val: MusicOverlayConfig[K]) => {
    setDraft((prev) => ({ ...prev, [key]: val }));
  };

  async function save() {
    setSaving(true);
    try {
      await onSaveConfig({ ...config, music: draft });
      notify(en ? 'Music settings saved!' : 'Pengaturan musik disimpan!');
    } catch (e) {
      notify(e instanceof Error ? e.message : 'Save error');
    } finally {
      setSaving(false);
    }
  }

  async function sendReq(bypass: boolean) {
    if (!query.trim()) return;
    setBusyReq(true);
    try {
      const res = await api.musicRequest({
        query: query.trim(),
        user: bypass ? 'Host' : simUser.trim() || 'Viewer',
        role: bypass ? 'host' : simRole,
        bypass,
      });
      notify(res.message);
      setQuery('');
    } catch (e) {
      notify(e instanceof Error ? e.message : 'Request failed');
    } finally {
      setBusyReq(false);
    }
  }

  async function ctrl(action: string, extra?: { value?: number; id?: string }) {
    try {
      await api.musicControl({ action, ...extra });
    } catch (e) {
      notify(e instanceof Error ? e.message : 'Aeri control failed');
    }
  }

  async function copyOverlayUrl() {
    const url = `${overlayBaseUrl(config.server_port)}/overlay/music`;
    await navigator.clipboard.writeText(url).catch(() => {});
    notify(en ? 'Music overlay URL copied!' : 'URL /overlay/music disalin!');
  }

  const cur = music?.current;
  const pct = music?.duration_secs > 0 ? Math.min(100, (music.position_secs / music.duration_secs) * 100) : 0;
  const statusColor =
    music?.aeri_status === 'connected'
      ? '#16a34a'
      : music?.aeri_status === 'connecting'
      ? '#d97706'
      : music?.aeri_status === 'error'
      ? '#dc2626'
      : '#71717a';

  return (
    <div className="page-inner stack">
      <div className="card stack">
        <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: 12, flexWrap: 'wrap' }}>
          <div>
            <div className="card-title">{en ? 'Aeri Local WebSocket Sync' : 'Koneksi Aeri (Local WebSocket)'}</div>
            <div className="card-desc">
              {en
                ? 'Keep Aeri open with its opt-in Remote Control enabled on ws://127.0.0.1:26540. Uses 0% CPU when disabled.'
                : 'Buka Aeri lalu aktifkan Remote Control lokal di ws://127.0.0.1:26540. Saat nonaktif, CPU 0%.'}
            </div>
          </div>
          <div className="btn-row">
            <span className="status-badge">
              <span className="dot" style={{ background: statusColor }} />
              <span>{(music?.aeri_status || 'disabled').toUpperCase()}</span>
            </span>
            <button className="btn btn-sm" onClick={() => void api.musicReconnect().then(() => notify(en ? 'Reconnecting...' : 'Menyambung ulang...'))}>
              {en ? 'Reconnect' : 'Sambung Ulang'}
            </button>
            <button className="btn btn-sm" onClick={() => void copyOverlayUrl()}>
              {en ? 'Copy /overlay/music' : 'Salin /overlay/music'}
            </button>
            <button className="btn btn-sm btn-primary" onClick={() => void save()} disabled={saving}>
              {saving ? '...' : en ? 'Save Settings' : 'Simpan'}
            </button>
          </div>
        </div>

        <div className="field-row-3" style={{ alignItems: 'center' }}>
          <label style={{ display: 'flex', alignItems: 'center', gap: 8, fontSize: 13, fontWeight: 600, cursor: 'pointer' }}>
            <input type="checkbox" checked={draft.enabled} onChange={(e) => patch('enabled', e.target.checked)} />
            <span>{en ? 'Enable Aeri Sync' : 'Aktifkan Sinkron Aeri'}</span>
          </label>
          <label style={{ display: 'flex', alignItems: 'center', gap: 8, fontSize: 13, fontWeight: 600, cursor: 'pointer' }}>
            <input type="checkbox" checked={draft.requests_enabled} onChange={(e) => patch('requests_enabled', e.target.checked)} />
            <span>{en ? 'Open Chat Song Requests' : 'Buka Request Lagu Chat'}</span>
          </label>
          <div className="field">
            <label>Aeri WS URL (127.0.0.1)</label>
            <input className="input" value={draft.aeri_ws_url} onChange={(e) => patch('aeri_ws_url', e.target.value)} />
          </div>
        </div>
        {music?.aeri_error && <div style={{ fontSize: 12, color: '#dc2626' }}>{music.aeri_error}</div>}
      </div>

      <div className="grid-2">
        <div className="card stack">
          <div className="card-title">{en ? 'Now Playing' : 'Sedang Diputar'}</div>
          <div style={{ display: 'flex', gap: 14, alignItems: 'center' }}>
            {cur?.cover_url ? (
              <img src={cur.cover_url} alt="" style={{ width: 68, height: 68, borderRadius: 10, objectFit: 'cover', border: '1px solid #d4d4d8' }} />
            ) : (
              <div style={{ width: 68, height: 68, borderRadius: 10, background: '#f4f4f5', display: 'grid', placeItems: 'center', fontSize: 26, fontWeight: 800 }}>♪</div>
            )}
            <div style={{ minWidth: 0, flex: 1 }}>
              <div style={{ fontWeight: 800, fontSize: 16, whiteSpace: 'nowrap', overflow: 'hidden', textOverflow: 'ellipsis' }}>
                {cur?.title || (music?.aeri_connected ? (en ? 'Nothing playing' : 'Belum ada lagu diputar') : (en ? 'Waiting for Aeri...' : 'Menunggu Aeri...'))}
              </div>
              <div style={{ fontSize: 13, color: '#71717a', whiteSpace: 'nowrap', overflow: 'hidden', textOverflow: 'ellipsis' }}>
                {cur?.artist || 'Commands: !play / !req • !skip • !remove / !cancel'}
              </div>
              {cur?.requested_by && (
                <div style={{ fontSize: 11.5, marginTop: 4, fontWeight: 700 }}>
                  {cur.from_gift ? '🎁 ' : ''}Req: @{cur.requested_by} {cur.requester_role ? `· ${cur.requester_role}` : ''}
                </div>
              )}
            </div>
          </div>
          <div>
            <div style={{ height: 7, borderRadius: 4, background: '#e4e4e7', overflow: 'hidden' }}>
              <div style={{ height: '100%', width: `${pct}%`, background: '#09090b' }} />
            </div>
            <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 11, color: '#71717a', marginTop: 4 }}>
              <span>{fmtTime(music?.position_secs || 0)}</span>
              <span>{fmtTime(music?.duration_secs || 0)}</span>
            </div>
          </div>
          <div className="btn-row">
            <button className="btn btn-sm" onClick={() => void ctrl('prev')}>⏮ Prev</button>
            <button className="btn btn-sm" onClick={() => void ctrl('toggle')}>{music?.playing ? '⏸ Pause' : '▶ Play'}</button>
            <button className="btn btn-sm" onClick={() => void ctrl('next')}>Skip ⏭</button>
            <button className="btn btn-sm" onClick={() => void ctrl('shuffle')}>⇄ Shuffle</button>
            <button className="btn btn-sm" onClick={() => void ctrl('repeat')}>↻ Repeat</button>
          </div>
        </div>

        <div className="card stack">
          <div className="card-title">{en ? 'Add / Test Request' : 'Tambah / Tes Request Lagu'}</div>
          <div className="field">
            <label>{en ? 'Title & Artist, YouTube URL, or Spotify Link' : 'Judul & Artis, Link YouTube, atau Link Spotify'}</label>
            <input
              className="input"
              placeholder="Hindia Evaluasi / https://open.spotify.com/track/..."
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === 'Enter') void sendReq(true);
              }}
            />
          </div>
          <div className="grid-2">
            <div className="field">
              <label>{en ? 'Viewer Name' : 'Nama Viewer Tes'}</label>
              <input className="input" value={simUser} onChange={(e) => setSimUser(e.target.value)} />
            </div>
            <div className="field">
              <label>{en ? 'Viewer Category' : 'Kategori Viewer'}</label>
              <select className="input" value={simRole} onChange={(e) => setSimRole(e.target.value)}>
                <option value="everyone">{en ? 'Everyone' : 'Semua Orang'}</option>
                <option value="follower">Follower</option>
                <option value="friend">{en ? 'Friend' : 'Teman'}</option>
                <option value="subscriber">Subscriber / SuperFan</option>
                <option value="moderator">Moderator</option>
                <option value="host">Host</option>
              </select>
            </div>
          </div>
          <div className="btn-row">
            <button className="btn btn-sm btn-primary" disabled={busyReq} onClick={() => void sendReq(true)}>
              {en ? 'Add as Host' : 'Tambah (Host)'}
            </button>
            <button className="btn btn-sm" disabled={busyReq} onClick={() => void sendReq(false)}>
              {en ? 'Test as Viewer' : 'Tes sbg Viewer'}
            </button>
            <button
              className="btn btn-sm"
              onClick={() =>
                void api
                  .musicGrantCredit({ user: simUser.trim() || 'Viewer', gift_name: draft.gift_required_name || 'Rose', coins: draft.gift_min_coins })
                  .then(() => notify(en ? 'Simulated gift credit granted!' : 'Kredit gift simulasi ditambahkan!'))
              }
            >
              {en ? '+Gift Credit' : '+Kredit Gift'}
            </button>
          </div>
          {music?.last_feedback && (
            <div style={{ fontSize: 12, color: music.last_feedback_err ? '#dc2626' : '#16a34a' }}>{music.last_feedback}</div>
          )}
          <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 11.5, color: '#71717a' }}>
            <span>{en ? 'Requests:' : 'Total Request:'} {music?.total_requests || 0}</span>
            <span>
              {en ? 'Gift credit users:' : 'User Kredit Gift:'} {music?.gift_credit_users || 0}{' '}
              <button className="btn btn-sm" style={{ padding: '2px 7px', marginLeft: 6 }} onClick={() => void api.musicClearCredits()}>
                Reset
              </button>
            </span>
          </div>
        </div>
      </div>

      <div className="card stack">
        <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
          <div className="card-title">{en ? `Up Next Queue (${music?.up_next?.length || 0})` : `Daftar Antrean Lagu (${music?.up_next?.length || 0})`}</div>
          <span style={{ fontSize: 12, color: '#71717a' }}>!play / !req • !skip • !remove / !cancel</span>
        </div>
        {(music?.up_next || []).length === 0 ? (
          <div style={{ fontSize: 13, color: '#71717a' }}>
            {en ? 'Queue is empty.' : 'Antrean masih kosong.'}
          </div>
        ) : (
          <div className="stack" style={{ gap: 6 }}>
            {music.up_next.map((q, i) => (
              <div
                key={`${q.id}-${q.index ?? i}`}
                style={{
                  display: 'flex',
                  alignItems: 'center',
                  gap: 10,
                  padding: '8px 12px',
                  borderRadius: 9,
                  background: '#fafafa',
                  border: '1px solid #e4e4e7',
                }}
              >
                <strong style={{ width: 28, fontSize: 12.5 }}>#{i + 1}</strong>
                <div style={{ flex: 1, minWidth: 0 }}>
                  <div style={{ fontWeight: 700, fontSize: 13, whiteSpace: 'nowrap', overflow: 'hidden', textOverflow: 'ellipsis' }}>{q.title || q.id}</div>
                  <div style={{ fontSize: 11.5, color: '#71717a', whiteSpace: 'nowrap', overflow: 'hidden', textOverflow: 'ellipsis' }}>
                    {q.artist}
                    {q.requested_by ? ` • ${q.from_gift ? '🎁 ' : ''}req @${q.requested_by}` : ''}
                  </div>
                </div>
                <span style={{ fontSize: 12, color: '#71717a' }}>{q.duration_secs > 0 ? fmtTime(q.duration_secs) : '--:--'}</span>
                <button className="btn btn-sm" onClick={() => void ctrl('jump', { value: q.index ?? i, id: q.id })}>▶</button>
                <button className="btn btn-sm" onClick={() => void ctrl('remove', { value: q.index ?? i, id: q.id })}>✕</button>
              </div>
            ))}
          </div>
        )}
      </div>

      <div className="grid-2">
        <div className="card stack">
          <div className="card-title">{en ? 'Viewer Categories Allowed (!play / !req)' : 'Kategori Viewer Boleh Request (!play / !req)'}</div>
          <div className="grid-2" style={{ gap: 8 }}>
            <label style={{ display: 'flex', alignItems: 'center', gap: 8, fontSize: 13, fontWeight: 600, cursor: 'pointer' }}><input type="checkbox" checked={draft.allow_everyone} onChange={(e) => patch('allow_everyone', e.target.checked)} /><span>{en ? 'Everyone' : 'Semua Orang'}</span></label>
            <label style={{ display: 'flex', alignItems: 'center', gap: 8, fontSize: 13, fontWeight: 600, cursor: 'pointer' }}><input type="checkbox" checked={draft.allow_follower} onChange={(e) => patch('allow_follower', e.target.checked)} /><span>Follower</span></label>
            <label style={{ display: 'flex', alignItems: 'center', gap: 8, fontSize: 13, fontWeight: 600, cursor: 'pointer' }}><input type="checkbox" checked={draft.allow_friend} onChange={(e) => patch('allow_friend', e.target.checked)} /><span>{en ? 'Friend (Mutual)' : 'Teman (Saling Follow)'}</span></label>
            <label style={{ display: 'flex', alignItems: 'center', gap: 8, fontSize: 13, fontWeight: 600, cursor: 'pointer' }}><input type="checkbox" checked={draft.allow_subscriber} onChange={(e) => patch('allow_subscriber', e.target.checked)} /><span>Subscriber / SuperFan</span></label>
            <label style={{ display: 'flex', alignItems: 'center', gap: 8, fontSize: 13, fontWeight: 600, cursor: 'pointer' }}><input type="checkbox" checked={draft.allow_moderator} onChange={(e) => patch('allow_moderator', e.target.checked)} /><span>Moderator</span></label>
            <label style={{ display: 'flex', alignItems: 'center', gap: 8, fontSize: 13, fontWeight: 600, cursor: 'pointer' }}><input type="checkbox" checked={draft.allow_gift} onChange={(e) => patch('allow_gift', e.target.checked)} /><span>Gift / Coin</span></label>
          </div>
          <div className="grid-2">
            <div className="field">
              <label>{en ? 'Min Coins' : 'Min. Koin Gift'}</label>
              <input className="input" type="number" min={1} value={draft.gift_min_coins} onChange={(e) => patch('gift_min_coins', Number(e.target.value) || 1)} />
            </div>
            <div className="field">
              <label>{en ? 'Specific Gift (optional)' : 'Nama Gift Tertentu (opsional)'}</label>
              <input className="input" placeholder="Rose / Doughnut" value={draft.gift_required_name} onChange={(e) => patch('gift_required_name', e.target.value)} />
            </div>
          </div>
          <label style={{ display: 'flex', alignItems: 'center', gap: 8, fontSize: 13, fontWeight: 600, cursor: 'pointer' }}>
            <input type="checkbox" checked={draft.gift_consume_credit} onChange={(e) => patch('gift_consume_credit', e.target.checked)} />
            <span>{en ? 'Consume coin/gift credit per request' : 'Potong kredit gift/koin tiap 1 request'}</span>
          </label>
          <div className="card-title" style={{ marginTop: 8 }}>{en ? 'Who Can !skip' : 'Izin Command !skip'}</div>
          <div className="grid-2" style={{ gap: 8 }}>
            <label style={{ display: 'flex', alignItems: 'center', gap: 8, fontSize: 13, fontWeight: 600, cursor: 'pointer' }}><input type="checkbox" checked={draft.skip_allow_requester} onChange={(e) => patch('skip_allow_requester', e.target.checked)} /><span>Requester</span></label>
            <label style={{ display: 'flex', alignItems: 'center', gap: 8, fontSize: 13, fontWeight: 600, cursor: 'pointer' }}><input type="checkbox" checked={draft.skip_allow_moderator} onChange={(e) => patch('skip_allow_moderator', e.target.checked)} /><span>Moderator</span></label>
            <label style={{ display: 'flex', alignItems: 'center', gap: 8, fontSize: 13, fontWeight: 600, cursor: 'pointer' }}><input type="checkbox" checked={draft.skip_allow_subscriber} onChange={(e) => patch('skip_allow_subscriber', e.target.checked)} /><span>Subscriber / SuperFan</span></label>
            <label style={{ display: 'flex', alignItems: 'center', gap: 8, fontSize: 13, fontWeight: 600, cursor: 'pointer' }}><input type="checkbox" checked={draft.skip_allow_everyone} onChange={(e) => patch('skip_allow_everyone', e.target.checked)} /><span>{en ? 'Everyone' : 'Semua Orang'}</span></label>
          </div>
        </div>

        <div className="card stack">
          <div className="card-title">{en ? 'Commands, Limits & Overlay' : 'Command, Moderasi & Overlay'}</div>
          <div className="field-row-3">
            <div className="field"><label>Alias Req</label><input className="input" value={draft.req_prefix} onChange={(e) => patch('req_prefix', e.target.value)} /></div>
            <div className="field"><label>Alias Skip</label><input className="input" value={draft.skip_prefix} onChange={(e) => patch('skip_prefix', e.target.value)} /></div>
            <div className="field"><label>Alias Remove</label><input className="input" value={draft.remove_prefix} onChange={(e) => patch('remove_prefix', e.target.value)} /></div>
          </div>
          <div className="field-row-3">
            <div className="field"><label>Cooldown (s)</label><input className="input" type="number" min={0} value={draft.cooldown_secs} onChange={(e) => patch('cooldown_secs', Number(e.target.value) || 0)} /></div>
            <div className="field"><label>Max Queue</label><input className="input" type="number" min={1} max={50} value={draft.max_queue_size} onChange={(e) => patch('max_queue_size', Number(e.target.value) || 20)} /></div>
            <div className="field"><label>Max Dur (s)</label><input className="input" type="number" min={0} value={draft.max_duration_secs} onChange={(e) => patch('max_duration_secs', Number(e.target.value) || 0)} /></div>
          </div>
          <div className="field-row-3" style={{ gap: 6 }}>
            <label style={{ display: 'flex', alignItems: 'center', gap: 8, fontSize: 13, fontWeight: 600, cursor: 'pointer' }}><input type="checkbox" checked={draft.anti_duplicate} onChange={(e) => patch('anti_duplicate', e.target.checked)} /><span>Anti-Dup</span></label>
            <label style={{ display: 'flex', alignItems: 'center', gap: 8, fontSize: 13, fontWeight: 600, cursor: 'pointer' }}><input type="checkbox" checked={draft.show_cover} onChange={(e) => patch('show_cover', e.target.checked)} /><span>Cover</span></label>
            <label style={{ display: 'flex', alignItems: 'center', gap: 8, fontSize: 13, fontWeight: 600, cursor: 'pointer' }}><input type="checkbox" checked={draft.show_progress} onChange={(e) => patch('show_progress', e.target.checked)} /><span>Progress</span></label>
            <label style={{ display: 'flex', alignItems: 'center', gap: 8, fontSize: 13, fontWeight: 600, cursor: 'pointer' }}><input type="checkbox" checked={draft.show_requester} onChange={(e) => patch('show_requester', e.target.checked)} /><span>Requester</span></label>
            <label style={{ display: 'flex', alignItems: 'center', gap: 8, fontSize: 13, fontWeight: 600, cursor: 'pointer' }}><input type="checkbox" checked={draft.show_queue} onChange={(e) => patch('show_queue', e.target.checked)} /><span>{en ? 'Queue List' : 'List Antrean'}</span></label>
          </div>
          <div className="field-row-3">
            <div className="field">
              <label>Layout</label>
              <select className="input" value={draft.layout} onChange={(e) => patch('layout', e.target.value)}>
                <option value="card">Card</option>
                <option value="compact">Compact</option>
                <option value="pill">Pill</option>
              </select>
            </div>
            <div className="field">
              <label>{en ? 'Queue Shown' : 'Antrean Tampil'}</label>
              <input className="input" type="number" min={1} max={10} value={draft.queue_visible_count} onChange={(e) => patch('queue_visible_count', Number(e.target.value) || 5)} />
            </div>
            <div className="field">
              <label>Opacity ({Math.round(draft.bg_opacity * 100)}%)</label>
              <input type="range" min={0} max={1} step={0.02} value={draft.bg_opacity} onChange={(e) => patch('bg_opacity', Number(e.target.value))} />
            </div>
          </div>
          <div className="field-row-3">
            <div className="field"><label>BG Color</label><input className="input" type="color" value={draft.bg_color} onChange={(e) => patch('bg_color', e.target.value)} /></div>
            <div className="field"><label>Text Color</label><input className="input" type="color" value={draft.text_color} onChange={(e) => patch('text_color', e.target.value)} /></div>
            <div className="field"><label>Accent</label><input className="input" type="color" value={draft.accent_color} onChange={(e) => patch('accent_color', e.target.value)} /></div>
          </div>
        </div>
      </div>
    </div>
  );
}
