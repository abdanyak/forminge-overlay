import { useEffect, useState } from 'react';
import { api, fetchLogsSafe, isTauri, openLogsNative, runTauriUpdater } from '../api';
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
  const [saving, setSaving] = useState(false);
  const [checking, setChecking] = useState(false);
  const [installing, setInstalling] = useState(false);
  const [updateInfo, setUpdateInfo] = useState<UpdateCheckResult | null>(null);
  const [logs, setLogs] = useState<{ logs_dir: string; app_log: string; crash_log: string; has_crash: boolean } | null>(null);
  const [loadingLogs, setLoadingLogs] = useState(false);

  async function refreshLogs() {
    setLoadingLogs(true);
    try {
      const res = await fetchLogsSafe();
      setLogs(res);
    } catch (e) {
      notify(e instanceof Error ? e.message : String(e));
    } finally {
      setLoadingLogs(false);
    }
  }

  useEffect(() => {
    void refreshLogs();
  }, []);

  async function save() {
    setSaving(true);
    try {
      await onSaveConfig({
        ...config,
        server_port: Math.max(1024, Math.min(65535, Number(port) || 3847)),
        start_minimized: false,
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
      notify(lang === 'en' ? 'Downloading & auto-installing update...' : 'Mengunduh & memasang update otomatis...');
      const res = await runTauriUpdater();
      if (res.status === 'updated') {
        notify(
          lang === 'en'
            ? `Verified v${res.version || ''}! Installing silently & restarting...`
            : `SHA-256 valid! Memasang otomatis v${res.version || ''} & membuka ulang aplikasi...`
        );
      } else if (res.status === 'unavailable' && updateInfo?.release_url) {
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

  async function handleOpenLogs() {
    try {
      const dir = await openLogsNative();
      if (dir) notify(dir);
    } catch (e) {
      notify(e instanceof Error ? e.message : String(e));
    }
  }

  async function handleCopyLogs() {
    if (!logs) return;
    const combined = [
      `Logs dir: ${logs.logs_dir}`,
      logs.crash_log ? `\n--- crash.log ---\n${logs.crash_log}` : '',
      logs.app_log ? `\n--- app.log ---\n${logs.app_log}` : '',
    ]
      .filter(Boolean)
      .join('\n');
    try {
      await navigator.clipboard.writeText(combined);
      notify(t(lang, 'set_logs_copied'));
    } catch {
      notify(logs.logs_dir);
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

          <div className="notice">
            {lang === 'en'
              ? 'Forminge Overlay always opens its window first on launch. Clicking Close (X) minimizes it to the System Tray so overlays keep running.'
              : 'Saat dibuka, jendela Forminge Overlay selalu tampil terlebih dahulu. Menekan tombol tutup (X) akan meminimalkan aplikasi ke System Tray agar overlay tetap berjalan.'}
          </div>
        </div>

        <div className="card stack">
          <div>
            <div className="card-title">{t(lang, 'set_updater_title')}</div>
            <div className="card-desc">{t(lang, 'set_updater_desc')}</div>
          </div>

          <div className="notice">
            {t(lang, 'set_current_ver')}: <strong className="input-mono">v{version}</strong>
            {isTauri() ? ' · WebView2 (SHA-256 Verified Downloader)' : ' · Web / Server Mode'}
          </div>
          <div className="notice warn" style={{ fontSize: 11.5 }}>
            {lang === 'en'
              ? 'Update installer downloads to your Downloads folder and verifies SHA-256 before launching. Because this open-source build is not EV/OV Authenticode signed, Windows SmartScreen/Defender may still show a warning on newly released builds.'
              : 'Installer update diunduh ke folder Downloads dan dicek checksum SHA-256 sebelum dijalankan. Karena build open-source ini belum memiliki sertifikat Authenticode EV/OV berbayar, Windows SmartScreen/Defender masih mungkin menampilkan peringatan pada file .exe baru.'}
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

      <div className="card stack">
        <div className="card-header" style={{ marginBottom: 2 }}>
          <div>
            <div className="card-title">{t(lang, 'set_logs_title')}</div>
            <div className="card-desc">{t(lang, 'set_logs_desc')}</div>
          </div>
          <div className="btn-row">
            <button id="open-logs-btn" className="btn btn-primary" onClick={() => void handleOpenLogs()}>
              {t(lang, 'set_logs_open')}
            </button>
            <button className="btn" onClick={() => void refreshLogs()} disabled={loadingLogs}>
              {loadingLogs ? '...' : t(lang, 'set_logs_refresh')}
            </button>
            <button className="btn" onClick={() => void handleCopyLogs()} disabled={!logs}>
              {t(lang, 'set_logs_copy')}
            </button>
          </div>
        </div>

        {logs?.logs_dir && (
          <div className="url-row">
            <span className="url-label">Folder</span>
            <span className="url-code" title={logs.logs_dir}>{logs.logs_dir}</span>
          </div>
        )}

        {logs?.has_crash && (
          <div className="notice error">{t(lang, 'set_logs_crash_banner')}</div>
        )}

        <pre
          style={{
            background: '#fafafa',
            border: '1px solid #d4d4d8',
            borderRadius: 10,
            padding: 13,
            fontFamily: 'var(--font-mono)',
            fontSize: 11.5,
            lineHeight: 1.5,
            maxHeight: 240,
            overflow: 'auto',
            whiteSpace: 'pre-wrap',
            wordBreak: 'break-word',
          }}
        >
          {logs?.crash_log ? `=== crash.log ===\n${logs.crash_log}\n\n` : ''}
          {logs?.app_log || t(lang, 'set_logs_empty')}
        </pre>
      </div>
    </div>
  );
}
