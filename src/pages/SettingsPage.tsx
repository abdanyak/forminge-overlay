import { useState } from 'react';
import { api, isTauri, runTauriUpdater } from '../api';
import { t } from '../i18n';
import type { AppConfig, Language, UpdateCheckResult } from '../types';

interface Props {
  lang: Language;
  version: string;
  config: AppConfig;
  onSaveConfig: (next: AppConfig) => Promise<void>;
  notify: (msg: string) => void;
}

export function SettingsPage({ lang, version, config, onSaveConfig, notify }: Props) {
  const [port, setPort] = useState(config.server_port);
  const [repo, setRepo] = useState(config.updater.github_repo);
  const [autoCheck, setAutoCheck] = useState(config.updater.auto_check);
  const [startMin, setStartMin] = useState(config.start_minimized);
  const [saving, setSaving] = useState(false);
  const [checking, setChecking] = useState(false);
  const [installing, setInstalling] = useState(false);
  const [updateInfo, setUpdateInfo] = useState<UpdateCheckResult | null>(null);

  async function save() {
    setSaving(true);
    try {
      await onSaveConfig({
        ...config,
        server_port: Math.max(1024, Math.min(65535, Number(port) || 3847)),
        start_minimized: startMin,
        updater: { auto_check: autoCheck, github_repo: repo.trim() },
      });
      notify(t(lang, 'saved'));
    } finally {
      setSaving(false);
    }
  }

  async function checkUpdates() {
    setChecking(true);
    try {
      const res = await api.checkUpdate();
      setUpdateInfo(res);
    } catch (e) {
      notify(e instanceof Error ? e.message : String(e));
    } finally {
      setChecking(false);
    }
  }

  async function installUpdate() {
    setInstalling(true);
    try {
      const res = await runTauriUpdater();
      if (res.status === 'unavailable' && updateInfo?.release_url) {
        window.open(updateInfo.release_url, '_blank', 'noreferrer');
      } else if (res.status === 'up_to_date') {
        notify(t(lang, 'set_up_to_date'));
      } else if (res.error) {
        notify(res.error);
      }
    } finally {
      setInstalling(false);
    }
  }

  return (
    <div className="page-inner">
      <div className="grid-2">
        <div className="card stack">
          <div className="card-header" style={{ marginBottom: 4 }}>
            <div className="card-title">{t(lang, 'set_title')}</div>
            <button className="btn btn-primary" onClick={save} disabled={saving}>
              {saving ? t(lang, 'saving') : t(lang, 'save')}
            </button>
          </div>

          <div className="field">
            <label className="label">{t(lang, 'set_lang')}</label>
            <div className="lang-toggle" style={{ maxWidth: 260 }}>
              <button
                className={`lang-opt ${config.language === 'id' ? 'active' : ''}`}
                onClick={() => void onSaveConfig({ ...config, language: 'id' })}
              >
                Bahasa Indonesia
              </button>
              <button
                className={`lang-opt ${config.language === 'en' ? 'active' : ''}`}
                onClick={() => void onSaveConfig({ ...config, language: 'en' })}
              >
                English
              </button>
            </div>
          </div>

          <div className="field">
            <label className="label">{t(lang, 'set_port')}</label>
            <input className="input input-mono" type="number" min={1024} max={65535} value={port} onChange={(e) => setPort(Number(e.target.value) || 3847)} />
            <span className="hint">{t(lang, 'set_port_hint')}</span>
          </div>

          <div className="switch-row">
            <span className="label">{t(lang, 'set_tray')}</span>
            <label className="switch">
              <input type="checkbox" checked={startMin} onChange={(e) => setStartMin(e.target.checked)} />
              <span className="switch-track" />
            </label>
          </div>
        </div>

        <div className="card stack">
          <div>
            <div className="card-title">{t(lang, 'set_updater_title')}</div>
            <div className="card-desc">{t(lang, 'set_updater_desc')}</div>
          </div>

          <div className="notice">
            {t(lang, 'set_current_ver')}: <strong className="input-mono">v{version}</strong>
            {isTauri() ? ' · Desktop (Signed Tauri Updater)' : ' · Web / Server Mode'}
          </div>

          <div className="field">
            <label className="label">{t(lang, 'set_repo')}</label>
            <input className="input input-mono" value={repo} onChange={(e) => setRepo(e.target.value)} />
          </div>

          <div className="switch-row">
            <span className="label">{t(lang, 'set_auto_check')}</span>
            <label className="switch">
              <input type="checkbox" checked={autoCheck} onChange={(e) => setAutoCheck(e.target.checked)} />
              <span className="switch-track" />
            </label>
          </div>

          <div className="btn-row">
            <button className="btn btn-primary" onClick={() => void checkUpdates()} disabled={checking}>
              {checking ? '...' : t(lang, 'set_check_now')}
            </button>
            {updateInfo?.update_available && (
              <button className="btn btn-win" onClick={() => void installUpdate()} disabled={installing}>
                {installing ? '...' : t(lang, 'set_install_update')}
              </button>
            )}
          </div>

          {updateInfo && (
            <div className={`notice ${updateInfo.error ? 'error' : updateInfo.update_available ? 'ok' : ''}`}>
              {updateInfo.error
                ? updateInfo.error
                : updateInfo.update_available
                ? `${t(lang, 'set_update_found')} v${updateInfo.latest_version}`
                : updateInfo.latest_version
                ? t(lang, 'set_up_to_date')
                : t(lang, 'set_no_releases')}
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
