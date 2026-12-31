mod commands;
mod engines;
mod i18n;
mod killswitch;
mod models;
mod orchestrator;
mod storage;
mod system_dns;
mod tg_proxy;
mod tray;
mod updater;
mod vpn;
mod win_sys;
mod zapret;

use orchestrator::AppState;
use std::sync::Arc;
use tauri::{Emitter, Manager, WindowEvent};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let args: Vec<String> = std::env::args().collect();
    if let Some(pos) = args.iter().position(|arg| arg == "--update-watchdog") {
        if args.len() >= pos + 4 {
            let old_pid = args[pos + 3].parse().unwrap_or(0);
            win_sys::run_update_watchdog(&args[pos + 1], &args[pos + 2], old_pid);
        }
        return;
    }

    win_sys::set_app_user_model_id();
    let wait_for_relaunch = args.iter().any(|arg| arg == "--relaunch");
    let is_autostart = args.iter().any(|arg| arg == "--autostart");
    if !win_sys::acquire_single_instance(wait_for_relaunch) {
        win_sys::signal_focus_request();
        win_sys::focus_existing_window();
        return;
    }
    // Drop any stale focus signal left over from a previous session so that
    // an autostarted instance stays in the tray instead of popping up.
    let _ = win_sys::take_focus_request();

    std::panic::set_hook(Box::new(|info| {
        let path = storage::app_data_dir().join("crash.log");
        let msg = format!("{info}\n");
        let _ = std::fs::write(path, msg);
    }));

    let app_state = Arc::new(AppState::new());

    tauri::Builder::default()
        .manage(app_state)
        .setup(move |app| {
            if !is_autostart {
                if let Some(win) = app.get_webview_window("main") {
                    let _ = win.show();
                    let _ = win.set_focus();
                }
            }
            if let Err(e) = tray::build_tray(app) {
                storage::append_log_line("tray", "error", &e.to_string());
                if let Some(win) = app.get_webview_window("main") {
                    let _ = win.show();
                }
            }
            let focus_handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                loop {
                    if win_sys::take_focus_request() {
                        if let Some(win) = focus_handle.get_webview_window("main") {
                            let _ = win.show();
                            let _ = win.unminimize();
                            let _ = win.set_focus();
                        }
                    }
                    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
                }
            });
            let st = app.state::<Arc<AppState>>().inner().clone();
            if st.config.lock().unwrap().app_autostart {
                let _ = win_sys::ensure_app_autostart();
            }
            let mode = *st.mode.lock().unwrap();
            orchestrator::sync_app_icons(app.handle(), mode);
            let (enabled, opts, last_mode) = {
                let mut cfg = st.config.lock().unwrap();
                let (opts, changed) = tg_proxy::ensure_options(&mut cfg);
                if changed {
                    let _ = storage::save_config(&cfg);
                }
                (cfg.tg_proxy_enabled, opts, cfg.last_mode)
            };
            let auto_update = opts.auto_update;
            if enabled {
                let st_tg = st.clone();
                let handle = app.handle().clone();
                tauri::async_runtime::spawn(async move {
                    match st_tg.tg_proxy.lock().await.start(&opts).await {
                        Ok(info) => st_tg.push_log(
                            Some(&handle),
                            "tg-proxy",
                            "success",
                            i18n::AppMessage::new("log.tgProxyStarted").with("port", info.port as u64),
                        ),
                        Err(e) => st_tg.push_log(Some(&handle), "tg-proxy", "error", e),
                    }
                });
            }
            if auto_update {
                let st_upd = st.clone();
                let handle = app.handle().clone();
                tauri::async_runtime::spawn(async move {
                    tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                    engines::auto_update_tg_proxy(handle, st_upd).await;
                });
            }
            if is_autostart && mode == models::AppMode::Off {
                if let Some(restore_mode) = last_mode {
                    let st_mode = st.clone();
                    let handle = app.handle().clone();
                    tauri::async_runtime::spawn(async move {
                        let _ = st_mode.switch_mode(&handle, restore_mode).await;
                    });
                }
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if matches!(event, WindowEvent::Focused(true)) {
                let _ = window.emit("app-focused", ());
            }
            if let WindowEvent::CloseRequested { api, .. } = event {
                let state = window.state::<Arc<AppState>>();
                let minimize = tray::is_ready() && state.config.lock().unwrap().minimize_to_tray;
                if minimize {
                    api.prevent_close();
                    let _ = window.hide();
                } else {
                    let st = state.inner().clone();
                    let handle = window.app_handle().clone();
                    api.prevent_close();
                    let _ = window.hide();
                    if st.begin_exit() {
                        tauri::async_runtime::spawn(async move {
                            st.cleanup_on_exit().await;
                            win_sys::release_single_instance();
                            handle.exit(0);
                        });
                    }
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::core::get_status,
            commands::core::get_vpn_traffic,
            commands::core::get_config,
            commands::core::update_settings,
            commands::core::apply_routing_preset,
            commands::core::update_routing_settings,
            commands::core::switch_mode,
            commands::core::relaunch_as_admin,
            commands::core::exit_app,
            commands::core::emergency_reset,
            commands::core::kill_external_process,
            commands::core::get_logs,
            commands::core::clear_logs,
            commands::core::set_tray_labels,
            commands::zapret::list_zapret_strategies,
            commands::zapret::select_zapret_strategy,
            commands::zapret::get_zapret_options,
            commands::zapret::save_zapret_options,
            commands::zapret::update_zapret_ipset,
            commands::zapret::get_zapret_hosts_status,
            commands::zapret::update_zapret_hosts,
            commands::zapret::remove_zapret_hosts,
            commands::zapret::read_zapret_list,
            commands::zapret::save_zapret_list,
            commands::zapret::start_strategy_test,
            commands::zapret::cancel_strategy_test,
            commands::vpn::import_vpn_links,
            commands::vpn::refresh_vpn_subscription,
            commands::vpn::delete_vpn_subscription,
            commands::vpn::select_vpn_profile,
            commands::vpn::ping_all_vpn_profiles,
            commands::vpn::download_sing_box_binary,
            engines::check_engine_updates,
            engines::download_zapret_binary,
            engines::download_tg_proxy_binary,
            updater::check_app_update,
            updater::download_and_install_update,
            updater::show_update_notification,
            tg_proxy::get_tg_proxy_status,
            tg_proxy::get_tg_proxy_options,
            tg_proxy::save_tg_proxy_options,
            tg_proxy::regenerate_tg_proxy_secret,
            tg_proxy::set_tg_proxy_enabled,
            tg_proxy::open_tg_proxy_link,
            commands::core::get_system_dns_status,
            commands::core::set_system_dns,
        ])
        .run(tauri::generate_context!())
        .expect("error while running GEEZA application");
}
