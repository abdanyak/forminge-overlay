use forminge_core::{default_data_dir, init_context, run_server};
use serde::Serialize;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Manager, WindowEvent};
use tauri_plugin_updater::UpdaterExt;
use tracing_subscriber::EnvFilter;

#[derive(Serialize)]
struct UpdateInstallResult {
    available: bool,
    version: Option<String>,
}

#[tauri::command]
async fn install_app_update(app: tauri::AppHandle) -> Result<UpdateInstallResult, String> {
    let updater = app.updater().map_err(|e| format!("Updater init failed: {e}"))?;
    let Some(update) = updater.check().await.map_err(|e| format!("Update check failed: {e}"))? else {
        return Ok(UpdateInstallResult {
            available: false,
            version: None,
        });
    };
    update
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(|e| format!("Update install failed: {e}"))?;
    app.restart();
}

pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("info,piratetok_live_rs=warn")),
        )
        .init();

    tauri::Builder::default()
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(tauri::generate_handler![install_app_update])
        .setup(|app| {
            let data_dir = default_data_dir();
            let ctx = init_context(data_dir);
            let (port, start_minimized) = ctx
                .config
                .try_read()
                .map(|c| (c.server_port, c.start_minimized))
                .unwrap_or((3847, false));

            // Run lightweight Rust Axum server in the background so overlays stay live even when window is hidden
            tauri::async_runtime::spawn(async move {
                if let Err(e) = run_server(ctx, port, None).await {
                    tracing::error!("Overlay server exited with error: {e}");
                }
            });

            if start_minimized {
                if let Some(win) = app.get_webview_window("main") {
                    let _ = win.hide();
                }
            }

            let show_item = MenuItem::with_id(app, "show", "Show Dashboard", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Quit Forminge Overlay", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_item, &quit_item])?;

            let mut tray_builder = TrayIconBuilder::new()
                .menu(&menu)
                .tooltip("Forminge Overlay")
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => {
                        if let Some(win) = app.get_webview_window("main") {
                            let _ = win.show();
                            let _ = win.set_focus();
                        }
                    }
                    "quit" => {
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
        })
        .on_window_event(|window, event| {
            // Minimize to System Tray on close so overlays keep running with low RAM
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running Forminge Overlay");
}
