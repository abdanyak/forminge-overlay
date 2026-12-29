import { useCallback, useEffect, useRef, useState } from 'react';
import { api, overlayBaseUrl } from '../api';
import { GiftPicker } from '../components/GiftPicker';
import type { AppConfig, GiftersOverlayConfig, GiftersSnapshot, Language, TikTokGiftItem } from '../types';

interface Props {
  lang: Language;
  config: AppConfig;
  gifters: GiftersSnapshot;
  onGiftersChange: (next: GiftersSnapshot) => void;
  onSaveConfig: (next: AppConfig) => Promise<void>;
  notify: (msg: string) => void;
}

const DEFAULT_GIFTERS_CFG: GiftersOverlayConfig = {
  title: 'TOP GIFTERS',
  mode: 'leaderboard',
  visible_count: 5,
  show_gift_count: true,
  show_last_gift: true,
  marquee_speed_secs: 22,
  accent_color: '#111111',
  bg_color: '#ffffff',
  bg_opacity: 0.96,
  text_color: '#111111',
  border_radius: 18,
  font_size: 18,
};

export function GiftersPage({ lang, config, gifters, onGiftersChange, onSaveConfig, notify }: Props) {
  const en = lang === 'en';
  const [draft, setDraft] = useState<GiftersOverlayConfig>(() => ({
    ...DEFAULT_GIFTERS_CFG,
    ...(config.gifters || {}),
  }));
  const [saving, setSaving] = useState(false);
  const [addUser, setAddUser] = useState('');
  const [addCoins, setAddCoins] = useState(1);
  const [addGift, setAddGift] = useState('Rose');
  const [gifts, setGifts] = useState<TikTokGiftItem[]>([]);
  const [giftSource, setGiftSource] = useState('builtin');
  const [refreshingGifts, setRefreshingGifts] = useState(false);
  const previewRef = useRef<HTMLIFrameElement | null>(null);

  useEffect(() => {
    let mounted = true;
    void api.getTikTokGifts()
      .then((cat) => {
        if (!mounted) return;
        if (Array.isArray(cat.gifts)) setGifts(cat.gifts);
        setGiftSource(cat.source || 'builtin');
      })
      .catch(() => {});
    return () => { mounted = false; };
  }, []);

  async function handleRefreshGifts() {
    setRefreshingGifts(true);
    try {
      const cat = await api.refreshTikTokGifts();
      if (Array.isArray(cat.gifts)) setGifts(cat.gifts);
      setGiftSource(cat.source || 'live');
      notify(en ? `Updated ${cat.gifts.length} TikTok gifts!` : `Berhasil update ${cat.gifts.length} gift TikTok!`);
    } catch (e) {
      notify(e instanceof Error ? e.message : String(e));
    } finally {
      setRefreshingGifts(false);
    }
  }

  useEffect(() => {
    setDraft({
      ...DEFAULT_GIFTERS_CFG,
      ...(config.gifters || {}),
    });
  }, [config.gifters]);

  const postDraftToPreview = useCallback((nextDraft: GiftersOverlayConfig) => {
    const win = previewRef.current?.contentWindow;
    if (!win) return;
    win.postMessage({ source: 'forminge-host', type: 'gifters-draft', gifters: nextDraft }, '*');
  }, []);

  useEffect(() => {
    postDraftToPreview(draft);
  }, [draft, postDraftToPreview]);

  const patch = <K extends keyof GiftersOverlayConfig>(key: K, val: GiftersOverlayConfig[K]) => {
    setDraft((prev) => ({ ...prev, [key]: val }));
  };

  async function save() {
    setSaving(true);
    try {
      await onSaveConfig({ ...config, gifters: draft });
      notify(en ? 'Gifters overlay saved!' : 'Overlay Record Gifter disimpan!');
    } finally {
      setSaving(false);
    }
  }

  async function handleAdd() {
    const u = addUser.trim();
    if (!u) return;
    try {
      const snap = await api.adjustGifter({ user: u, coins: Math.max(1, Number(addCoins) || 1), count: 1, gift_name: addGift.trim() || 'Gift' });
      onGiftersChange(snap);
      setAddUser('');
      notify(en ? `Added coins for @${u}` : `Koin ditambahkan untuk @${u}`);
    } catch (e) {
      notify(e instanceof Error ? e.message : String(e));
    }
  }

  async function handleRemove(user: string) {
    try {
      const snap = await api.adjustGifter({ user, remove: true });
      onGiftersChange(snap);
    } catch (e) {
      notify(e instanceof Error ? e.message : String(e));
    }
  }

  async function handleReset() {
    try {
      const snap = await api.resetGifters();
      onGiftersChange(snap);
      notify(en ? 'All gifter records cleared' : 'Semua record gifter direset');
    } catch (e) {
      notify(e instanceof Error ? e.message : String(e));
    }
  }

  async function handleSimulate() {
    try {
      const snap = await api.simulateGifters();
      onGiftersChange(snap);
      notify(
        en
          ? 'Simulated 6 gifters (marked SIM, not saved to gifters.json)'
          : 'Simulasi 6 gifter ditambahkan (bertanda SIM, tidak disimpan permanen)'
      );
    } catch (e) {
      notify(e instanceof Error ? e.message : String(e));
    }
  }

  async function handleClearSim() {
    try {
      const snap = await api.clearSimGifters();
      onGiftersChange(snap);
      notify(en ? 'Simulated gifters removed' : 'Data simulasi gifter dihapus');
    } catch (e) {
      notify(e instanceof Error ? e.message : String(e));
    }
  }

  const base = overlayBaseUrl(config.server_port);
  const overlayUrl = `${base}/overlay/gifters`;
  const previewUrl = overlayUrl;
  const top1 = gifters.top_gifter_no1;
  const maxCoins = Math.max(1, gifters.leaderboard[0]?.total_coins || 1);
  const maxRankCfg = Math.max(1, Math.min(20, config.music?.top_gifter_max_rank || 1));

  return (
    <div className="page-inner stack">
      <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(180px, 1fr))', gap: 10 }}>
        <div className="card" style={{ display: 'flex', alignItems: 'center', gap: 12, padding: 14 }}>
          <div style={{ width: 44, height: 44, borderRadius: 10, background: '#fef3c7', border: '1px solid #f59e0b', display: 'grid', placeItems: 'center', fontSize: 20 }}>👑</div>
          <div style={{ minWidth: 0 }}>
            <div style={{ fontSize: 10, fontWeight: 800, color: '#92400e', letterSpacing: '0.06em' }}>TOP GIFT NO.1</div>
            <div style={{ fontSize: 16, fontWeight: 800, whiteSpace: 'nowrap', overflow: 'hidden', textOverflow: 'ellipsis' }}>
              {top1 ? top1.user : (en ? 'None yet' : 'Belum ada')}
            </div>
            <div style={{ fontSize: 11, color: '#71717a' }}>
              {(top1?.total_coins ?? 0).toLocaleString('id-ID')} {en ? 'coins' : 'koin'}
            </div>
          </div>
        </div>
        <div className="stat-card" style={{ padding: 14 }}>
          <div className="stat-label">{en ? 'Total Coins Recorded' : 'Total Koin Tercatat'}</div>
          <div className="stat-value" style={{ fontSize: 22 }}>{gifters.total_coins_all.toLocaleString('id-ID')}</div>
        </div>
        <div className="stat-card" style={{ padding: 14 }}>
          <div className="stat-label">{en ? 'Total Gifts' : 'Total Gift Masuk'}</div>
          <div className="stat-value" style={{ fontSize: 22 }}>{gifters.total_gifts_all.toLocaleString('id-ID')}</div>
        </div>
        <div className="stat-card" style={{ padding: 14 }}>
          <div className="stat-label">{en ? 'Unique Gifters' : 'Total Gifter'}</div>
          <div className="stat-value" style={{ fontSize: 22 }}>{gifters.total_users}</div>
        </div>
      </div>

      <div className="grid-2">
        <div className="card stack">
          <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: 8, flexWrap: 'wrap' }}>
            <div className="card-title">{en ? 'Overlay (/overlay/gifters)' : 'Pengaturan Overlay (/overlay/gifters)'}</div>
            <div className="btn-row">
              <button className="btn btn-sm" onClick={() => void navigator.clipboard.writeText(overlayUrl).then(() => notify(en ? 'Copied!' : 'URL disalin!'))}>
                {en ? 'Copy URL' : 'Salin URL'}
              </button>
              <button className="btn btn-sm btn-primary" disabled={saving} onClick={() => void save()}>
                {saving ? '...' : en ? 'Save' : 'Simpan'}
              </button>
            </div>
          </div>
          <div className="grid-2">
            <div className="field">
              <label>{en ? 'Title' : 'Judul'}</label>
              <input className="input" value={draft.title} onChange={(e) => patch('title', e.target.value)} />
            </div>
            <div className="field">
              <label>{en ? 'Overlay Mode' : 'Mode Overlay'}</label>
              <select className="input" value={draft.mode} onChange={(e) => patch('mode', e.target.value as 'leaderboard' | 'marquee')}>
                <option value="leaderboard">Leaderboard (Top N)</option>
                <option value="marquee">Running Text (Marquee)</option>
              </select>
            </div>
          </div>
          <div className="grid-2">
            <div className="field">
              <label>{en ? `Visible Gifters (${draft.visible_count})` : `Jumlah Tampil (${draft.visible_count})`}</label>
              <input type="range" min={1} max={20} value={draft.visible_count} onChange={(e) => patch('visible_count', Number(e.target.value))} />
            </div>
            <div className="field">
              <label>{en ? `Marquee Speed (${draft.marquee_speed_secs}s)` : `Kecepatan Running Text (${draft.marquee_speed_secs}s)`}</label>
              <input type="range" min={10} max={60} value={draft.marquee_speed_secs} onChange={(e) => patch('marquee_speed_secs', Number(e.target.value))} />
            </div>
          </div>
          <div className="btn-row" style={{ gap: 14 }}>
            <label style={{ display: 'flex', alignItems: 'center', gap: 6, fontSize: 12.5, fontWeight: 600 }}>
              <input type="checkbox" checked={draft.show_gift_count} onChange={(e) => patch('show_gift_count', e.target.checked)} />
              <span>{en ? 'Show Gift Count' : 'Tampilkan Jml Gift'}</span>
            </label>
            <label style={{ display: 'flex', alignItems: 'center', gap: 6, fontSize: 12.5, fontWeight: 600 }}>
              <input type="checkbox" checked={draft.show_last_gift} onChange={(e) => patch('show_last_gift', e.target.checked)} />
              <span>{en ? 'Show Last Gift' : 'Gift Terakhir'}</span>
            </label>
          </div>
          <div style={{ borderRadius: 10, overflow: 'hidden', border: '1px solid #e4e4e7', background: '#18181b11', height: draft.mode === 'marquee' ? 88 : 268 }}>
            <iframe
              ref={previewRef}
              title="Gifters Preview"
              src={previewUrl}
              onLoad={() => postDraftToPreview(draft)}
              style={{ width: '100%', height: '100%', border: 0 }}
            />
          </div>
        </div>

        <div className="card stack">
          <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: 8, flexWrap: 'wrap' }}>
            <div className="card-title">{en ? 'Manual Add, Simulate & Reset' : 'Simulasi, Tambah Koin & Reset'}</div>
            <button
              className="btn btn-sm"
              disabled={refreshingGifts}
              onClick={() => void handleRefreshGifts()}
              title={en ? 'Refresh live TikTok gift catalog' : 'Update daftar gift TikTok'}
            >
              {refreshingGifts ? '...' : `↻ ${gifts.length} gift (${giftSource === 'live' ? 'Live' : giftSource === 'cache' ? 'Cache' : 'Built-in'})`}
            </button>
          </div>
          <div style={{ display: 'grid', gridTemplateColumns: '1.1fr 0.7fr 1.6fr', gap: 8, alignItems: 'end' }}>
            <div className="field">
              <label>Username</label>
              <input className="input" placeholder="SultanValo" value={addUser} onChange={(e) => setAddUser(e.target.value)} />
            </div>
            <div className="field">
              <label>{en ? 'Coins' : 'Koin'}</label>
              <input className="input" type="number" min={1} value={addCoins} onChange={(e) => setAddCoins(Number(e.target.value) || 1)} />
            </div>
            <div className="field">
              <label>{en ? 'TikTok Gift' : 'Gift TikTok'}</label>
              <GiftPicker
                lang={lang}
                value={addGift}
                gifts={gifts}
                onChange={(name) => {
                  setAddGift(name);
                  const matched = gifts.find((g) => g.name.toLowerCase() === name.trim().toLowerCase());
                  if (matched && matched.diamond_count > 0) {
                    setAddCoins(matched.diamond_count);
                  }
                }}
              />
            </div>
          </div>
          <div className="btn-row" style={{ flexWrap: 'wrap' }}>
            <button className="btn btn-sm btn-primary" onClick={() => void handleAdd()}>
              {en ? '+ Add Record' : '+ Tambah Koin'}
            </button>
            <button id="gifters-simulate-btn" className="btn btn-sm" onClick={() => void handleSimulate()}>
              {en ? 'Simulate Gifters' : 'Simulasi Gifter'}
            </button>
            <button className="btn btn-sm" onClick={() => void handleClearSim()}>
              {en ? 'Clear SIM' : 'Hapus SIM'}
            </button>
            <button className="btn btn-sm btn-danger" onClick={() => void handleReset()}>
              {en ? 'Reset All' : 'Reset Semua'}
            </button>
          </div>
          <div className="notice" style={{ fontSize: 12 }}>
            {en
              ? `Accumulated Gifter List stores each viewer's username, total gifts sent, last gift name, and total coins. Real TikTok gifts are saved permanently in gifters.json (SIM rows are temporary test data). Top ${maxRankCfg > 1 ? `1–${maxRankCfg}` : '#1'} currently gets music Top Gift rights.`
              : `Daftar Akumulasi Gifter berisi: nama penonton, jumlah gift terkirim, nama gift terakhir, dan total koin akumulasi. Gift asli TikTok otomatis tersimpan permanen di gifters.json (data SIM hanya tes sementara dan tidak ikut tersimpan). Saat ini peringkat ${maxRankCfg > 1 ? `Top 1–${maxRankCfg}` : 'Top #1'} mendapat izin Top Gift di Musik & Req.`}
          </div>

          <div className="card-title" style={{ marginTop: 4 }}>{en ? 'Accumulated Leaderboard' : 'Daftar Akumulasi Gifter'}</div>
          {gifters.leaderboard.length === 0 ? (
            <div className="notice">{en ? 'No gifts recorded yet. Click "Simulate Gifters" to preview!' : 'Belum ada gift tercatat. Klik "Simulasi Gifter" untuk melihat contoh!'}</div>
          ) : (
            <div className="stack" style={{ gap: 6, maxHeight: 410, overflowY: 'auto', paddingRight: 4 }}>
              {gifters.leaderboard.map((g, i) => (
                <div
                  key={`${g.user}-${i}`}
                  style={{
                    position: 'relative',
                    display: 'flex',
                    alignItems: 'center',
                    gap: 10,
                    padding: '8px 10px',
                    borderRadius: 9,
                    background: i === 0 ? '#fef3c7' : '#fafafa',
                    border: i === 0 ? '1px solid #f59e0b' : '1px solid #e4e4e7',
                    overflow: 'hidden',
                  }}
                >
                  <div
                    style={{
                      position: 'absolute', left: 0, top: 0, bottom: 0,
                      width: `${Math.round((g.total_coins / maxCoins) * 100)}%`,
                      background: i === 0 ? 'rgba(245,158,11,0.12)' : 'rgba(9,9,11,0.05)',
                      pointerEvents: 'none',
                    }}
                  />
                  <strong style={{ position: 'relative', width: 26, fontSize: 12 }}>{i === 0 ? '👑' : `#${i + 1}`}</strong>
                  <div style={{ position: 'relative', flex: 1, minWidth: 0 }}>
                    <div style={{ fontWeight: 700, fontSize: 12.5, whiteSpace: 'nowrap', overflow: 'hidden', textOverflow: 'ellipsis' }}>
                      {g.user} {g.simulated && <span className="sim-pill">SIM</span>}
                    </div>
                    <div style={{ fontSize: 11, color: '#71717a' }}>
                      {g.total_gifts} gift{g.last_gift_name ? ` • ${g.last_gift_name}` : ''}
                    </div>
                  </div>
                  <strong style={{ position: 'relative', fontSize: 12.5, whiteSpace: 'nowrap' }}>
                    {g.total_coins.toLocaleString('id-ID')} koin
                  </strong>
                  <button className="btn btn-sm" style={{ position: 'relative', padding: '2px 7px' }} onClick={() => void handleRemove(g.user)}>
                    ×
                  </button>
                </div>
              ))}
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
