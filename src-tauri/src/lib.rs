use forminge_core::{
    active_logs_dir, default_data_dir, init_context, init_logging, open_folder_in_os,
    read_recent_logs, run_server, show_error_dialog, write_crash_report, AppConfig, AppContext,
};
use serde::Serialize;
use std::sync::Arc;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use tokio::sync::RwLock;

#[derive(Clone, Default)]
struct CoreHandle(Arc<RwLock<Option<AppContext>>>);

#[derive(Serialize)]
struct UpdateInstallResult {
    available: bool,
    version: Option<String>,
    installer_path: Option<String>,
    sha256_verified: bool,
}

/// Edition-aware WebView2 updater using `latest-webview.json` + SHA-256 verification.
/// Downloads the verified installer into user `Downloads` (reduces `%TEMP%` ML false positives
/// in Defender), launches it, and exits the current app cleanly so files can be overwritten.
#[tauri::command]
async fn install_app_update(app: tauri::AppHandle) -> Result<UpdateInstallResult, String> {
    let ctx = {
        let handle = app.state::<CoreHandle>();
        let guard = handle.0.read().await;
        guard
            .clone()
            .ok_or_else(|| "Engine internal belum siap. Coba lagi sebentar.".to_string())?
    };

    tracing::info!("WebView2 Updater: checking latest-webview.json via GitHub Releases...");
    let info = forminge_core::updater::check_github_release_for(&ctx, "webview").await;
    if let Some(err) = info.error {
        return Err(err);
    }
    if !info.update_available {
        return Ok(UpdateInstallResult {
            available: false,
            version: info.latest_version,
            installer_path: None,
            sha256_verified: false,
        });
    }
    let url = info
        .installer_url
        .ok_or_else(|| "URL installer WebView2 tidak ditemukan di rilis GitHub.".to_string())?;
    let fname = info
        .installer_name
        .unwrap_or_else(|| "Forminge.Overlay.WebView_setup.exe".to_string());
    let has_sha = info
        .installer_sha256
        .as_deref()
        .is_some_and(|s| s.trim().len() == 64);

    tracing::info!("WebView2 Updater: downloading {fname} (sha256={has_sha})");
    let path = forminge_core::updater::download_installer_verified(
        &ctx.http_client,
        &url,
        &fname,
        info.installer_sha256.as_deref(),
    )
    .await?;

    tracing::info!("WebView2 Updater: launching silent auto-installer {}", path.display());
    forminge_core::updater::launch_silent_installer_and_relaunch(&path, true)?;
    let app_clone = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_millis(350)).await;
        app_clone.exit(0);
    });

    Ok(UpdateInstallResult {
        available: true,
        version: info.latest_version,
        installer_path: Some(path.to_string_lossy().to_string()),
        sha256_verified: has_sha,
    })
}

#[tauri::command]
fn get_logs_info() -> serde_json::Value {
    let data_dir = default_data_dir();
    read_recent_logs(&data_dir, 150)
}

#[tauri::command]
fn open_logs_folder() -> Result<String, String> {
    let data_dir = default_data_dir();
    let dir = active_logs_dir(&data_dir);
    open_folder_in_os(&dir)?;
    Ok(dir.to_string_lossy().to_string())
}

#[tauri::command]
fn get_server_port() -> u16 {
    let data_dir = default_data_dir();
    AppConfig::load_from_dir(&data_dir).server_port
}

fn apply_pip_window_flags(win: &tauri::WebviewWindow, pinned: bool) {
    let _ = win.set_always_on_top(true);
    let _ = win.set_resizable(!pinned);
    let _ = win.set_focusable(!pinned);
    let _ = win.set_ignore_cursor_events(pinned);
}

fn clamp_pip_position(app: &tauri::AppHandle, raw_x: i32, raw_y: i32, w: u32, h: u32) -> (f64, f64) {
    if let Ok(Some(mon)) = app.primary_monitor() {
        let scale = mon.scale_factor();
        let mw = (mon.size().width as f64 / scale).max(640.0);
        let mh = (mon.size().height as f64 / scale).max(480.0);
        let max_x = (mw - w as f64 - 16.0).max(16.0);
        let max_y = (mh - h as f64 - 48.0).max(16.0);
        let x = if raw_x <= 0 || raw_x as f64 > max_x {
            max_x
        } else {
            raw_x as f64
        };
        let y = (raw_y as f64).clamp(16.0, max_y);
        (x, y)
    } else {
        (
            (raw_x as f64).clamp(16.0, 960.0),
            (raw_y as f64).clamp(16.0, 520.0),
        )
    }
}

#[tauri::command]
fn pip_log_is_open(app: tauri::AppHandle) -> bool {
    app.get_webview_window("pip-log").is_some()
}

/// Async command is REQUIRED in Tauri v2 on Windows WebView2: building a new WebviewWindow
/// from a synchronous command deadlocks the main thread!
#[tauri::command]
async fn pip_log_open(app: tauri::AppHandle) -> Result<(), String> {
    let data_dir = default_data_dir();
    let cfg = AppConfig::load_from_dir(&data_dir).pip_log;
    let w = cfg.width.clamp(220, 900);
    let h = cfg.height.clamp(160, 800);
    let (px, py) = clamp_pip_position(&app, cfg.x, cfg.y, w, h);

    if let Some(existing) = app.get_webview_window("pip-log") {
        tracing::info!("Re-showing existing pip-log window at ({px}, {py})");
        let _ = existing.unminimize();
        let _ = existing.show();
        let _ = existing.set_position(tauri::Position::Logical(tauri::LogicalPosition::new(px, py)));
        apply_pip_window_flags(&existing, false);
        return Ok(());
    }

    let main_browser_args: Option<String> =
        serde_json::from_str::<serde_json::Value>(include_str!("../tauri.conf.json"))
            .ok()
            .and_then(|v| {
                v.pointer("/app/windows/0/additionalBrowserArgs")
                    .and_then(|s| s.as_str())
                    .map(|s| s.trim().to_string())
            })
            .filter(|s| !s.is_empty());
    let pip_data_dir = data_dir.join("webview-pip");

    // In WebView2, all windows sharing the default UserDataFolder MUST pass the exact same
    // `additional_browser_args` or WebView2 fails with HRESULT(0x8007139F) (ERROR_INVALID_STATE).
    // If sharing the environment still fails (e.g. OneDrive lock), fall back to an isolated data_directory.
    let try_build = |transparent: bool,
                     browser_args: Option<&str>,
                     isolated_dir: Option<&std::path::Path>|
     -> tauri::Result<tauri::WebviewWindow> {
        let mut builder =
            WebviewWindowBuilder::new(&app, "pip-log", WebviewUrl::App("index.html".into()))
                .initialization_script("window.__FORMINGE_VIEW__ = 'pip-log'; try { if (document.documentElement) document.documentElement.classList.add('pip-log-view'); } catch (_) {}")
                .title("Forminge Log PiP")
                .decorations(false)
                .transparent(transparent)
                .always_on_top(true)
                .skip_taskbar(true)
                .focused(false)
                .visible(true)
                .inner_size(w as f64, h as f64)
                .position(px, py);
        if transparent {
            builder = builder.shadow(false);
        }
        if let Some(args) = browser_args {
            builder = builder.additional_browser_args(args);
        }
        if let Some(dir) = isolated_dir {
            let _ = std::fs::create_dir_all(dir);
            builder = builder.data_directory(dir.to_path_buf());
        }
        builder.build()
    };

    tracing::info!("Creating detached pip-log window ({w}x{h} at {px},{py})...");
    // Use clean WebviewUrl::App("index.html") + initialization_script instead of `?view=pip-log`
    // because Tauri v2 asset protocol treats query strings inside App path as literal filenames!
    let attempts: [(&str, bool, Option<&str>, Option<&std::path::Path>); 4] = [
        ("shared-env transparent", true, main_browser_args.as_deref(), None),
        ("shared-env opaque", false, main_browser_args.as_deref(), None),
        ("isolated-dir transparent", true, main_browser_args.as_deref(), Some(&pip_data_dir)),
        ("isolated-dir opaque default-args", false, None, Some(&pip_data_dir)),
    ];

    let mut created = None;
    let mut last_err = String::new();
    for (label, transparent, args, dir) in attempts {
        match try_build(transparent, args, dir) {
            Ok(w) => {
                tracing::info!("Detached pip-log window opened via strategy: {label}");
                created = Some(w);
                break;
            }
            Err(e) => {
                last_err = e.to_string();
                tracing::warn!("pip-log build attempt '{label}' failed: {e}");
            }
        }
    }

    let win = created.ok_or_else(|| {
        tracing::error!("pip-log window failed all strategies: {last_err}");
        format!("Gagal membuka jendela PiP: {last_err}")
    })?;

    let _ = win.show();
    // Never spawn stuck in click-through mode right on open if config had stale pinned state
    apply_pip_window_flags(&win, false);
    Ok(())
}

#[tauri::command]
async fn pip_log_close(app: tauri::AppHandle) {
    if let Some(win) = app.get_webview_window("pip-log") {
        let _ = win.set_ignore_cursor_events(false);
        let _ = win.close();
        tracing::info!("pip-log window closed");
    }
}

#[tauri::command]
async fn pip_log_set_pinned(app: tauri::AppHandle, pinned: bool) -> Result<(), String> {
    let win = app
        .get_webview_window("pip-log")
        .ok_or_else(|| "Buka Popup PiP terlebih dahulu sebelum mengunci!".to_string())?;
    apply_pip_window_flags(&win, pinned);
    tracing::info!("pip-log pinned={pinned}");
    Ok(())
}

pub fn run() {
    let data_dir = default_data_dir();
    let logs_dir = init_logging(&data_dir, "Forminge Overlay");
    let core_handle = CoreHandle::default();
    let setup_core = core_handle.clone();

    let run_res = tauri::Builder::default()
        .manage(core_handle)
        // Register single-instance FIRST so launching a second copy focuses this window and exits cleanly.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            tracing::info!("Second instance detected; focusing existing window");
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.unminimize();
                let _ = win.show();
                let _ = win.set_focus();
            }
        }))
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            install_app_update,
            get_logs_info,
            open_logs_folder,
            get_server_port,
            pip_log_is_open,
            pip_log_open,
            pip_log_close,
            pip_log_set_pinned
        ])
        .setup(move |app| {
            tracing::info!("Tauri setup started");
            let data_dir = default_data_dir();
            let cfg = AppConfig::load_from_dir(&data_dir);
            let port = cfg.server_port;
            let start_minimized = cfg.start_minimized;
            tracing::info!("Loaded config: server_port={port}, start_minimized={start_minimized}");

            let bg_data_dir = data_dir.clone();
            let bg_logs_dir = active_logs_dir(&data_dir);
            let bg_core = setup_core.clone();
            tauri::async_runtime::spawn(async move {
                tracing::info!("Initializing core background workers on Tokio runtime...");
                let ctx = init_context(bg_data_dir);
                {
                    let mut guard = bg_core.0.write().await;
                    *guard = Some(ctx.clone());
                }
                tracing::info!("Core engine initialized; starting Axum server on 127.0.0.1:{port}");
                if let Err(e) = run_server(ctx, port, None).await {
                    let msg = format!(
                        "Gagal menjalankan server overlay di port {port}: {e}\n\nCek log di:\n{}",
                        bg_logs_dir.display()
                    );
                    tracing::error!("Overlay server exited with error: {e}");
                    show_error_dialog("Forminge Overlay - Server Error", &msg);
                }
            });

            // Always open the dashboard visibly on launch; closing (X) hides to System Tray.
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.unminimize();
                let _ = win.show();
                let _ = win.set_focus();
                tracing::info!("Main window shown on startup (start_minimized config={start_minimized} ignored per UX rule)");
            }

            // Build system tray safely so a tray failure never aborts app launch
            let tray_res = (|| -> tauri::Result<()> {
                let show_item = MenuItem::with_id(app, "show", "Show Dashboard", true, None::<&str>)?;
                let unlock_pip_item = MenuItem::with_id(app, "unlock_pip", "Unlock PiP Log", true, None::<&str>)?;
                let logs_item = MenuItem::with_id(app, "logs", "Open Logs Folder", true, None::<&str>)?;
                let quit_item = MenuItem::with_id(app, "quit", "Quit Forminge Overlay", true, None::<&str>)?;
                let menu = Menu::with_items(app, &[&show_item, &unlock_pip_item, &logs_item, &quit_item])?;

                let mut tray_builder = TrayIconBuilder::new()
                    .menu(&menu)
                    .tooltip("Forminge Overlay")
                    .on_menu_event(|app, event| match event.id.as_ref() {
                        "show" => {
                            if let Some(win) = app.get_webview_window("main") {
                                let _ = win.unminimize();
                                let _ = win.show();
                                let _ = win.set_focus();
                            }
                        }
                        "unlock_pip" => {
                            if let Some(win) = app.get_webview_window("pip-log") {
                                apply_pip_window_flags(&win, false);
                            }
                            let handle = app.state::<CoreHandle>().inner().clone();
                            tauri::async_runtime::spawn(async move {
                                if let Some(ctx) = handle.0.read().await.clone() {
                                    let updated = {
                                        let mut cfg = ctx.config.write().await;
                                        cfg.pip_log.pinned = false;
                                        let _ = cfg.save_to_dir(&ctx.data_dir);
                                        cfg.pip_log.clone()
                                    };
                                    ctx.broadcast(forminge_core::state::WsMessage::PipLogUpdated(updated));
                                }
                            });
                            if let Some(win) = app.get_webview_window("main") {
                                let _ = win.unminimize();
                                let _ = win.show();
                                let _ = win.set_focus();
                            }
                        }
                        "logs" => {
                            let d = default_data_dir();
                            let _ = open_folder_in_os(&active_logs_dir(&d));
                        }
                        "quit" => {
                            tracing::info!("User requested quit from tray menu");
                            app.exit(0);
                        }
                        _ => {}
                    })
                    .on_tray_icon_event(|tray, event| {
                        if let TrayIconEvent::Click {
                            button: MouseButton::Left,
                            button_state: MouseButtonState::Up,
                            ..
                        } = event
                        {
                            if let Some(win) = tray.app_handle().get_webview_window("main") {
                                let _ = win.unminimize();
                                let _ = win.show();
                                let _ = win.set_focus();
                            }
                        }
                    });

                if let Some(icon) = app.default_window_icon() {
                    tray_builder = tray_builder.icon(icon.clone());
                }
                tray_builder.build(app)?;
                Ok(())
            })();

            match tray_res {
                Ok(()) => tracing::info!("System tray icon created successfully"),
                Err(e) => tracing::warn!("System tray icon failed (continuing without tray): {e}"),
            }

            tracing::info!("Tauri setup completed cleanly");
            Ok(())
        })
        .on_window_event(|window, event| {
            // Only hide the main Studio window to System Tray; let pip-log close and reset state cleanly.
            if let WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == "main" {
                    api.prevent_close();
                    let _ = window.hide();
                    tracing::debug!("Main window hidden to system tray");
                } else if window.label() == "pip-log" {
                    let app = window.app_handle().clone();
                    let handle = app.state::<CoreHandle>().inner().clone();
                    tauri::async_runtime::spawn(async move {
                        if let Some(ctx) = handle.0.read().await.clone() {
                            let updated = {
                                let mut cfg = ctx.config.write().await;
                                cfg.pip_log.open = false;
                                cfg.pip_log.pinned = false;
                                let _ = cfg.save_to_dir(&ctx.data_dir);
                                cfg.pip_log.clone()
                            };
                            ctx.broadcast(forminge_core::state::WsMessage::PipLogUpdated(updated));
                        }
                    });
                }
            }
        })
        .run(tauri::generate_context!());

    if let Err(e) = run_res {
        let summary = format!("Tauri runtime failed to start: {e}");
        tracing::error!("{summary}");
        write_crash_report(&logs_dir, &summary, &format!("{e:?}"));
        let msg = format!(
            "Forminge Overlay gagal dijalankan:\n\n{e}\n\nKirimkan file log dari folder ini:\n{}",
            logs_dir.display()
        );
        show_error_dialog("Forminge Overlay - Startup Error", &msg);
    }
}
