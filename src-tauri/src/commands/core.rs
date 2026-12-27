use crate::i18n::AppMessage;
use crate::models::{AppConfig, AppMode, LogEntry, RoutingPreset, RoutingSettings, RuntimeStatus, VpnMode, VpnTraffic};
use crate::orchestrator::AppState;
use crate::storage::save_config;
use crate::tray::TrayLabels;
use crate::{win_sys, zapret};
use std::sync::Arc;
use tauri::{AppHandle, Manager, State};
#[tauri::command]
pub fn get_status(state: State<'_, Arc<AppState>>) -> RuntimeStatus {
    state.snapshot_status()
}

#[tauri::command]
pub async fn get_vpn_traffic(state: State<'_, Arc<AppState>>) -> Result<Option<VpnTraffic>, AppMessage> {
    Ok(state.vpn_traffic().await)
}

#[tauri::command]
pub fn get_config(state: State<'_, Arc<AppState>>) -> AppConfig {
    state.config.lock().unwrap().clone()
}

#[tauri::command]
pub fn update_settings(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    zapret_dir: Option<String>,
    zapret_service_autostart: Option<bool>,
    sing_box_path: Option<String>,
    vpn_mode: Option<VpnMode>,
    proxy_port: Option<u16>,
    minimize_to_tray: Option<bool>,
    onboarding_completed: Option<bool>,
    kill_switch: Option<bool>,
    app_autostart: Option<bool>,
) -> Result<AppConfig, AppMessage> {
    let mut current = state.config.lock().unwrap();
    let mut cfg = current.clone();
    if let Some(dir) = zapret_dir {
        cfg.zapret_dir = dir.trim().to_string();
    }
    if let Some(auto) = zapret_service_autostart {
        cfg.zapret_service_autostart = auto;
    }
    if let Some(sb) = sing_box_path {
        let t = sb.trim().to_string();
        cfg.sing_box_path = if t.is_empty() { None } else { Some(t) };
    }
    if let Some(vm) = vpn_mode {
        cfg.vpn_mode = vm;
    }
    if let Some(port) = proxy_port {
        if port >= 1024 {
            cfg.proxy_port = port;
        }
    }
    if let Some(tray) = minimize_to_tray {
        cfg.minimize_to_tray = tray;
    }
    if let Some(done) = onboarding_completed {
        cfg.onboarding_completed = done;
    }
    if let Some(auto_app) = app_autostart {
        win_sys::set_app_autostart(auto_app)?;
        cfg.app_autostart = auto_app;
    }
    if let Some(ks) = kill_switch {
        cfg.kill_switch = ks;
        let is_tun_vpn = *state.mode.lock().unwrap() == AppMode::Vpn && cfg.vpn_mode == VpnMode::Tun;
        if ks && is_tun_vpn {
            let engine = crate::storage::resolve_sing_box_path(&cfg);
            state.enable_kill_switch(Some(&app), &engine)?;
        } else if !ks {
            state.disable_kill_switch(Some(&app));
        }
    }
    save_config(&cfg)?;
    *current = cfg.clone();
    drop(current);
    state.emit_status(&app);
    Ok(cfg)
}

#[tauri::command]
pub async fn update_routing_settings(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    mut settings: RoutingSettings,
) -> Result<AppConfig, AppMessage> {
    use std::sync::atomic::Ordering;
    crate::vpn::routing::validate(&settings)?;
    crate::vpn::routing::normalize_settings(&mut settings);
    let _operation = state.switch_lock.lock().await;
    if state.silent_pause.load(Ordering::SeqCst) || state.test_running.load(Ordering::SeqCst) {
        return Err(AppMessage::new("err.vpnOperationBusy"));
    }
    let previous = {
        let mut current = state.config.lock().unwrap();
        let mut updated = current.clone();
        let previous = updated.routing.clone();
        updated.routing = settings;
        if updated.routing == previous {
            return Ok(current.clone());
        }
        save_config(&updated)?;
        *current = updated;
        previous
    };

    let vpn_active = *state.mode.lock().unwrap() == AppMode::Vpn;
    if vpn_active {
        if let Err(error) = state.switch_mode_locked(&app, AppMode::Vpn).await {
            let rollback = {
                let mut current = state.config.lock().unwrap();
                let mut restored = current.clone();
                restored.routing = previous;
                save_config(&restored).map(|_| *current = restored)
            };
            state.emit_status(&app);
            return match rollback {
                Ok(()) => Err(error),
                Err(restore) => Err(AppMessage::new("err.routingRollback")
                    .with_msg("error", &error)
                    .with_msg("restore", &restore)),
            };
        }
    }
    state.emit_status(&app);
    let config = state.config.lock().unwrap().clone();
    Ok(config)
}

#[tauri::command]
pub async fn apply_routing_preset(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    preset: RoutingPreset,
) -> Result<AppConfig, AppMessage> {
    use std::sync::atomic::Ordering;
    let _operation = state.switch_lock.lock().await;
    if state.silent_pause.load(Ordering::SeqCst) || state.test_running.load(Ordering::SeqCst) {
        return Err(AppMessage::new("err.vpnOperationBusy"));
    }
    let previous = {
        let mut current = state.config.lock().unwrap();
        let mut updated = current.clone();
        let previous = updated.routing.clone();
        let mut preset_settings = crate::vpn::routing::settings_for_preset(preset);
        preset_settings.bypass_domains = previous.bypass_domains.clone();
        preset_settings.bypass_ips = previous.bypass_ips.clone();
        preset_settings.bypass_apps = previous.bypass_apps.clone();
        preset_settings.dns_preset = previous.dns_preset.clone();
        preset_settings.custom_dns = previous.custom_dns.clone();
        updated.routing = preset_settings;
        if updated.routing == previous {
            return Ok(current.clone());
        }
        save_config(&updated)?;
        *current = updated;
        previous
    };

    let vpn_active = *state.mode.lock().unwrap() == AppMode::Vpn;
    if vpn_active {
        if let Err(error) = state.switch_mode_locked(&app, AppMode::Vpn).await {
            let rollback = {
                let mut current = state.config.lock().unwrap();
                let mut restored = current.clone();
                restored.routing = previous;
                save_config(&restored).map(|_| *current = restored)
            };
            state.emit_status(&app);
            return match rollback {
                Ok(()) => Err(error),
                Err(restore) => Err(AppMessage::new("err.routingRollback")
                    .with_msg("error", &error).with_msg("restore", &restore)),
            };
        }
    }
    state.emit_status(&app);
    let config = state.config.lock().unwrap().clone();
    Ok(config)
}

#[tauri::command]
pub async fn switch_mode(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    target: AppMode,
) -> Result<RuntimeStatus, AppMessage> {
    state.switch_mode(&app, target).await
}

#[tauri::command]
pub fn relaunch_as_admin(app: AppHandle) -> Result<(), AppMessage> {
    win_sys::relaunch_as_admin()?;
    app.exit(0);
    Ok(())
}

#[tauri::command]
pub async fn exit_app(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
) -> Result<(), AppMessage> {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.hide();
    }
    if state.begin_exit() {
        state.cleanup_on_exit().await;
    }
    win_sys::release_single_instance();
    app.exit(0);
    Ok(())
}

#[tauri::command]
pub async fn emergency_reset(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    remove_zapret_service: bool,
) -> Result<RuntimeStatus, AppMessage> {
    state.push_log(
        Some(&app),
        "guard",
        "warn",
        AppMessage::new("log.emergencyResetStart"),
    );
    state.switch_mode(&app, AppMode::Off).await?;
    let logs = zapret::stop_zapret_service(remove_zapret_service).await;
    for l in logs {
        state.push_log(Some(&app), "guard", "info", l);
    }
    win_sys::disable_proxy()?;
    state.disable_kill_switch(Some(&app));
    if let Err(e) = crate::system_dns::restore_system_dns() {
        state.push_log(Some(&app), "dns", "warn", e);
    } else {
        let mut cfg = state.config.lock().unwrap();
        if cfg.system_dns_enabled {
            cfg.system_dns_enabled = false;
            let _ = save_config(&cfg);
        }
    }
    state.push_log(
        Some(&app),
        "guard",
        "success",
        AppMessage::new("log.emergencyResetDone"),
    );
    Ok(state.emit_status(&app))
}

#[tauri::command]
pub fn kill_external_process(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    process_name: String,
) -> Result<RuntimeStatus, AppMessage> {
    let (code, out) = win_sys::kill_process_by_name(&process_name);
    state.push_log(
        Some(&app),
        "guard",
        if code == 0 { "info" } else { "warn" },
        AppMessage::new("log.taskkillResult")
            .with("process", process_name)
            .with("code", code)
            .with("output", out),
    );
    Ok(state.emit_status(&app))
}

#[tauri::command]
pub fn set_tray_labels(app: AppHandle, labels: TrayLabels) -> Result<(), AppMessage> {
    crate::tray::apply_labels(&app, &labels)
        .map_err(|e| AppMessage::new("err.trayUpdate").detail(e.to_string()))
}

#[tauri::command]
pub fn get_logs(state: State<'_, Arc<AppState>>) -> Vec<LogEntry> {
    state.get_logs()
}

#[tauri::command]
pub fn get_system_dns_status(state: State<'_, Arc<AppState>>) -> crate::system_dns::SystemDnsStatus {
    let cfg = state.config.lock().unwrap();
    crate::system_dns::build_status(
        cfg.system_dns_enabled,
        &cfg.routing.dns_preset,
        &cfg.routing.custom_dns,
    )
}

#[tauri::command]
pub async fn set_system_dns(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    enabled: bool,
    preset: String,
    custom_dns: String,
) -> Result<crate::system_dns::SystemDnsStatus, AppMessage> {
    let norm_preset = if preset.trim().is_empty() {
        "cloudflare".to_string()
    } else {
        preset.trim().to_lowercase()
    };
    let norm_custom = custom_dns.trim().to_string();

    let status = if enabled {
        crate::system_dns::apply_system_dns(&norm_preset, &norm_custom).await?
    } else {
        crate::system_dns::restore_system_dns()?;
        crate::system_dns::build_status(false, &norm_preset, &norm_custom)
    };

    {
        let mut current = state.config.lock().unwrap();
        let mut updated = current.clone();
        updated.system_dns_enabled = status.enabled;
        updated.routing.dns_preset = status.preset.clone();
        updated.routing.custom_dns = status.custom_dns.clone();
        save_config(&updated)?;
        *current = updated;
    }

    state.emit_status(&app);
    Ok(status)
}

#[tauri::command]
pub fn clear_logs(state: State<'_, Arc<AppState>>) {
    state.clear_logs();
}

