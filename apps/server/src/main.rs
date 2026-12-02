#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod assets;
mod engine;
mod server;
mod ui;

use gpui_kit::component::{Theme, ThemeRegistry};

use gpui_kit::{
    px, size, App, AppContext, Bounds, SharedString, TitlebarOptions, WindowBounds, WindowOptions,
};
use std::{path::PathBuf, thread};

use crate::{
    server::{AppConfig, ServerState, UiEvent},
    ui::Dashboard,
};

pub fn init_theme(cx: &mut App) -> anyhow::Result<()> {
    // Embed JSON into the executable at compile time.
    let theme_json = include_str!("../themes/herzha-dark.json");

    // Register the embedded theme.
    ThemeRegistry::global_mut(cx).load_themes_from_str(theme_json)?;

    // Find and apply it.
    let theme_name = SharedString::from("Herzha Dark");

    let theme = ThemeRegistry::global(cx)
        .themes()
        .get(&theme_name)
        .cloned()
        .ok_or_else(|| anyhow::anyhow!("Herzha Dark theme not found"))?;

    Theme::update(cx, |current| {
        current.apply_config(&theme);
    });

    Ok(())
}

fn main() {
    let home = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));

    // Keep the requested config location consistent on Windows, macOS and Linux:
    // <user-folder>/.config/segcut/config.json
    let config_path = home.join(".config").join("segcut").join("config.json");
    let default_download_dir = home.join("Videos").join("SegCut");
    let config = AppConfig::load_or_default(&config_path, default_download_dir);
    std::fs::create_dir_all(&config.download_dir)
        .expect("Unable to create SegCut download directory");

    let (ui_tx, ui_rx) = async_channel::unbounded::<UiEvent>();
    let state = ServerState::new(
        config.download_dir,
        config.max_parallel_segments,
        config_path,
        ui_tx,
    );

    // Keep the WebSocket server on its own Tokio runtime.
    let server_state = state.clone();
    thread::Builder::new()
        .name("segcut-websocket".into())
        .spawn(move || {
            let runtime = tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .expect("Unable to create Tokio runtime");

            runtime.block_on(async move {
                if let Err(error) = server::run(server_state).await {
                    eprintln!("SegCut server failed: {error:#}");
                }
            });
        })
        .expect("Unable to start server thread");

    gpui_kit::application()
        .with_assets(assets::Assets)
        .run(move |cx: &mut App| {
            gpui_kit::init(cx);
            init_theme(cx);

            let bounds = Bounds::centered(None, size(px(1200.0), px(760.0)), cx);

            gpui_kit::open_window(
                WindowOptions {
                    titlebar: Some(TitlebarOptions {
                        title: Some("SegCut".into()),
                        ..Default::default()
                    }),
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                cx,
                move |_window, cx| {
                    let dashboard = cx.new(|_| Dashboard::new(state.clone()));
                    let dashboard_for_events = dashboard.clone();
                    let rx = ui_rx.clone();

                    cx.spawn(async move |cx| {
                        while let Ok(event) = rx.recv().await {
                            let _ = dashboard_for_events.update(cx, |view, cx| {
                                view.handle_event(event);
                                cx.notify();
                            });
                        }
                    })
                    .detach();

                    dashboard
                },
            )
            .expect("Failed to open SegCut window");

            cx.activate(true);
        });
}
