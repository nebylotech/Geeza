mod commands;
mod engines;
mod i18n;
mod killswitch;
mod models;
mod orchestrator;
mod storage;
mod tray;
mod updater;
mod vpn;
mod win_sys;
mod zapret;

use orchestrator::AppState;
use std::sync::Arc;
use tauri::{Manager, WindowEvent};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let wait_for_relaunch = std::env::args().any(|arg| arg == "--relaunch");
    if !win_sys::acquire_single_instance(wait_for_relaunch) {
        win_sys::focus_existing_window();
        return;
    }

    std::panic::set_hook(Box::new(|info| {
        let path = storage::app_data_dir().join("crash.log");
        let msg = format!("{info}\n");
        let _ = std::fs::write(path, msg);
    }));

    let app_state = Arc::new(AppState::new());

    tauri::Builder::default()
        .manage(app_state)
        .setup(|app| {
            let _ = tray::build_tray(app);
            let mode = *app.state::<Arc<AppState>>().mode.lock().unwrap();
            orchestrator::sync_app_icons(app.handle(), mode);
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let state = window.state::<Arc<AppState>>();
                let minimize = state.config.lock().unwrap().minimize_to_tray;
                if minimize {
                    api.prevent_close();
                    let _ = window.hide();
                } else {
                    let st = state.inner().clone();
                    let handle = window.app_handle().clone();
                    api.prevent_close();
                    tauri::async_runtime::spawn(async move {
                        st.cleanup_on_exit().await;
                        handle.exit(0);
                    });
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
            commands::core::emergency_reset,
            commands::core::kill_external_process,
            commands::core::get_logs,
            commands::core::clear_logs,
            commands::core::set_tray_labels,
            commands::zapret::list_zapret_strategies,
            commands::zapret::select_zapret_strategy,
            commands::zapret::get_zapret_options,
            commands::zapret::save_zapret_options,
            commands::zapret::set_zapret_ipset_mode,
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
            updater::check_app_update,
            updater::download_and_install_update,
            updater::show_update_notification,
        ])
        .run(tauri::generate_context!())
        .expect("error while running GEEZA application");
}
