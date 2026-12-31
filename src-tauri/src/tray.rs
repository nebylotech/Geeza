use crate::models::AppMode;
use crate::orchestrator::AppState;
use serde::Deserialize;
use std::sync::Arc;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};
use std::sync::atomic::{AtomicBool, Ordering};

const TRAY_ICON_PNG: &[u8] = include_bytes!("../icons/tray-off.png");
static TRAY_READY: AtomicBool = AtomicBool::new(false);

pub fn is_ready() -> bool {
    TRAY_READY.load(Ordering::SeqCst)
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrayLabels {
    pub show: String,
    pub mode_off: String,
    pub mode_zapret: String,
    pub mode_vpn: String,
    pub quit: String,
    pub tooltip: String,
}

impl TrayLabels {

    pub fn neutral() -> Self {
        Self {
            show: "GEEZA".to_string(),
            mode_off: "OFF".to_string(),
            mode_zapret: "Zapret".to_string(),
            mode_vpn: "VPN".to_string(),
            quit: "X".to_string(),
            tooltip: "GEEZA".to_string(),
        }
    }
}

fn build_menu(app: &AppHandle, labels: &TrayLabels) -> tauri::Result<Menu<tauri::Wry>> {
    let show_i = MenuItem::with_id(app, "show", &labels.show, true, None::<&str>)?;
    let sep1 = PredefinedMenuItem::separator(app)?;
    let mode_off = MenuItem::with_id(app, "mode_off", &labels.mode_off, true, None::<&str>)?;
    let mode_zapret =
        MenuItem::with_id(app, "mode_zapret", &labels.mode_zapret, true, None::<&str>)?;
    let mode_vpn = MenuItem::with_id(app, "mode_vpn", &labels.mode_vpn, true, None::<&str>)?;
    let sep2 = PredefinedMenuItem::separator(app)?;
    let quit_i = MenuItem::with_id(app, "quit", &labels.quit, true, None::<&str>)?;

    Menu::with_items(
        app,
        &[&show_i, &sep1, &mode_off, &mode_zapret, &mode_vpn, &sep2, &quit_i],
    )
}

pub fn build_tray(app: &tauri::App) -> tauri::Result<()> {
    let labels = TrayLabels::neutral();
    let menu = build_menu(app.handle(), &labels)?;

    let mut builder = TrayIconBuilder::with_id("geeza-tray")
        .menu(&menu)
        .tooltip(&labels.tooltip)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| {
            let state = app.state::<Arc<AppState>>().inner().clone();
            let handle = app.clone();
            match event.id.as_ref() {
                "show" => {
                    if let Some(win) = app.get_webview_window("main") {
                        let _ = win.show();
                        let _ = win.unminimize();
                        let _ = win.set_focus();
                    }
                }
                "mode_off" => {
                    tauri::async_runtime::spawn(async move {
                        let _ = state.switch_mode(&handle, AppMode::Off).await;
                    });
                }
                "mode_zapret" => {
                    tauri::async_runtime::spawn(async move {
                        let _ = state.switch_mode(&handle, AppMode::Zapret).await;
                    });
                }
                "mode_vpn" => {
                    tauri::async_runtime::spawn(async move {
                        let _ = state.switch_mode(&handle, AppMode::Vpn).await;
                    });
                }
                "quit" => {
                    if let Some(win) = app.get_webview_window("main") {
                        let _ = win.hide();
                    }
                    if state.begin_exit() {
                        tauri::async_runtime::spawn(async move {
                            state.cleanup_on_exit().await;
                            crate::win_sys::release_single_instance();
                            handle.exit(0);
                        });
                    }
                }
                _ => {}
            }
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                if let Some(win) = app.get_webview_window("main") {
                    let _ = win.show();
                    let _ = win.unminimize();
                    let _ = win.set_focus();
                }
            }
        });

    let icon = app
        .default_window_icon()
        .cloned()
        .or_else(|| tauri::image::Image::from_bytes(TRAY_ICON_PNG).ok());
    if let Some(icon) = icon {
        builder = builder.icon(icon);
    }
    builder.build(app)?;
    TRAY_READY.store(true, Ordering::SeqCst);
    Ok(())
}

pub fn apply_labels(app: &AppHandle, labels: &TrayLabels) -> tauri::Result<()> {
    let menu = build_menu(app, labels)?;
    if let Some(tray) = app.tray_by_id("geeza-tray") {
        tray.set_menu(Some(menu))?;
        tray.set_tooltip(Some(&labels.tooltip))?;
    }
    Ok(())
}
