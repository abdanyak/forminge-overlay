use forminge_core::{
    active_logs_dir, default_data_dir, init_context, init_logging, open_folder_in_os,
    read_recent_logs, run_server, show_error_dialog, write_crash_report, AppConfig, AppContext,
};
use serde::Serialize;
use std::sync::Arc;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_updater::UpdaterExt;
use tokio::sync::RwLock;

#[derive(Clone, Default)]
struct CoreHandle(Arc<RwLock<Option<AppContext>>>);

#[derive(Serialize)]
struct UpdateInstallResult {
    available: bool,
    version: Option<String>,
}

#[tauri::command]
async fn install_app_update(app: tauri::AppHandle) -> Result<UpdateInstallResult, String> {
    tracing::info!("Updater: checking for updates...");
    let updater = app.updater().map_err(|e| {
        tracing::error!("Updater init failed: {e}");
        format!("Updater init failed: {e}")
    })?;
    let Some(update) = updater.check().await.map_err(|e| {
        tracing::error!("Update check failed: {e}");
        format!("Update check failed: {e}")
    })? else {
        tracing::info!("Updater: already on latest version");
        return Ok(UpdateInstallResult {
            available: false,
            version: None,
        });
    };
    tracing::info!("Updater: downloading & installing v{}", update.version);
    update
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(|e| {
            tracing::error!("Update install failed: {e}");
            format!("Update install failed: {e}")
        })?;
    tracing::info!("Updater: restarting app");
    app.restart();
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

#[tauri::command]
fn pip_log_open(app: tauri::AppHandle) -> Result<(), String> {
    let data_dir = default_data_dir();
    let cfg = AppConfig::load_from_dir(&data_dir).pip_log;
    if let Some(existing) = app.get_webview_window("pip-log") {
        let _ = existing.show();
        apply_pip_window_flags(&existing, cfg.pinned);
        return Ok(());
    }
    let win = WebviewWindowBuilder::new(&app, "pip-log", WebviewUrl::App("index.html?view=pip-log".into()))
        .title("Forminge Log PiP")
        .decorations(false)
        .transparent(true)
        .always_on_top(true)
        .skip_taskbar(true)
        .shadow(false)
        .focused(false)
        .inner_size(cfg.width.max(220) as f64, cfg.height.max(160) as f64)
        .position(cfg.x as f64, cfg.y as f64)
        .build()
        .map_err(|e| e.to_string())?;
    apply_pip_window_flags(&win, cfg.pinned);
    Ok(())
}

#[tauri::command]
fn pip_log_close(app: tauri::AppHandle) {
    if let Some(win) = app.get_webview_window("pip-log") {
        let _ = win.close();
    }
}

#[tauri::command]
fn pip_log_set_pinned(app: tauri::AppHandle, pinned: bool) -> Result<(), String> {
    if let Some(win) = app.get_webview_window("pip-log") {
        apply_pip_window_flags(&win, pinned);
    }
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
            // Only hide the main Studio window to System Tray; let pip-log close normally.
            if let WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == "main" {
                    api.prevent_close();
                    let _ = window.hide();
                    tracing::debug!("Main window hidden to system tray");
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
