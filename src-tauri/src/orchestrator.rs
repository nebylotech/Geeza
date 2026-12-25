use crate::i18n::AppMessage;
use crate::models::{AppConfig, AppMode, LogEntry, RuntimeStatus, RoutingSettings, VpnMode, VpnProfile, VpnTraffic};
use crate::storage::{load_config, resolve_sing_box_path, save_config, sing_box_config_path};
use crate::vpn::generate_sing_box_config;
use crate::vpn::session::{TrafficMeter, VpnController};
use crate::win_sys::{
    hidden_tokio_command, inspect_conflicts, is_elevated, SystemProxyLease,
};
use crate::zapret::{
    detect_zapret_binary, install_and_start_zapret_service, list_strategies, stop_zapret_service,
};
use chrono::{Local, Utc};
use std::collections::VecDeque;
use std::fs;
use std::process::Stdio;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, Manager};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Child;
use tokio::sync::Mutex as AsyncMutex;
use tokio::time::{sleep, timeout, Duration, Instant};

const MAX_LOGS: usize = 500;

fn strip_ansi(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' && chars.peek() == Some(&'[') {
            chars.next();
            for next in chars.by_ref() {
                if ('@'..='~').contains(&next) {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

const ICON_OFF_PNG: &[u8] = include_bytes!("../icons/tray-off.png");
const ICON_VPN_PNG: &[u8] = include_bytes!("../icons/tray-vpn.png");
const ICON_ZAPRET_PNG: &[u8] = include_bytes!("../icons/tray-zapret.png");

pub fn sync_app_icons(app: &AppHandle, mode: AppMode) {
    let bytes = match mode {
        AppMode::Vpn => ICON_VPN_PNG,
        AppMode::Zapret => ICON_ZAPRET_PNG,
        AppMode::Off => ICON_OFF_PNG,
        AppMode::Switching => return,
    };
    if let Ok(img) = tauri::image::Image::from_bytes(bytes) {
        if let Some(tray) = app.tray_by_id("geeza-tray") {
            let _ = tray.set_icon(Some(img.clone()));
        }
        if let Some(win) = app.get_webview_window("main") {
            let _ = win.set_icon(img);
        }
    }
}

async fn wait_for_vpn_ready(
    child: &mut Child,
    port: u16,
    controller: &VpnController,
    shutting_down: &AtomicBool,
    switch_generation: &AtomicU64,
    expected_gen: u64,
) -> Result<(), AppMessage> {
    let deadline = Instant::now() + Duration::from_secs(30);
    let mut listener_ready = false;
    let mut api_ready = false;
    loop {
        if shutting_down.load(Ordering::SeqCst)
            || switch_generation.load(Ordering::SeqCst) != expected_gen
        {
            return Err(AppMessage::new("err.vpnOperationBusy"));
        }
        if let Some(exit) = child.try_wait()
            .map_err(|e| AppMessage::new("err.singBoxSpawn").detail(e.to_string()))?
        {
            let code = exit.code().map(|c| c.to_string()).unwrap_or_default();
            return Err(AppMessage::new("err.singBoxExitedImmediately").with("code", code));
        }

        if !listener_ready {
            listener_ready = matches!(timeout(
                Duration::from_millis(250),
                tokio::net::TcpStream::connect(("127.0.0.1", port)),
            ).await, Ok(Ok(_)));
        }
        if !api_ready {
            api_ready = controller.ready().await;
        }
        if listener_ready && api_ready {
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err(AppMessage::new("err.vpnStartupTimeout"));
        }
        sleep(Duration::from_millis(150)).await;
    }
}

#[derive(Clone)]
struct VpnLaunch {
    profile: VpnProfile,
    mode: VpnMode,
    port: u16,
    routing: RoutingSettings,
    engine: PathBuf,
}

impl VpnLaunch {
    fn prepare(config: &AppConfig) -> Result<Self, AppMessage> {
        let engine = resolve_sing_box_path(config);
        if !engine.is_file() {
            return Err(AppMessage::new("err.singBoxMissing").with("path", engine.display().to_string()));
        }
        if config.vpn_mode == VpnMode::Tun && !is_elevated() {
            return Err(AppMessage::new("err.vpnTunAdminRequired"));
        }
        let profile = config.selected_vpn_id.as_ref()
            .and_then(|id| config.vpn_profiles.iter().find(|p| &p.id == id))
            .or_else(|| config.vpn_profiles.first())
            .cloned()
            .ok_or_else(|| AppMessage::new("err.vpnNoServerSelected"))?;
        crate::vpn::validate_profile(&profile)?;
        crate::vpn::routing::validate(&config.routing)?;
        Ok(Self {
            profile,
            mode: config.vpn_mode,
            port: config.proxy_port,
            routing: config.routing.clone(),
            engine,
        })
    }
}

pub struct AppState {
    pub config: Mutex<AppConfig>,
    pub mode: Mutex<AppMode>,
    pub connected_since: Mutex<Option<i64>>,
    pub last_error: Mutex<Option<AppMessage>>,
    pub logs: Mutex<VecDeque<LogEntry>>,
    pub sing_box_child: AsyncMutex<Option<Child>>,
    traffic_meter: Mutex<TrafficMeter>,
    pub switch_lock: AsyncMutex<()>,
    pub test_running: AtomicBool,
    pub test_cancel: Arc<AtomicBool>,
    proxy_lease: Mutex<Option<SystemProxyLease>>,
    active_vpn: Mutex<Option<VpnLaunch>>,
    pub kill_switch: Mutex<crate::killswitch::KillSwitch>,
    pub tg_proxy: AsyncMutex<crate::tg_proxy::TgProxyManager>,
    shutting_down: AtomicBool,
    exit_started: AtomicBool,
    switch_generation: AtomicU64,
    pub silent_pause: AtomicBool,
}

impl AppState {
    pub fn new() -> Self {
        let mut config = load_config();

        if config.selected_strategy.is_none() {
            if let Ok(strats) = list_strategies(&config.zapret_dir) {
                if let Some(inst) = strats.iter().find(|s| s.is_installed_service) {
                    config.selected_strategy = Some(inst.file_name.clone());
                } else if let Some(first) = strats.first() {
                    config.selected_strategy = Some(first.file_name.clone());
                }
                let _ = save_config(&config);
            }
        }

        let conflicts = inspect_conflicts(false);
        let initial_mode = if conflicts.zapret_service.state == "RUNNING" || conflicts.winws_running {
            AppMode::Zapret
        } else {
            AppMode::Off
        };

        Self {
            config: Mutex::new(config),
            mode: Mutex::new(initial_mode),
            connected_since: Mutex::new(if initial_mode == AppMode::Zapret {
                Some(Utc::now().timestamp())
            } else {
                None
            }),
            last_error: Mutex::new(None),
            logs: Mutex::new(VecDeque::with_capacity(MAX_LOGS)),
            sing_box_child: AsyncMutex::new(None),
            traffic_meter: Mutex::new(TrafficMeter::default()),
            switch_lock: AsyncMutex::new(()),
            test_running: AtomicBool::new(false),
            test_cancel: Arc::new(AtomicBool::new(false)),
            proxy_lease: Mutex::new(None),
            active_vpn: Mutex::new(None),
            kill_switch: Mutex::new(crate::killswitch::KillSwitch::new()),
            tg_proxy: AsyncMutex::new(crate::tg_proxy::TgProxyManager::new()),
            shutting_down: AtomicBool::new(false),
            exit_started: AtomicBool::new(false),
            switch_generation: AtomicU64::new(0),
            silent_pause: AtomicBool::new(false),
        }
    }

    pub fn begin_exit(&self) -> bool {
        self.shutting_down.store(true, Ordering::SeqCst);
        self.switch_generation.fetch_add(1, Ordering::SeqCst);
        self.test_cancel.store(true, Ordering::SeqCst);
        !self.exit_started.swap(true, Ordering::SeqCst)
    }

    pub fn active_subscription(&self) -> Option<String> {
        self.active_vpn.lock().unwrap().as_ref().and_then(|launch| launch.profile.subscription_id.clone())
    }

    pub fn push_log(&self, app: Option<&AppHandle>, source: &str, level: &str, message: AppMessage) {
        let log_text = serde_json::to_string(&message).unwrap_or_else(|_| message.code.clone());
        crate::storage::append_log_line(source, level, &log_text);
        let entry = LogEntry {
            timestamp: Local::now().format("%H:%M:%S").to_string(),
            source: source.to_string(),
            level: level.to_string(),
            message,
        };
        {
            let mut logs = self.logs.lock().unwrap();
            if logs.len() >= MAX_LOGS {
                logs.pop_front();
            }
            logs.push_back(entry.clone());
        }
        if let Some(handle) = app {
            let _ = handle.emit("log-entry", &entry);
        }
    }

    pub fn get_logs(&self) -> Vec<LogEntry> {
        self.logs.lock().unwrap().iter().cloned().collect()
    }

    pub fn clear_logs(&self) {
        self.logs.lock().unwrap().clear();
    }

    pub fn snapshot_status(&self) -> RuntimeStatus {
        let cfg = self.config.lock().unwrap().clone();
        let mode = *self.mode.lock().unwrap();
        let connected_since = *self.connected_since.lock().unwrap();
        let last_error = self.last_error.lock().unwrap().clone();
        let managed_vpn_running = matches!(mode, AppMode::Vpn | AppMode::Switching);
        let conflicts = inspect_conflicts(managed_vpn_running);

        let sb_path = resolve_sing_box_path(&cfg);
        let sing_box_installed = sb_path.is_file();
        let zapret_bin = detect_zapret_binary(&cfg.zapret_dir);

        let active_vpn = self.active_vpn.lock().unwrap().clone();

        let active_strategy = conflicts
            .installed_zapret_strategy
            .clone()
            .or_else(|| cfg.selected_strategy.clone());

        RuntimeStatus {
            mode,
            is_admin: is_elevated(),
            connected_since,
            active_strategy,
            active_vpn_name: active_vpn.as_ref().map(|launch| launch.profile.name.clone()),
            active_vpn_id: active_vpn.as_ref().map(|launch| launch.profile.id.clone()),
            vpn_mode: active_vpn.as_ref().map(|launch| launch.mode).unwrap_or(cfg.vpn_mode),
            sing_box_installed,
            sing_box_path: sb_path.to_string_lossy().to_string(),
            zapret_dir_valid: zapret_bin.is_some(),
            zapret_binary_name: zapret_bin.map(|(_, name)| name),
            last_error,
            conflicts,
            test_running: self.test_running.load(Ordering::Relaxed),
            vpn_paused: mode == AppMode::Vpn && self.silent_pause.load(Ordering::SeqCst),
        }
    }

    pub fn emit_status(&self, app: &AppHandle) -> RuntimeStatus {
        let st = self.snapshot_status();
        sync_app_icons(app, if st.vpn_paused { AppMode::Off } else { st.mode });
        let _ = app.emit("status-changed", &st);
        st
    }

    async fn sample_traffic(&self) -> Option<VpnTraffic> {
        let controller = {
            let meter = self.traffic_meter.lock().unwrap();
            match meter.controller() {
                Some(controller) => controller,
                None => return Some(meter.total()),
            }
        };
        let sample = controller.traffic().await?;
        self.traffic_meter.lock().unwrap().record(&controller, sample)
    }

    pub async fn vpn_traffic(&self) -> Option<VpnTraffic> {
        if *self.mode.lock().unwrap() != AppMode::Vpn {
            return None;
        }
        self.sample_traffic().await
    }

    fn monitor_vpn(self: &Arc<Self>, app: &AppHandle, controller: VpnController) {
        let state = Arc::clone(self);
        let app = app.clone();
        tokio::spawn(async move {
            loop {
                sleep(Duration::from_secs(1)).await;
                if !state.traffic_meter.lock().unwrap().is_current(&controller) {
                    return;
                }
                let _switch = state.switch_lock.lock().await;
                if !state.traffic_meter.lock().unwrap().is_current(&controller) {
                    return;
                }
                let exit_code = {
                    let mut guard = state.sing_box_child.lock().await;
                    let result = guard.as_mut().map(Child::try_wait);
                    match result {
                        Some(Ok(None)) => continue,
                        Some(Ok(Some(status))) => {
                            *guard = None;
                            status.code().map(|code| code.to_string()).unwrap_or_default()
                        }
                        Some(Err(error)) => error.to_string(),
                        None => String::new(),
                    }
                };
                state.stop_vpn_internal(Some(&app)).await;
                *state.active_vpn.lock().unwrap() = None;
                let error = AppMessage::new("err.vpnProcessExited").with("detail", exit_code);
                *state.mode.lock().unwrap() = AppMode::Off;
                *state.connected_since.lock().unwrap() = None;
                *state.last_error.lock().unwrap() = Some(error.clone());
                state.push_log(Some(&app), "vpn", "error", error);
                state.emit_status(&app);
                return;
            }
        });
    }

    fn restore_proxy(&self) -> Result<(), AppMessage> {
        let mut guard = self.proxy_lease.lock().unwrap();
        if let Some(lease) = guard.as_mut() {
            lease.restore()?;
            *guard = None;
        }
        Ok(())
    }

    pub fn disable_kill_switch(&self, app: Option<&AppHandle>) {
        let was_active = {
            let mut ks = self.kill_switch.lock().unwrap();
            let active = ks.is_active();
            ks.disable();
            active
        };
        if was_active {
            self.push_log(app, "vpn", "info", AppMessage::new("log.killSwitchDisabled"));
        }
    }

    pub fn enable_kill_switch(&self, app: Option<&AppHandle>, sing_box_exe: &std::path::Path) -> Result<(), AppMessage> {
        let mut ks = self.kill_switch.lock().unwrap();
        ks.enable(sing_box_exe)?;
        self.push_log(app, "vpn", "info", AppMessage::new("log.killSwitchEnabled"));
        Ok(())
    }

    async fn stop_vpn_internal(&self, app: Option<&AppHandle>) {
        let _ = self.sample_traffic().await;
        self.traffic_meter.lock().unwrap().detach();
        if let Err(error) = self.restore_proxy() {
            self.push_log(app, "vpn", "warn", error);
        }
        let mut child_guard = self.sing_box_child.lock().await;
        if let Some(mut child) = child_guard.take() {
            self.push_log(app, "vpn", "info", AppMessage::new("log.stoppingSingBox"));
            let _ = child.kill().await;
            let _ = timeout(Duration::from_secs(2), child.wait()).await;
        }

        let leftover = crate::win_sys::list_matching_processes(&["sing-box.exe"]);
        if !leftover.is_empty() {
            for proc_name in leftover {
                let (code, out) = crate::win_sys::kill_process_by_name(&proc_name);
                self.push_log(
                    app,
                    "vpn",
                    "warn",
                    AppMessage::new("log.taskkillResult")
                        .with("process", proc_name)
                        .with("code", code)
                        .with("output", out),
                );
            }
            sleep(Duration::from_millis(250)).await;
        }
        let _ = fs::remove_file(sing_box_config_path());
    }

    async fn start_vpn(self: &Arc<Self>, app: &AppHandle, launch: &VpnLaunch) -> Result<(), AppMessage> {
        self.restore_proxy()?;
        let controller = VpnController::new()?;
        let config = generate_sing_box_config(
            &launch.profile, launch.mode, launch.port, &launch.routing, &controller,
        )?;
        let path = sing_box_config_path();
        fs::write(&path, config)
            .map_err(|e| AppMessage::new("err.singBoxConfigWrite").detail(e.to_string()))?;
        let data_dir = crate::storage::app_data_dir();
        let mut check = hidden_tokio_command(launch.engine.to_string_lossy().as_ref());
        check
            .current_dir(&data_dir)
            .args(["check", "-c", &path.to_string_lossy()])
            .kill_on_drop(true);
        let output = timeout(Duration::from_secs(15), check.output()).await
            .map_err(|_| AppMessage::new("err.singBoxCheckTimeout"))?
            .map_err(|e| AppMessage::new("err.singBoxSpawn").detail(e.to_string()))?;

        if !output.status.success() {
            return Err(AppMessage::new("err.singBoxConfigInvalid")
                .with("detail", strip_ansi(String::from_utf8_lossy(&output.stderr).trim())));
        }

        let mut cmd = hidden_tokio_command(launch.engine.to_string_lossy().as_ref());
        cmd.current_dir(&data_dir)
            .args(["run", "-c", &path.to_string_lossy()])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        let mut child = cmd.spawn()
            .map_err(|e| AppMessage::new("err.singBoxSpawn").detail(e.to_string()))?;
        if let Some(pid) = child.id() {
            crate::win_sys::attach_child_kill_on_exit(pid);
        }

        if let Some(stdout) = child.stdout.take() {
            let state = Arc::clone(self);
            let app = app.clone();
            tokio::spawn(async move {
                let mut reader = BufReader::new(stdout).lines();
                while let Ok(Some(line)) = reader.next_line().await {
                    state.push_log(Some(&app), "sing-box", "info", AppMessage::raw(line));
                }
            });
        }
        let stderr_error = Arc::new(Mutex::new(None::<String>));
        let last_stderr = Arc::new(Mutex::new(None::<String>));
        if let Some(stderr) = child.stderr.take() {
            let state = Arc::clone(self);
            let app = app.clone();
            let last_error = Arc::clone(&stderr_error);
            let last_any = Arc::clone(&last_stderr);
            tokio::spawn(async move {
                let mut reader = BufReader::new(stderr).lines();
                while let Ok(Some(line)) = reader.next_line().await {
                    let lower = line.to_lowercase();
                    let is_error = lower.contains("error") || lower.contains("fatal");
                    if is_error {
                        *last_error.lock().unwrap() = Some(line.clone());
                    }
                    if !line.trim().is_empty() {
                        *last_any.lock().unwrap() = Some(line.clone());
                    }
                    state.push_log(Some(&app), "sing-box", if is_error { "error" } else { "info" }, AppMessage::raw(line));
                }
            });
        }
        let expected_gen = self.switch_generation.load(Ordering::SeqCst);
        let ready = wait_for_vpn_ready(
            &mut child,
            launch.port,
            &controller,
            &self.shutting_down,
            &self.switch_generation,
            expected_gen,
        )
        .await;
        if let Err(error) = ready {
            let _ = child.kill().await;
            let _ = child.wait().await;
            let detail = stderr_error
                .lock()
                .unwrap()
                .clone()
                .or_else(|| last_stderr.lock().unwrap().clone());
            return Err(match detail {
                Some(detail) => AppMessage::new("err.vpnStartupDetail").with_msg("error", &error).detail(strip_ansi(&detail)),
                None => error,
            });
        }
        if launch.mode == VpnMode::Proxy {
            let address = format!("127.0.0.1:{}", launch.port);
            let lease = SystemProxyLease::install(&address)?;
            *self.proxy_lease.lock().unwrap() = Some(lease);
            self.push_log(Some(app), "vpn", "info", AppMessage::new("log.systemProxySet").with("addr", address));
        }
        *self.sing_box_child.lock().await = Some(child);
        self.traffic_meter.lock().unwrap().attach(controller.clone());
        *self.active_vpn.lock().unwrap() = Some(launch.clone());
        self.monitor_vpn(app, controller);
        Ok(())
    }

    pub async fn switch_mode(
        self: &Arc<Self>,
        app: &AppHandle,
        target: AppMode,
    ) -> Result<RuntimeStatus, AppMessage> {
        let my_gen = self.switch_generation.fetch_add(1, Ordering::SeqCst) + 1;
        let _guard = self.switch_lock.lock().await;
        if self.switch_generation.load(Ordering::SeqCst) != my_gen {
            return Ok(self.snapshot_status());
        }
        self.switch_mode_locked(app, target).await
    }

    pub(crate) async fn switch_mode_locked(
        self: &Arc<Self>,
        app: &AppHandle,
        target: AppMode,
    ) -> Result<RuntimeStatus, AppMessage> {
        if self.shutting_down.load(Ordering::SeqCst) || target == AppMode::Switching {
            return Err(AppMessage::new("err.vpnOperationBusy"));
        }
        if self.test_running.load(Ordering::SeqCst) {
            return Err(AppMessage::new("err.testInProgressSwitch"));
        }
        if self.silent_pause.load(Ordering::SeqCst) {
            return Err(AppMessage::new("err.vpnTemporarilyPaused"));
        }
        let launch = if target == AppMode::Vpn {
            let config = self.config.lock().unwrap().clone();
            match VpnLaunch::prepare(&config) {
                Ok(launch) => Some(launch),
                Err(error) => {
                    *self.last_error.lock().unwrap() = Some(error.clone());
                    self.emit_status(app);
                    return Err(error);
                }
            }
        } else {
            None
        };

        *self.mode.lock().unwrap() = AppMode::Switching;
        *self.last_error.lock().unwrap() = None;
        self.emit_status(app);

        let result: Result<(), AppMessage> = async { match target {
            AppMode::Off => {
                self.push_log(Some(app), "core", "info", AppMessage::new("log.switchingToOff"));
                self.stop_vpn_internal(Some(app)).await;
                self.disable_kill_switch(Some(app));
                *self.active_vpn.lock().unwrap() = None;
                let logs = stop_zapret_service(false).await;
                for l in logs {
                    self.push_log(Some(app), "guard", "info", l);
                }
                *self.mode.lock().unwrap() = AppMode::Off;
                *self.connected_since.lock().unwrap() = None;
                self.push_log(Some(app), "core", "success", AppMessage::new("log.allStopped"));
                Ok(())
            }
            AppMode::Zapret => {
                self.push_log(
                    Some(app),
                    "core",
                    "info",
                    AppMessage::new("log.switchingToZapret"),
                );

                self.stop_vpn_internal(Some(app)).await;
                self.disable_kill_switch(Some(app));
                *self.active_vpn.lock().unwrap() = None;

                let cfg = self.config.lock().unwrap().clone();

                let strategy = match cfg.selected_strategy.clone() {
                    Some(s) => s,
                    None => {
                        let list = list_strategies(&cfg.zapret_dir)?;
                        list.first()
                            .map(|s| s.file_name.clone())
                            .ok_or_else(|| AppMessage::new("err.noStrategiesFound"))?
                    }
                };

                self.push_log(
                    Some(app),
                    "zapret",
                    "info",
                    AppMessage::new("log.installingZapretService")
                        .with("strategy", strategy.clone()),
                );
                match install_and_start_zapret_service(
                    &cfg.zapret_dir,
                    &strategy,
                    cfg.zapret_service_autostart,
                )
                .await
                {
                    Ok(lines) => {
                        for l in lines {
                            self.push_log(Some(app), "zapret", "info", l);
                        }
                        *self.mode.lock().unwrap() = AppMode::Zapret;
                        *self.connected_since.lock().unwrap() = Some(Utc::now().timestamp());
                        self.push_log(
                            Some(app),
                            "core",
                            "success",
                            AppMessage::new("log.zapretActive").with("strategy", strategy),
                        );
                        Ok(())
                    }
                    Err(e) => {
                        *self.mode.lock().unwrap() = AppMode::Off;
                        *self.connected_since.lock().unwrap() = None;
                        *self.last_error.lock().unwrap() = Some(e.clone());
                        self.push_log(Some(app), "zapret", "error", e.clone());
                        Err(e)
                    }
                }
            }
            AppMode::Vpn => {
                self.push_log(Some(app), "core", "info", AppMessage::new("log.switchingToVpn"));
                let guard_logs = stop_zapret_service(false).await;
                for line in guard_logs {
                    self.push_log(Some(app), "guard", "info", line);
                }
                self.stop_vpn_internal(Some(app)).await;
                *self.active_vpn.lock().unwrap() = None;
                self.traffic_meter.lock().unwrap().reset();
                *self.connected_since.lock().unwrap() = None;
                let launch = launch.as_ref().expect("VPN target has a prepared launch");
                let ks_enabled = self.config.lock().unwrap().kill_switch;
                if ks_enabled && launch.mode == VpnMode::Tun {
                    self.enable_kill_switch(Some(app), &launch.engine)?;
                } else {
                    self.disable_kill_switch(Some(app));
                }
                self.start_vpn(app, launch).await?;
                *self.mode.lock().unwrap() = AppMode::Vpn;
                *self.connected_since.lock().unwrap() = Some(Utc::now().timestamp());
                self.push_log(Some(app), "core", "success", AppMessage::new("log.vpnConnected").with("name", launch.profile.name.clone()));
                Ok(())
            }
            AppMode::Switching => Ok(()),
        } }.await;

        if let Err(error) = &result {
            if target == AppMode::Vpn {
                self.stop_vpn_internal(Some(app)).await;
                self.disable_kill_switch(Some(app));
                *self.active_vpn.lock().unwrap() = None;
            }
            self.push_log(Some(app), "core", "error", error.clone());
            *self.mode.lock().unwrap() = AppMode::Off;
            *self.connected_since.lock().unwrap() = None;
            *self.last_error.lock().unwrap() = Some(error.clone());
        } else if matches!(target, AppMode::Off | AppMode::Zapret | AppMode::Vpn) {
            let mut cfg = self.config.lock().unwrap();
            if cfg.last_mode != Some(target) {
                cfg.last_mode = Some(target);
                let _ = save_config(&cfg);
            }
        }
        let st = self.emit_status(app);
        result?;
        Ok(st)
    }

    pub async fn pause_silently(self: &Arc<Self>, app: &AppHandle, stop_zapret_too: bool) -> Result<AppMode, AppMessage> {
        let _guard = self.switch_lock.lock().await;
        if self.shutting_down.load(Ordering::SeqCst) || self.silent_pause.swap(true, Ordering::SeqCst) {
            return Err(AppMessage::new("err.vpnOperationBusy"));
        }
        let current = *self.mode.lock().unwrap();
        let paused = match current {
            AppMode::Vpn => {
                self.emit_status(app);
                self.stop_vpn_internal(None).await;
                AppMode::Vpn
            }
            AppMode::Zapret if stop_zapret_too => {
                let _ = stop_zapret_service(false).await;
                AppMode::Zapret
            }
            _ => AppMode::Off,
        };
        Ok(paused)
    }

    pub async fn resume_silently(self: &Arc<Self>, app: &AppHandle, prev_mode: AppMode) {
        let _guard = self.switch_lock.lock().await;
        let current = *self.mode.lock().unwrap();
        if self.shutting_down.load(Ordering::SeqCst) || current != prev_mode || prev_mode == AppMode::Off {
            self.silent_pause.store(false, Ordering::SeqCst);
            self.emit_status(app);
            return;
        }

        match prev_mode {
            AppMode::Vpn => {
                let launch = self.active_vpn.lock().unwrap().clone();
                let restored = match launch {
                    Some(launch) => self.start_vpn(app, &launch).await,
                    None => Err(AppMessage::new("err.vpnNoServerSelected")),
                };
                if let Err(error) = restored {
                    self.stop_vpn_internal(Some(app)).await;
                    *self.active_vpn.lock().unwrap() = None;
                    *self.mode.lock().unwrap() = AppMode::Off;
                    *self.connected_since.lock().unwrap() = None;
                    *self.last_error.lock().unwrap() = Some(error.clone());
                    self.push_log(Some(app), "vpn", "error", error);
                }
            }
            AppMode::Zapret => {
                let cfg = self.config.lock().unwrap().clone();
                let strategy = cfg.selected_strategy.clone().or_else(|| {
                    list_strategies(&cfg.zapret_dir)
                        .ok()
                        .and_then(|l| l.first().map(|s| s.file_name.clone()))
                });
                if let Some(strategy) = strategy {
                    let _ = install_and_start_zapret_service(
                        &cfg.zapret_dir,
                        &strategy,
                        cfg.zapret_service_autostart,
                    )
                    .await;
                }
            }
            _ => {}
        }

        self.silent_pause.store(false, Ordering::SeqCst);
        self.emit_status(app);
    }

    pub async fn cleanup_on_exit(&self) {
        self.shutting_down.store(true, Ordering::SeqCst);
        self.switch_generation.fetch_add(1, Ordering::SeqCst);
        self.test_cancel.store(true, Ordering::SeqCst);

        let _guard = timeout(Duration::from_secs(4), self.switch_lock.lock()).await.ok();
        if let Ok(mut tg) = timeout(Duration::from_secs(2), self.tg_proxy.lock()).await {
            tg.stop();
        }
        let _ = timeout(Duration::from_secs(4), self.stop_vpn_internal(None)).await;
        let _ = self.restore_proxy();
        self.disable_kill_switch(None);
        *self.active_vpn.lock().unwrap() = None;
    }
}
