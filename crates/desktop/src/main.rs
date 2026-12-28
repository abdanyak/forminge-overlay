#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod assets_ui;
mod pages;
mod single_instance;
mod theme_defs;
mod tray;

use app::FormingeApp;
use assets_ui::load_app_icon_rgba;
use egui::{IconData, ViewportBuilder};
use forminge_core::{
    active_logs_dir, default_data_dir, init_context, init_logging, run_server, show_error_dialog,
    write_crash_report, AppConfig,
};
use single_instance::SingleInstanceGuard;
use std::sync::Arc;
use tray::DesktopTray;

fn main() {
    let data_dir = default_data_dir();
    let logs_dir = init_logging(&data_dir, "Forminge Overlay (Pure Rust Desktop)");

    let _guard = match SingleInstanceGuard::acquire(
        "Global\\FormingeOverlaySingleInstance",
        "Forminge Overlay",
    ) {
        Some(g) => g,
        None => {
            tracing::info!("Another instance of Forminge Overlay is already running; exiting cleanly");
            return;
        }
    };

    let config = AppConfig::load_from_dir(&data_dir);
    let port = config.server_port;
    tracing::info!("Starting pure Rust Forminge Overlay desktop UI (server_port={port})");

    let rt = match tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
    {
        Ok(r) => r,
        Err(e) => {
            let msg = format!("Failed creating Tokio runtime: {e}");
            write_crash_report(&logs_dir, &msg, &format!("{e:?}"));
            show_error_dialog("Forminge Overlay - Startup Error", &msg);
            return;
        }
    };

    let _enter = rt.enter();
    let ctx_core = init_context(data_dir.clone());
    let server_ctx = ctx_core.clone();
    let bg_logs_dir = active_logs_dir(&data_dir);
    rt.spawn(async move {
        if let Err(e) = run_server(server_ctx, port, None).await {
            tracing::error!("Local overlay server failed on port {port}: {e}");
            show_error_dialog(
                "Forminge Overlay - Server Error",
                &format!(
                    "Gagal menjalankan server overlay di port {port}: {e}\n\nCek log di:\n{}",
                    bg_logs_dir.display()
                ),
            );
        }
    });

    let icon_rgba = load_app_icon_rgba();
    let viewport_icon = icon_rgba
        .as_ref()
        .map(|(rgba, w, h)| Arc::new(IconData { rgba: rgba.clone(), width: *w, height: *h }));
    let tray = icon_rgba
        .as_ref()
        .and_then(|(rgba, w, h)| DesktopTray::new(rgba.clone(), *w, *h));

    let mut viewport = ViewportBuilder::default()
        .with_title("Forminge Overlay")
        .with_inner_size([1280.0, 800.0])
        .with_min_inner_size([960.0, 620.0])
        .with_visible(true);
    if let Some(ic) = viewport_icon {
        viewport = viewport.with_icon(ic);
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    let initial_page = {
        let mut args = std::env::args().skip(1);
        let mut picked = None;
        while let Some(a) = args.next() {
            if a == "--page" {
                picked = args.next();
            }
        }
        picked
    };

    let run_res = eframe::run_native(
        "Forminge Overlay",
        options,
        Box::new(move |cc| {
            let mut app = FormingeApp::new(cc, rt, ctx_core, data_dir, config, tray);
            if let Some(p) = initial_page.as_deref() {
                app.active_page = match p.to_ascii_lowercase().as_str() {
                    "themes" => app::Page::Themes,
                    "likes" => app::Page::Likes,
                    "alerts" => app::Page::Alerts,
                    "avatar" => app::Page::Avatar,
                    "valorant" => app::Page::Valorant,
                    "mlbb" => app::Page::Mlbb,
                    "canvas" => app::Page::Canvas,
                    "voice" => app::Page::Voice,
                    "simulator" => app::Page::Simulator,
                    "settings" => app::Page::Settings,
                    _ => app::Page::Dashboard,
                };
            }
            Ok(Box::new(app))
        }),
    );

    if let Err(e) = run_res {
        let msg = format!("Native Rust GUI failed to start: {e}");
        tracing::error!("{msg}");
        write_crash_report(&logs_dir, &msg, &format!("{e:?}"));
        show_error_dialog(
            "Forminge Overlay - UI Error",
            &format!("{msg}\n\nLog: {}", logs_dir.display()),
        );
    }
}
