import { useState } from 'react';
import { t } from '../i18n';
import type { Language } from '../types';

interface Props {
  lang: Language;
  src: string;
  height?: number;
  title: string;
  openUrl: string;
}

export function PreviewBox({ lang, src, height = 250, title, openUrl }: Props) {
  const [bg, setBg] = useState<'checker' | 'dark' | 'light'>('checker');

  return (
    <div className="card">
      <div className="card-header">
        <div>
          <div className="card-title">{t(lang, 'live_preview')}</div>
        </div>
        <div className="btn-row" style={{ gap: 6 }}>
          <button
            type="button"
            className={`btn btn-sm ${bg === 'checker' ? 'btn-primary' : ''}`}
            onClick={() => setBg('checker')}
          >
            {t(lang, 'bg_checker')}
          </button>
          <button
            type="button"
            className={`btn btn-sm ${bg === 'dark' ? 'btn-primary' : ''}`}
            onClick={() => setBg('dark')}
          >
            {t(lang, 'bg_dark')}
          </button>
          <button
            type="button"
            className={`btn btn-sm ${bg === 'light' ? 'btn-primary' : ''}`}
            onClick={() => setBg('light')}
          >
            {t(lang, 'bg_light')}
          </button>
          <a className="btn btn-sm" href={openUrl} target="_blank" rel="noreferrer" style={{ textDecoration: 'none' }}>
            {t(lang, 'open')}
          </a>
        </div>
      </div>
      <div className={`preview-box ${bg === 'checker' ? 'checker' : bg === 'light' ? 'light' : ''}`}>
        <iframe title={title} src={src} className="preview-frame" style={{ height }} />
      </div>
    </div>
  );
}
