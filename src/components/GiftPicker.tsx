import { useEffect, useMemo, useRef, useState } from 'react';
import type { Language, TikTokGiftItem } from '../types';

interface Props {
  lang: Language;
  value: string;
  gifts: TikTokGiftItem[];
  onChange: (nextName: string) => void;
}

export function GiftPicker({ lang, value, gifts, onChange }: Props) {
  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState('');
  const wrapRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const onDocClick = (e: MouseEvent) => {
      if (wrapRef.current && !wrapRef.current.contains(e.target as Node)) {
        setOpen(false);
      }
    };
    document.addEventListener('mousedown', onDocClick);
    return () => document.removeEventListener('mousedown', onDocClick);
  }, []);

  const filtered = useMemo(() => {
    const q = (query || value).trim().toLowerCase();
    const list = !query.trim()
      ? gifts
      : gifts.filter((g) => g.name.toLowerCase().includes(q));
    return list.slice(0, 60);
  }, [gifts, query, value]);

  const currentGift = useMemo(
    () => gifts.find((g) => g.name.toLowerCase() === value.trim().toLowerCase()),
    [gifts, value]
  );

  return (
    <div ref={wrapRef} style={{ position: 'relative' }}>
      <div style={{ display: 'flex', gap: 6, alignItems: 'center' }}>
        <div
          style={{
            width: 34,
            height: 34,
            borderRadius: 8,
            border: '1px solid var(--border-color)',
            background: '#fff',
            display: 'grid',
            placeItems: 'center',
            flexShrink: 0,
            overflow: 'hidden',
          }}
        >
          {currentGift?.icon_url ? (
            <img src={currentGift.icon_url} alt="" style={{ width: 26, height: 26, objectFit: 'contain' }} />
          ) : (
            <span style={{ fontSize: 15 }}>🎁</span>
          )}
        </div>
        <input
          className="input"
          value={value}
          placeholder={lang === 'en' ? 'Search or type gift name...' : 'Cari atau pilih gift TikTok...'}
          onFocus={() => {
            setOpen(true);
            setQuery('');
          }}
          onChange={(e) => {
            onChange(e.target.value);
            setQuery(e.target.value);
            setOpen(true);
          }}
        />
        <button
          type="button"
          className="btn btn-sm"
          style={{ flexShrink: 0, height: 34, padding: '0 8px' }}
          title={lang === 'en' ? 'Toggle gift list' : 'Buka daftar gift'}
          onClick={() => {
            setOpen((prev) => !prev);
            setQuery('');
          }}
        >
          {open ? '▲' : '▼'}
        </button>
      </div>

      {open && (
        <div
          style={{
            position: 'absolute',
            left: 0,
            right: 0,
            top: 'calc(100% + 4px)',
            maxHeight: 240,
            overflowY: 'auto',
            background: '#ffffff',
            border: '1px solid var(--border-strong)',
            borderRadius: 10,
            boxShadow: '0 14px 30px rgba(0,0,0,0.16)',
            zIndex: 50,
            padding: 4,
          }}
        >
          {filtered.length === 0 ? (
            <div style={{ padding: '10px 12px', fontSize: 12.5, color: 'var(--text-secondary)' }}>
              {lang === 'en'
                ? `No match — custom name "${value}" will still work.`
                : `Tidak ada di daftar — nama "${value}" tetap bisa dipakai manual.`}
            </div>
          ) : (
            filtered.map((g) => (
              <button
                key={`${g.id}-${g.name}`}
                type="button"
                onClick={() => {
                  onChange(g.name);
                  setQuery('');
                  setOpen(false);
                }}
                style={{
                  width: '100%',
                  display: 'flex',
                  alignItems: 'center',
                  justifyContent: 'space-between',
                  gap: 8,
                  padding: '7px 9px',
                  border: 0,
                  borderRadius: 7,
                  background: g.name.toLowerCase() === value.trim().toLowerCase() ? '#f4f4f5' : 'transparent',
                  cursor: 'pointer',
                  textAlign: 'left',
                  fontSize: 13,
                  color: '#111111',
                }}
              >
                <span style={{ display: 'flex', alignItems: 'center', gap: 8, minWidth: 0 }}>
                  {g.icon_url ? (
                    <img
                      src={g.icon_url}
                      alt=""
                      loading="lazy"
                      style={{ width: 22, height: 22, objectFit: 'contain', flexShrink: 0 }}
                    />
                  ) : (
                    <span style={{ width: 22, textAlign: 'center', flexShrink: 0 }}>🎁</span>
                  )}
                  <span style={{ fontWeight: 600, overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
                    {g.name}
                  </span>
                </span>
                <span style={{ fontSize: 11.5, fontFamily: 'var(--font-mono)', color: '#52525b', flexShrink: 0 }}>
                  {g.diamond_count.toLocaleString('en-US')} 💎
                </span>
              </button>
            ))
          )}
        </div>
      )}
    </div>
  );
}
