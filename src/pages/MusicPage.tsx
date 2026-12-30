import { useCallback, useEffect, useState } from 'react';
import { api, overlayBaseUrl } from '../api';
import type { AppConfig, Language, MusicOverlayConfig, MusicSearchCandidate, MusicState } from '../types';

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
  builtin_player_enabled: true,
  builtin_volume: 0.8,
  output_device: '',
  req_prefix: '!req',
  skip_prefix: '!skip',
  remove_prefix: '!remove',
  up_prefix: '!up',
  allow_everyone: true,
  allow_follower: true,
  allow_friend: true,
  allow_subscriber: true,
  allow_moderator: true,
  allow_top_gifter: true,
  skip_allow_everyone: false,
  skip_allow_follower: false,
  skip_allow_friend: false,
  skip_allow_subscriber: false,
  skip_allow_moderator: true,
  skip_allow_top_gifter: true,
  skip_allow_requester: true,
  revoke_allow_everyone: false,
  revoke_allow_follower: false,
  revoke_allow_friend: false,
  revoke_allow_subscriber: false,
  revoke_allow_moderator: true,
  revoke_allow_top_gifter: true,
  revoke_allow_requester: true,
  up_enabled: true,
  up_mode: 'top',
  top_gifter_max_rank: 1,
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
  const [searching, setSearching] = useState(false);
  const [searchResults, setSearchResults] = useState<MusicSearchCandidate[]>([]);
  const [simUser, setSimUser] = useState('RizkyGaming');
  const [simRole, setSimRole] = useState('everyone');
  const [busyReq, setBusyReq] = useState(false);
  const [showWebPlayer, setShowWebPlayer] = useState(false);
  const [downloadingYtdlp, setDownloadingYtdlp] = useState(false);
  const [dragIdx, setDragIdx] = useState<number | null>(null);
  const [dragOverIdx, setDragOverIdx] = useState<number | null>(null);
  const [outputs, setOutputs] = useState<string[]>([]);
  const [defaultOutput, setDefaultOutput] = useState<string | null>(null);
  const [outputLoading, setOutputLoading] = useState(false);

  const loadOutputs = useCallback(async () => {
    setOutputLoading(true);
    try {
      const res = await api.getAudioOutputs();
      setOutputs(Array.isArray(res.devices) ? res.devices : []);
      setDefaultOutput(res.default_device ?? null);
    } catch {
      // ignore transient error
    } finally {
      setOutputLoading(false);
    }
  }, []);

  useEffect(() => {
    void loadOutputs();
  }, [loadOutputs]);

  const patch = <K extends keyof MusicOverlayConfig>(key: K, val: MusicOverlayConfig[K]) => {
    setDraft((prev) => ({ ...prev, [key]: val }));
  };

  async function selectOutputDevice(nextDev: string) {
    const nextDraft = { ...draft, output_device: nextDev };
    setDraft(nextDraft);
    try {
      await onSaveConfig({ ...config, music: nextDraft });
      notify(
        nextDev
          ? en ? `Private music output: ${nextDev}` : `Output musik privat: ${nextDev}`
          : en ? 'Music output: System default' : 'Output musik: Default sistem',
      );
    } catch (e) {
      notify(e instanceof Error ? e.message : 'Save error');
    }
  }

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

  async function doSearch() {
    if (!query.trim()) return;
    setSearching(true);
    try {
      const res = await api.musicSearch(query.trim(), 8);
      setSearchResults(res.results || []);
      if ((res.results || []).length === 0) notify(en ? 'No songs found.' : 'Lagu tidak ditemukan.');
    } catch (e) {
      notify(e instanceof Error ? e.message : 'Search failed');
    } finally {
      setSearching(false);
    }
  }

  async function addCandidate(c: MusicSearchCandidate, asRequest: boolean) {
    try {
      if (asRequest) {
        const res = await api.musicRequest({
          query: `https://www.youtube.com/watch?v=${c.video_id}`,
          user: 'Host',
          role: 'host',
          bypass: true,
        });
        notify(res.message);
      } else {
        await api.musicPlaylistAdd({
          query: c.title,
          video_id: c.video_id,
          title: c.title,
          artist: c.artist,
          duration_secs: c.duration_secs,
          cover_url: c.cover_url,
        });
        notify(en ? `"${c.title}" added to Playlist` : `"${c.title}" ditambah ke Playlist`);
      }
      setSearchResults([]);
      setQuery('');
    } catch (e) {
      notify(e instanceof Error ? e.message : 'Failed adding song');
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
      setSearchResults([]);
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
      notify(e instanceof Error ? e.message : 'Player control failed');
    }
  }

  async function moveReq(from: number, to: number) {
    if (from === to || from < 0 || to < 0) return;
    try {
      await api.musicReorder(from, to);
    } catch (e) {
      notify(e instanceof Error ? e.message : 'Reorder failed');
    }
  }

  async function boostReq(idx: number) {
    try {
      const res = await api.musicUp({ index: idx + 1, user: 'Host', role: 'host', bypass: true });
      notify(res.message);
    } catch (e) {
      notify(e instanceof Error ? e.message : 'Boost failed');
    }
  }

  async function handleDownloadYtdlp() {
    setDownloadingYtdlp(true);
    try {
      const res = await api.musicDownloadYtdlp();
      notify(en ? `yt-dlp ready: ${res.path}` : `yt-dlp siap dipakai!`);
    } catch (e) {
      notify(e instanceof Error ? e.message : String(e));
    } finally {
      setDownloadingYtdlp(false);
    }
  }

  const cur = music?.current;
  const reqQueue = music?.request_queue || [];
  const plQueue = music?.playlist_queue || [];
  const pct = music?.duration_secs > 0 ? Math.min(100, (music.position_secs / music.duration_secs) * 100) : 0;
  const statusColor =
    music?.aeri_status === 'connected' ? '#16a34a' : music?.aeri_status === 'connecting' ? '#d97706' : music?.aeri_status === 'error' ? '#dc2626' : '#71717a';
  const base = overlayBaseUrl(config.server_port);
  const srcLabel = music?.aeri_connected ? 'AERI ASLI (PRIORITAS)' : music?.player_source === 'web' ? 'WEB PLAYER' : music?.player_source === 'builtin' ? 'BUILTIN PLAYER' : 'SIAP';

  return (
    <div className="page-inner stack">
      {/* Player Engine & Aeri Sync */}
      <div className="card stack">
        <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: 10, flexWrap: 'wrap' }}>
          <div>
            <div className="card-title">{en ? 'Built-in Player & Aeri Auto-Sync' : 'Built-in Music Player & Sinkron Aeri'}</div>
            <div className="card-desc">
              {en
                ? 'Play directly inside Forminge. Whenever external Aeri (ws://127.0.0.1:26540) opens, it auto-syncs and takes priority.'
                : 'Putar lagu langsung tanpa buka Aeri asli. Bila Aeri asli terbuka, otomatis sinkron & diprioritaskan.'}
            </div>
          </div>
          <div className="btn-row" style={{ flexWrap: 'wrap' }}>
            <span className="status-badge">
              <span className="dot" style={{ background: statusColor }} />
              <span>{srcLabel}</span>
            </span>
            <button className="btn btn-sm" onClick={() => void api.musicReconnect().then(() => notify(en ? 'Reconnecting...' : 'Menyambung ulang Aeri...'))}>
              {en ? 'Reconnect Aeri' : 'Sambung Aeri'}
            </button>
            <button className="btn btn-sm" disabled={downloadingYtdlp} onClick={() => void handleDownloadYtdlp()}>
              {downloadingYtdlp
                ? en ? 'Preparing...' : 'Menyiapkan...'
                : music?.ytdlp_available
                ? en ? 'Audio Ready ✓' : 'Audio Siap ✓'
                : en ? 'Prepare Audio' : 'Siapkan Audio'}
            </button>
            <button className="btn btn-sm" onClick={() => setShowWebPlayer((v) => !v)} title={en ? 'Optional backup YouTube embed if built-in yt-dlp audio is blocked' : 'Cadangan pemutar YouTube web jika audio bawaan diblokir'}>
              {showWebPlayer ? (en ? 'Hide Backup Web' : 'Tutup Cadangan Web') : (en ? 'Web Backup' : 'Cadangan Web')}
            </button>
            <button className="btn btn-sm" onClick={() => void navigator.clipboard.writeText(`${base}/overlay/music`).then(() => notify(en ? 'Copied!' : 'URL disalin!'))}>
              /overlay/music
            </button>
            <button className="btn btn-sm btn-primary" onClick={() => void save()} disabled={saving}>
              {saving ? '...' : en ? 'Save' : 'Simpan'}
            </button>
          </div>
        </div>

        <div className="field-row-3" style={{ alignItems: 'center' }}>
          <label style={{ display: 'flex', alignItems: 'center', gap: 7, fontSize: 12.5, fontWeight: 600 }}>
            <input type="checkbox" checked={draft.builtin_player_enabled} onChange={(e) => patch('builtin_player_enabled', e.target.checked)} />
            <span>{en ? 'Built-in Player' : 'Aktifkan Built-in Player'}</span>
          </label>
          <label style={{ display: 'flex', alignItems: 'center', gap: 7, fontSize: 12.5, fontWeight: 600 }}>
            <input type="checkbox" checked={draft.enabled} onChange={(e) => patch('enabled', e.target.checked)} />
            <span>{en ? 'Auto-Sync External Aeri' : 'Sinkron Aeri Asli'}</span>
          </label>
          <div className="field">
            <label>Aeri WS URL</label>
            <input className="input" value={draft.aeri_ws_url} onChange={(e) => patch('aeri_ws_url', e.target.value)} />
          </div>
        </div>
        <div className="field" style={{ maxWidth: 480 }}>
          <label style={{ fontSize: 12, fontWeight: 700 }}>
            {en ? 'Private Audio Output (Headset / Speaker)' : 'Output Audio Privat (Headset / Speaker)'}
          </label>
          <div style={{ display: 'flex', gap: 6, alignItems: 'center' }}>
            <select
              className="select"
              style={{ flex: 1 }}
              value={draft.output_device || ''}
              onChange={(e) => void selectOutputDevice(e.target.value)}
            >
              <option value="">
                {en
                  ? `System Default${defaultOutput ? ` (${defaultOutput})` : ''}`
                  : `Default Sistem${defaultOutput ? ` (${defaultOutput})` : ''}`}
              </option>
              {draft.output_device && !outputs.includes(draft.output_device) && (
                <option value={draft.output_device}>
                  {draft.output_device} ({en ? 'not detected' : 'tidak terdeteksi'})
                </option>
              )}
              {outputs.map((d) => (
                <option key={d} value={d}>{d}</option>
              ))}
            </select>
            <button
              className="btn btn-sm"
              type="button"
              disabled={outputLoading}
              onClick={() => void loadOutputs()}
              title={en ? 'Refresh audio devices' : 'Muat ulang perangkat audio'}
            >
              {outputLoading ? '...' : '↻'}
            </button>
          </div>
          <div style={{ fontSize: 11, color: '#71717a', lineHeight: 1.35 }}>
            {en
              ? 'Route built-in music straight to your headphones (do not capture that device in OBS / TikTok Live Studio if you want private listening).'
              : 'Arahkan musik built-in khusus ke headset Anda (jangan tangkap perangkat headset itu di OBS / TikTok Live Studio agar hanya Anda yang dengar).'}
          </div>
        </div>
        <div style={{ fontSize: 11.5, color: '#52525b', lineHeight: 1.4 }}>
          {en
            ? 'Built-in audio plays directly inside Forminge (official yt-dlp is auto-downloaded & SHA-256 verified on first play, then refreshed weekly). When external Aeri is open, it auto-syncs and gets priority. "Web Backup" is only an optional fallback if yt-dlp is blocked.'
            : 'Musik langsung diputar di Forminge tanpa perlu buka Aeri (yt-dlp resmi otomatis diunduh & cek SHA-256 saat pertama dipakai, lalu auto-refresh mingguan). Jika Aeri asli terbuka, otomatis sinkron & diberi prioritas penuh. "Cadangan Web" hanya opsi cadangan jika yt-dlp diblokir.'}
        </div>

        {showWebPlayer && (
          <div style={{ borderRadius: 10, overflow: 'hidden', border: '1px solid #e4e4e7', height: 290 }}>
            <iframe title="Web Music Player" src={`${base}/player`} allow="autoplay" style={{ width: '100%', height: '100%', border: 0 }} />
          </div>
        )}
      </div>

      {/* Now Playing + Search / Request */}
      <div className="grid-2">
        <div className="card stack">
          <div className="card-title">{en ? 'Now Playing' : 'Sedang Diputar'}</div>
          <div style={{ display: 'flex', gap: 12, alignItems: 'center' }}>
            {cur?.cover_url ? (
              <img src={cur.cover_url} alt="" style={{ width: 62, height: 62, borderRadius: 10, objectFit: 'cover', border: '1px solid #d4d4d8' }} />
            ) : (
              <div style={{ width: 62, height: 62, borderRadius: 10, background: '#f4f4f5', display: 'grid', placeItems: 'center', fontSize: 24, fontWeight: 800 }}>♪</div>
            )}
            <div style={{ minWidth: 0, flex: 1 }}>
              <div style={{ fontWeight: 800, fontSize: 15, whiteSpace: 'nowrap', overflow: 'hidden', textOverflow: 'ellipsis' }}>
                {cur?.title || (en ? 'Nothing playing' : 'Belum ada lagu diputar')}
              </div>
              <div style={{ fontSize: 12.5, color: '#71717a', whiteSpace: 'nowrap', overflow: 'hidden', textOverflow: 'ellipsis' }}>
                {cur?.artist || '!play / !req • !skip • !revoke / ;revoke • !up / ;up'}
              </div>
              {cur?.requested_by && (
                <div style={{ fontSize: 11, marginTop: 3, fontWeight: 700 }}>
                  {cur.boosted ? '⚡ ' : ''}Req: @{cur.requested_by} {cur.requester_role ? `· ${cur.requester_role}` : ''}
                </div>
              )}
            </div>
          </div>
          <div>
            <div style={{ height: 6, borderRadius: 4, background: '#e4e4e7', overflow: 'hidden' }}>
              <div style={{ height: '100%', width: `${pct}%`, background: '#09090b' }} />
            </div>
            <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 11, color: '#71717a', marginTop: 3 }}>
              <span>{fmtTime(music?.position_secs || 0)}</span>
              <span>{fmtTime(music?.duration_secs || 0)}</span>
            </div>
          </div>
          <div style={{ display: 'flex', alignItems: 'center', gap: 6, flexWrap: 'wrap' }}>
            <button className="btn btn-sm" onClick={() => void ctrl('prev')}>⏮</button>
            <button className="btn btn-sm btn-primary" onClick={() => void ctrl('toggle')}>{music?.playing ? '⏸ Pause' : '▶ Play'}</button>
            <button className="btn btn-sm" onClick={() => void ctrl('next')}>⏭ Skip</button>
            <span style={{ fontSize: 11, color: '#71717a', marginLeft: 'auto' }}>Vol {Math.round((draft.builtin_volume ?? 0.8) * 100)}%</span>
            <input
              type="range" min={0} max={1} step={0.05}
              value={draft.builtin_volume}
              onChange={(e) => {
                const v = Number(e.target.value);
                patch('builtin_volume', v);
                void ctrl('volume', { value: v });
              }}
              style={{ width: 92 }}
            />
          </div>
        </div>

        <div className="card stack">
          <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
            <div className="card-title">{en ? 'Search & Request' : 'Cari Judul / Artis / Link'}</div>
            <span style={{ fontSize: 11.5, fontWeight: 700, color: '#92400e' }}>
              👑 Top #1: {music?.top_gifter_name || '-'}
            </span>
          </div>
          <div style={{ display: 'flex', gap: 6 }}>
            <input
              className="input"
              placeholder="Hindia Evaluasi / URL YouTube / Spotify..."
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === 'Enter') void doSearch();
              }}
            />
            <button className="btn btn-sm" disabled={searching} onClick={() => void doSearch()}>
              {searching ? '...' : en ? 'Search' : 'Cari'}
            </button>
          </div>

          {searchResults.length > 0 && (
            <div className="stack" style={{ gap: 5, maxHeight: 210, overflowY: 'auto', paddingRight: 4 }}>
              {searchResults.map((c) => (
                <div key={c.video_id} style={{ display: 'flex', alignItems: 'center', gap: 8, padding: '6px 8px', borderRadius: 8, background: '#fafafa', border: '1px solid #e4e4e7' }}>
                  <div style={{ flex: 1, minWidth: 0 }}>
                    <div style={{ fontWeight: 700, fontSize: 12, whiteSpace: 'nowrap', overflow: 'hidden', textOverflow: 'ellipsis' }}>{c.title}</div>
                    <div style={{ fontSize: 10.5, color: '#71717a' }}>{c.artist} • {c.duration_secs > 0 ? fmtTime(c.duration_secs) : '--:--'}</div>
                  </div>
                  <button className="btn btn-sm btn-primary" style={{ padding: '2px 7px' }} onClick={() => void addCandidate(c, true)}>+Req</button>
                  <button className="btn btn-sm" style={{ padding: '2px 7px' }} onClick={() => void addCandidate(c, false)}>+PL</button>
                </div>
              ))}
            </div>
          )}

          <div className="grid-2">
            <div className="field">
              <label>{en ? 'Viewer' : 'Nama Viewer Tes'}</label>
              <input className="input" value={simUser} onChange={(e) => setSimUser(e.target.value)} />
            </div>
            <div className="field">
              <label>{en ? 'Role' : 'Kategori Viewer'}</label>
              <select className="input" value={simRole} onChange={(e) => setSimRole(e.target.value)}>
                <option value="everyone">Semua Orang</option>
                <option value="follower">Follower</option>
                <option value="friend">Teman</option>
                <option value="subscriber">Subscriber / SuperFan</option>
                <option value="moderator">Moderator</option>
                <option value="top_gifter">Top Gift No.1</option>
                <option value="host">Host</option>
              </select>
            </div>
          </div>
          <div className="btn-row">
            <button className="btn btn-sm btn-primary" disabled={busyReq} onClick={() => void sendReq(true)}>+ Request (Host)</button>
            <button className="btn btn-sm" disabled={busyReq} onClick={() => void sendReq(false)}>Tes sbg Viewer</button>
            <label style={{ display: 'flex', alignItems: 'center', gap: 6, fontSize: 12, fontWeight: 600, marginLeft: 'auto' }}>
              <input type="checkbox" checked={draft.requests_enabled} onChange={(e) => patch('requests_enabled', e.target.checked)} />
              <span>{en ? 'Open !req' : 'Buka Request'}</span>
            </label>
          </div>
          {music?.last_feedback && (
            <div style={{ fontSize: 11.5, color: music.last_feedback_err ? '#dc2626' : '#16a34a' }}>{music.last_feedback}</div>
          )}
        </div>
      </div>

      {/* Dual Separate Queues — capped to ~10 visible rows + smooth vertical scroll */}
      <div className="grid-2">
        <div className="card stack">
          <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: 8 }}>
            <div className="card-title">Antrean Request (PRIORITAS • {reqQueue.length})</div>
            <span style={{ fontSize: 11, color: '#71717a' }}>{en ? 'Drag to reorder (Host)' : 'Seret untuk urutkan (Host)'}</span>
          </div>
          {reqQueue.length === 0 ? (
            <div style={{ fontSize: 12.5, color: '#71717a' }}>{en ? 'No viewer requests yet.' : 'Belum ada request penonton (!play / !req).'}</div>
          ) : (
            <div className="stack" style={{ gap: 5, maxHeight: 410, overflowY: 'auto', paddingRight: 4 }}>
              {reqQueue.map((q, i) => (
                <div
                  key={`${q.id}-req-${i}`}
                  draggable
                  onDragStart={() => setDragIdx(i)}
                  onDragOver={(e) => {
                    e.preventDefault();
                    setDragOverIdx(i);
                  }}
                  onDragLeave={() => setDragOverIdx((curOver) => (curOver === i ? null : curOver))}
                  onDrop={(e) => {
                    e.preventDefault();
                    if (dragIdx !== null && dragIdx !== i) void moveReq(dragIdx, i);
                    setDragIdx(null);
                    setDragOverIdx(null);
                  }}
                  onDragEnd={() => {
                    setDragIdx(null);
                    setDragOverIdx(null);
                  }}
                  style={{
                    display: 'flex',
                    alignItems: 'center',
                    gap: 6,
                    padding: '6px 8px',
                    borderRadius: 8,
                    background: dragOverIdx === i ? '#dbeafe' : q.boosted ? '#fef3c7' : '#fafafa',
                    border: dragOverIdx === i ? '1.5px solid #2563eb' : q.boosted ? '1px solid #f59e0b' : '1px solid #e4e4e7',
                    cursor: 'grab',
                    minHeight: 36,
                  }}
                >
                  <span style={{ opacity: 0.45, fontSize: 12, userSelect: 'none' }}>⋮⋮</span>
                  <strong style={{ width: 22, fontSize: 11.5 }}>#{i + 1}</strong>
                  <div style={{ flex: 1, minWidth: 0 }}>
                    <div style={{ fontWeight: 700, fontSize: 12, whiteSpace: 'nowrap', overflow: 'hidden', textOverflow: 'ellipsis' }}>
                      {q.boosted ? '⚡ ' : ''}{q.title || q.id}
                    </div>
                    <div style={{ fontSize: 10.5, color: '#71717a', whiteSpace: 'nowrap', overflow: 'hidden', textOverflow: 'ellipsis' }}>
                      {q.artist}{q.requested_by ? ` • @${q.requested_by}` : ''}
                    </div>
                  </div>
                  <button className="btn btn-sm" style={{ padding: '2px 5px' }} disabled={i === 0} onClick={() => void moveReq(i, i - 1)}>▲</button>
                  <button className="btn btn-sm" style={{ padding: '2px 5px' }} disabled={i === reqQueue.length - 1} onClick={() => void moveReq(i, i + 1)}>▼</button>
                  <button className="btn btn-sm" style={{ padding: '2px 5px' }} title="!up" onClick={() => void boostReq(i)}>⚡</button>
                  <button className="btn btn-sm" style={{ padding: '2px 5px' }} onClick={() => void ctrl('remove', { value: q.index ?? i, id: q.id })}>✕</button>
                </div>
              ))}
            </div>
          )}
        </div>

        <div className="card stack">
          <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: 8 }}>
            <div className="card-title">Playlist / Rekomendasi ({plQueue.length})</div>
            <span style={{ fontSize: 11, color: '#71717a' }}>{en ? 'Plays when Request is empty' : 'Diputar saat Request kosong'}</span>
          </div>
          {plQueue.length === 0 ? (
            <div style={{ fontSize: 12.5, color: '#71717a' }}>{en ? 'No playlist songs yet. Search above and click +PL.' : 'Belum ada playlist latar. Cari lagu di atas → klik +PL.'}</div>
          ) : (
            <div className="stack" style={{ gap: 5, maxHeight: 410, overflowY: 'auto', paddingRight: 4 }}>
              {plQueue.map((q, i) => (
                <div
                  key={`${q.id}-pl-${i}`}
                  style={{ display: 'flex', alignItems: 'center', gap: 8, padding: '6px 9px', borderRadius: 8, background: '#fafafa', border: '1px solid #e4e4e7', minHeight: 36 }}
                >
                  <strong style={{ width: 22, fontSize: 11.5, color: '#71717a' }}>#{i + 1}</strong>
                  <div style={{ flex: 1, minWidth: 0 }}>
                    <div style={{ fontWeight: 700, fontSize: 12, whiteSpace: 'nowrap', overflow: 'hidden', textOverflow: 'ellipsis' }}>{q.title || q.id}</div>
                    <div style={{ fontSize: 10.5, color: '#71717a' }}>{q.artist} • {q.duration_secs > 0 ? fmtTime(q.duration_secs) : '--:--'}</div>
                  </div>
                  <button className="btn btn-sm" style={{ padding: '2px 6px' }} onClick={() => void api.musicPlaylistRemove(i)}>✕</button>
                </div>
              ))}
            </div>
          )}
        </div>
      </div>

      {/* Permissions & Appearance */}
      <div className="grid-2">
        <div className="card stack">
          {(() => {
            const topRank = Math.max(1, Math.min(20, Number(draft.top_gifter_max_rank) || 1));
            const topLabel = topRank <= 1 ? 'Top Gift No.1' : `Top Gift (1–${topRank})`;
            return (
              <>
                <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: 8, flexWrap: 'wrap', paddingBottom: 6, borderBottom: '1px solid #e4e4e7' }}>
                  <div style={{ fontSize: 12.5, fontWeight: 700 }}>
                    {en ? 'Custom Top Gift Rank Tier:' : 'Batas Peringkat Top Gift:'}{' '}
                    <span className="pill" style={{ background: '#fef3c7', color: '#92400e', fontWeight: 800, fontSize: 11 }}>
                      {topRank <= 1 ? 'Top #1' : `Top 1–${topRank}`}
                    </span>
                  </div>
                  <div className="btn-row" style={{ gap: 4, alignItems: 'center', flexWrap: 'wrap' }}>
                    {[1, 3, 5, 10].map((n) => (
                      <button
                        key={n}
                        className={`btn btn-sm ${topRank === n ? 'btn-primary' : ''}`}
                        onClick={() => patch('top_gifter_max_rank', n)}
                      >
                        Top {n === 1 ? '1' : `1–${n}`}
                      </button>
                    ))}
                    <input
                      className="input"
                      type="number"
                      min={1}
                      max={20}
                      style={{ width: 62, padding: '4px 7px', fontSize: 12 }}
                      value={topRank}
                      onChange={(e) => patch('top_gifter_max_rank', Math.max(1, Math.min(20, Number(e.target.value) || 1)))}
                    />
                  </div>
                </div>

                <div className="card-title">{en ? 'Who Can Request (!play / !req)' : 'Izin !req / !play (6 Kategori)'}</div>
                <div className="grid-2" style={{ gap: 7 }}>
                  {([
                    ['allow_everyone', 'Semua Orang'],
                    ['allow_follower', 'Follower'],
                    ['allow_friend', 'Teman'],
                    ['allow_subscriber', 'Subscriber / SuperFan'],
                    ['allow_moderator', 'Moderator'],
                    ['allow_top_gifter', topLabel],
                  ] as const).map(([key, label]) => (
                    <label key={key} style={{ display: 'flex', alignItems: 'center', gap: 7, fontSize: 12.5, fontWeight: 600 }}>
                      <input type="checkbox" checked={draft[key]} onChange={(e) => patch(key, e.target.checked)} />
                      <span>{label}</span>
                    </label>
                  ))}
                </div>

                <div className="card-title" style={{ marginTop: 6 }}>{en ? 'Who Can !skip' : 'Izin Command !skip'}</div>
                <div className="grid-2" style={{ gap: 7 }}>
                  {([
                    ['skip_allow_everyone', 'Semua Orang'],
                    ['skip_allow_follower', 'Follower'],
                    ['skip_allow_friend', 'Teman'],
                    ['skip_allow_subscriber', 'Subscriber / SuperFan'],
                    ['skip_allow_moderator', 'Moderator'],
                    ['skip_allow_top_gifter', topLabel],
                    ['skip_allow_requester', en ? 'Requester' : 'Pemilik Request'],
                  ] as const).map(([key, label]) => (
                    <label key={key} style={{ display: 'flex', alignItems: 'center', gap: 7, fontSize: 12.5, fontWeight: 600 }}>
                      <input type="checkbox" checked={draft[key]} onChange={(e) => patch(key, e.target.checked)} />
                      <span>{label}</span>
                    </label>
                  ))}
                </div>

                <div className="card-title" style={{ marginTop: 6 }}>Izin !revoke / !remove / !cancel &amp; ;</div>
                <div className="grid-2" style={{ gap: 7 }}>
                  {([
                    ['revoke_allow_everyone', 'Semua Orang'],
                    ['revoke_allow_follower', 'Follower'],
                    ['revoke_allow_friend', 'Teman'],
                    ['revoke_allow_subscriber', 'Subscriber / SuperFan'],
                    ['revoke_allow_moderator', 'Moderator'],
                    ['revoke_allow_top_gifter', topLabel],
                    ['revoke_allow_requester', en ? 'Requester' : 'Pemilik Request'],
                  ] as const).map(([key, label]) => (
                    <label key={key} style={{ display: 'flex', alignItems: 'center', gap: 7, fontSize: 12.5, fontWeight: 600 }}>
                      <input type="checkbox" checked={draft[key]} onChange={(e) => patch(key, e.target.checked)} />
                      <span>{label}</span>
                    </label>
                  ))}
                </div>

                <div style={{ display: 'flex', alignItems: 'center', gap: 10, paddingTop: 6, borderTop: '1px solid #e4e4e7', flexWrap: 'wrap' }}>
                  <label style={{ display: 'flex', alignItems: 'center', gap: 7, fontSize: 12.5, fontWeight: 700 }}>
                    <input type="checkbox" checked={draft.up_enabled} onChange={(e) => patch('up_enabled', e.target.checked)} />
                    <span>!up / ;up (Khusus {topLabel})</span>
                  </label>
                  <select className="input" style={{ width: 150 }} value={draft.up_mode} onChange={(e) => patch('up_mode', e.target.value as 'top' | 'step')}>
                    <option value="top">Naik ke #1 (Top)</option>
                    <option value="step">Naik 1 Slot</option>
                  </select>
                </div>
              </>
            );
          })()}
        </div>

        <div className="card stack">
          <div className="card-title">{en ? 'Commands, Limits & Overlay' : 'Command, Moderasi & Overlay'}</div>
          <div style={{ display: 'grid', gridTemplateColumns: 'repeat(4, minmax(0, 1fr))', gap: 8 }}>
            <div className="field"><label>Req</label><input className="input" value={draft.req_prefix} onChange={(e) => patch('req_prefix', e.target.value)} /></div>
            <div className="field"><label>Skip</label><input className="input" value={draft.skip_prefix} onChange={(e) => patch('skip_prefix', e.target.value)} /></div>
            <div className="field"><label>Revoke</label><input className="input" value={draft.remove_prefix} onChange={(e) => patch('remove_prefix', e.target.value)} /></div>
            <div className="field"><label>Up</label><input className="input" value={draft.up_prefix} onChange={(e) => patch('up_prefix', e.target.value)} /></div>
          </div>
          <div className="field-row-3">
            <div className="field"><label>Cooldown (s)</label><input className="input" type="number" min={0} value={draft.cooldown_secs} onChange={(e) => patch('cooldown_secs', Number(e.target.value) || 0)} /></div>
            <div className="field"><label>Max Req</label><input className="input" type="number" min={1} max={50} value={draft.max_queue_size} onChange={(e) => patch('max_queue_size', Number(e.target.value) || 20)} /></div>
            <div className="field"><label>Max Dur (s)</label><input className="input" type="number" min={0} value={draft.max_duration_secs} onChange={(e) => patch('max_duration_secs', Number(e.target.value) || 0)} /></div>
          </div>
          <div style={{ display: 'flex', flexWrap: 'wrap', gap: 12 }}>
            {([
              ['anti_duplicate', 'Anti-Dup'],
              ['show_cover', 'Cover'],
              ['show_progress', 'Progress'],
              ['show_requester', en ? 'Requester' : 'Pemilik Request'],
              ['show_queue', 'List Antrean'],
            ] as const).map(([key, label]) => (
              <label key={key} style={{ display: 'flex', alignItems: 'center', gap: 6, fontSize: 12.5, fontWeight: 600 }}>
                <input type="checkbox" checked={draft[key]} onChange={(e) => patch(key, e.target.checked)} />
                <span>{label}</span>
              </label>
            ))}
          </div>
          <div className="field-row-3">
            <div className="field">
              <label>Layout</label>
              <select className="input" value={draft.layout} onChange={(e) => patch('layout', e.target.value)}>
                <option value="card">Card (Lengkap)</option>
                <option value="compact">Compact (Tipis)</option>
                <option value="pill">Pill (Kapsul)</option>
              </select>
            </div>
            <div className="field">
              <label>{en ? 'Overlay Shown' : 'Tampil di Overlay'}</label>
              <input className="input" type="number" min={1} max={10} value={draft.queue_visible_count} onChange={(e) => patch('queue_visible_count', Number(e.target.value) || 5)} />
            </div>
            <div className="field">
              <label>Opacity ({Math.round(draft.bg_opacity * 100)}%)</label>
              <input type="range" min={0} max={1} step={0.02} value={draft.bg_opacity} onChange={(e) => patch('bg_opacity', Number(e.target.value))} />
            </div>
          </div>
          <div className="field-row-3">
            <div className="field"><label>BG</label><input className="input" type="color" value={draft.bg_color} onChange={(e) => patch('bg_color', e.target.value)} /></div>
            <div className="field"><label>Text</label><input className="input" type="color" value={draft.text_color} onChange={(e) => patch('text_color', e.target.value)} /></div>
            <div className="field"><label>Accent</label><input className="input" type="color" value={draft.accent_color} onChange={(e) => patch('accent_color', e.target.value)} /></div>
          </div>
        </div>
      </div>
    </div>
  );
}
