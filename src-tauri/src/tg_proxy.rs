// Control of the external tg-ws-proxy-rs executable (valnesfjord/tg-ws-proxy-rs).
// All proxy settings are passed as CLI arguments; the binary handles the MTProto/WS relay itself.

use crate::i18n::AppMessage;
use crate::models::{AppConfig, TgProxyOptions};
use crate::orchestrator::AppState;
use crate::storage::{log_file_path, resolve_tg_proxy_path, save_config};
use crate::win_sys::hidden_command;
use serde::Serialize;
use std::process::{Child, Stdio};
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, State};
use uuid::Uuid;

pub const DEFAULT_PORT: u16 = 1443;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TgProxyStatus {
    pub running: bool,
    pub port: u16,
    pub secret: String,
    pub link: String,
    pub installed: bool,
    pub version: Option<String>,
}

pub fn generate_secret() -> String {
    let bytes = *Uuid::new_v4().as_bytes();
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn decode_secret_hex(secret: &str) -> Option<[u8; 16]> {
    let clean = secret.trim().to_lowercase();
    let hex = clean
        .strip_prefix("dd")
        .or_else(|| clean.strip_prefix("ee"))
        .unwrap_or(&clean);
    if hex.len() < 32 {
        return None;
    }
    let mut out = [0u8; 16];
    for i in 0..16 {
        out[i] = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(out)
}

pub fn build_tg_link(port: u16, secret: &str, host: &str) -> String {
    let server = if host == "0.0.0.0" || host.is_empty() {
        "127.0.0.1"
    } else {
        host
    };
    format!("tg://proxy?server={server}&port={port}&secret={secret}")
}

fn split_cli_args(line: &str) -> Result<Vec<String>, AppMessage> {
    let mut args = Vec::new();
    let mut cur = String::new();
    let mut quote: Option<char> = None;
    let mut escape = false;
    let mut has_token = false;

    for ch in line.chars() {
        if escape {
            cur.push(ch);
            escape = false;
            has_token = true;
            continue;
        }
        if ch == '\\' && quote != Some('\'') {
            escape = true;
            has_token = true;
            continue;
        }
        match quote {
            Some(q) if ch == q => quote = None,
            Some(_) => cur.push(ch),
            None => match ch {
                '\'' | '"' => {
                    quote = Some(ch);
                    has_token = true;
                }
                c if c.is_whitespace() => {
                    if has_token {
                        args.push(std::mem::take(&mut cur));
                        has_token = false;
                    }
                }
                c => {
                    cur.push(c);
                    has_token = true;
                }
            },
        }
    }
    if escape {
        cur.push('\\');
        has_token = true;
    }
    if quote.is_some() {
        return Err(AppMessage::new("err.tgProxyInvalidArgs"));
    }
    if has_token {
        args.push(cur);
    }
    Ok(args)
}

fn normalize_options(opts: &TgProxyOptions) -> Result<TgProxyOptions, AppMessage> {
    let mut out = opts.clone();
    out.port = if out.port == 0 { DEFAULT_PORT } else { out.port };
    out.secret = out.secret.trim().to_string();
    if out.secret.is_empty() {
        out.secret = generate_secret();
    } else if out.secret.chars().any(|c| c.is_whitespace()) || decode_secret_hex(&out.secret).is_none() {
        return Err(AppMessage::new("err.tgProxyInvalidSecret"));
    }
    out.host = out.host.trim().to_string();
    if out.host.is_empty() {
        out.host = "127.0.0.1".to_string();
    }
    out.link_ip = out.link_ip.trim().to_string();
    out.cf_domain = out.cf_domain.trim().to_string();
    out.cf_worker_domain = out.cf_worker_domain.trim().to_string();
    out.pinned_upstream = out.pinned_upstream.trim().to_string();
    out.extra_args = out.extra_args.trim().to_string();
    if out.socks_port == 0 {
        out.socks_port = 1080;
    }
    if out.pool_size == 0 {
        out.pool_size = 4;
    }
    Ok(out)
}

fn build_args(opts: &TgProxyOptions) -> Result<Vec<String>, AppMessage> {
    let mut args = vec![
        "--host".into(),
        opts.host.clone(),
        "--port".into(),
        opts.port.to_string(),
        "--secret".into(),
        opts.secret.clone(),
        "--log-file".into(),
        log_file_path().with_file_name("tg-ws-proxy.log").to_string_lossy().into_owned(),
    ];

    if !opts.link_ip.is_empty() {
        args.push("--link-ip".into());
        args.push(opts.link_ip.clone());
    }
    if !opts.cf_domain.is_empty() {
        args.push("--cf-domain".into());
        args.push(opts.cf_domain.clone());
    }
    if !opts.cf_worker_domain.is_empty() {
        args.push("--cf-worker-domain".into());
        args.push(opts.cf_worker_domain.clone());
    }
    if opts.default_domains {
        args.push("--default-domains".into());
    }
    if opts.socks_enabled {
        args.push("--socks-enabled".into());
        args.push("--socks-host".into());
        args.push("127.0.0.1".into());
        args.push("--socks-port".into());
        args.push(opts.socks_port.to_string());
    }
    if opts.pool_size != 4 {
        args.push("--pool-size".into());
        args.push(opts.pool_size.to_string());
    }
    if !opts.pinned_upstream.is_empty() {
        args.push("--pinned-upstream".into());
        args.push(opts.pinned_upstream.clone());
    }
    args.extend(split_cli_args(&opts.extra_args)?);
    Ok(args)
}

pub fn read_tg_proxy_version(exe: &std::path::Path) -> Option<String> {
    if !exe.is_file() {
        return None;
    }
    let out = hidden_command(&exe.to_string_lossy())
        .arg("--version")
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    text.split_whitespace()
        .find(|s| s.chars().next().is_some_and(|c| c.is_ascii_digit()))
        .map(|s| s.trim_end_matches(',').to_string())
}

fn read_link_from_binary(exe: &std::path::Path, args: &[String], opts: &TgProxyOptions) -> String {
    let fallback = build_tg_link(opts.port, &opts.secret, &opts.link_ip);
    let out = match hidden_command(&exe.to_string_lossy())
        .arg("--print-links")
        .args(args)
        .output()
    {
        Ok(out) if out.status.success() => out,
        _ => return fallback,
    };
    let text = String::from_utf8_lossy(&out.stdout);
    text.lines()
        .filter_map(|line| line.split('\t').last())
        .find(|field| field.starts_with("tg://proxy?"))
        .map(|s| s.trim().to_string())
        .unwrap_or(fallback)
}

fn read_last_log_lines() -> String {
    std::fs::read_to_string(log_file_path().with_file_name("tg-ws-proxy.log"))
        .unwrap_or_default()
        .lines()
        .rev()
        .take(4)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect::<Vec<_>>()
        .join(" | ")
}

pub struct TgProxyManager {
    child: Option<Child>,
    status: TgProxyStatus,
}

impl TgProxyManager {
    pub fn new() -> Self {
        let exe = resolve_tg_proxy_path();
        Self {
            child: None,
            status: TgProxyStatus {
                running: false,
                port: DEFAULT_PORT,
                secret: String::new(),
                link: String::new(),
                installed: exe.is_file(),
                version: read_tg_proxy_version(&exe),
            },
        }
    }

    pub fn is_running(&mut self) -> bool {
        let alive = match self.child.as_mut() {
            Some(child) => match child.try_wait() {
                Ok(None) => true,
                _ => false,
            },
            None => false,
        };
        if !alive {
            self.child = None;
            self.status.running = false;
        }
        alive
    }

    pub fn status(&mut self, opts: &TgProxyOptions) -> TgProxyStatus {
        let self_running = self.is_running();
        let exe = resolve_tg_proxy_path();
        self.status.installed = exe.is_file();
        self.status.version = read_tg_proxy_version(&exe);
        self.status.running = self_running;
        self.status.port = opts.port;
        self.status.secret = opts.secret.clone();
        if self_running {
            if self.status.port != opts.port || self.status.secret != opts.secret {
                self.status.link =
                    read_link_from_binary(&exe, &build_args(opts).unwrap_or_default(), opts);
            }
        } else {
            self.status.link = build_tg_link(opts.port, &opts.secret, &opts.link_ip);
        }
        self.status.clone()
    }

    pub async fn start(&mut self, opts: &TgProxyOptions) -> Result<TgProxyStatus, AppMessage> {
        self.stop();

        let exe = resolve_tg_proxy_path();
        if !exe.is_file() {
            return Err(AppMessage::new("err.tgProxyNotInstalled"));
        }
        let opts = normalize_options(opts)?;
        let args = build_args(&opts)?;
        let link = read_link_from_binary(&exe, &args, &opts);

        let child = hidden_command(&exe.to_string_lossy())
            .args(&args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| {
                AppMessage::new("err.tgProxyStartFailed").detail(e.to_string())
            })?;

        tokio::time::sleep(Duration::from_millis(350)).await;
        let mut child = child;
        if let Ok(Some(exit)) = child.try_wait() {
            let detail = read_last_log_lines();
            return Err(AppMessage::new("err.tgProxyStartFailed")
                .with("code", exit.code().unwrap_or(-1) as i64)
                .detail(detail));
        }

        self.child = Some(child);
        self.status = TgProxyStatus {
            running: true,
            port: opts.port,
            secret: opts.secret.clone(),
            link,
            installed: true,
            version: read_tg_proxy_version(&exe),
        };
        Ok(self.status.clone())
    }

    pub fn stop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        self.status.running = false;
    }
}

pub fn ensure_options(config: &mut AppConfig) -> (TgProxyOptions, bool) {
    let mut changed = false;
    if config.tg_proxy_options.secret.trim().is_empty()
        || decode_secret_hex(&config.tg_proxy_options.secret).is_none()
    {
        config.tg_proxy_options.secret = if decode_secret_hex(&config.tg_proxy_secret).is_some() {
            config.tg_proxy_secret.clone()
        } else {
            generate_secret()
        };
        changed = true;
    }
    if config.tg_proxy_options.port == 0 {
        config.tg_proxy_options.port = DEFAULT_PORT;
        changed = true;
    }
    config.tg_proxy_secret = config.tg_proxy_options.secret.clone();
    config.tg_proxy_port = config.tg_proxy_options.port;
    (config.tg_proxy_options.clone(), changed)
}

#[tauri::command]
pub async fn get_tg_proxy_status(
    state: State<'_, Arc<AppState>>,
) -> Result<TgProxyStatus, AppMessage> {
    let (opts, _changed) = {
        let mut cfg = state.config.lock().unwrap();
        let res = ensure_options(&mut cfg);
        if res.1 {
            let _ = save_config(&cfg);
        }
        res
    };
    Ok(state.tg_proxy.lock().await.status(&opts))
}

#[tauri::command]
pub async fn get_tg_proxy_options(
    state: State<'_, Arc<AppState>>,
) -> Result<TgProxyOptions, AppMessage> {
    let (opts, _changed) = {
        let mut cfg = state.config.lock().unwrap();
        let res = ensure_options(&mut cfg);
        if res.1 {
            let _ = save_config(&cfg);
        }
        res
    };
    Ok(opts)
}

#[tauri::command]
pub async fn save_tg_proxy_options(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    options: TgProxyOptions,
) -> Result<TgProxyStatus, AppMessage> {
    let opts = normalize_options(&options)?;
    let was_running = {
        let mut cfg = state.config.lock().unwrap();
        let was = cfg.tg_proxy_enabled;
        cfg.tg_proxy_options = opts.clone();
        cfg.tg_proxy_secret = opts.secret.clone();
        cfg.tg_proxy_port = opts.port;
        save_config(&cfg)?;
        was
    };

    let status = {
        let mut mgr = state.tg_proxy.lock().await;
        if was_running {
            let result = mgr.start(&opts).await;
            if let Err(ref e) = result {
                state.push_log(Some(&app), "tg-proxy", "error", e.clone());
            }
            result
        } else {
            Ok(mgr.status(&opts))
        }
    };
    state.emit_status(&app);
    status
}

#[tauri::command]
pub async fn regenerate_tg_proxy_secret(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
) -> Result<TgProxyStatus, AppMessage> {
    let (opts, was_running) = {
        let mut cfg = state.config.lock().unwrap();
        let was = cfg.tg_proxy_enabled;
        cfg.tg_proxy_options.secret = generate_secret();
        cfg.tg_proxy_secret = cfg.tg_proxy_options.secret.clone();
        save_config(&cfg)?;
        (cfg.tg_proxy_options.clone(), was)
    };
    let status = {
        let mut mgr = state.tg_proxy.lock().await;
        if was_running {
            mgr.start(&opts).await
        } else {
            Ok(mgr.status(&opts))
        }
    };
    state.emit_status(&app);
    status
}

#[tauri::command]
pub async fn set_tg_proxy_enabled(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    enabled: bool,
) -> Result<TgProxyStatus, AppMessage> {
    let opts = {
        let mut cfg = state.config.lock().unwrap();
        let (opts, changed) = ensure_options(&mut cfg);
        cfg.tg_proxy_enabled = enabled;
        if changed {
            let _ = save_config(&cfg);
        }
        opts
    };

    let status = if enabled {
        let result = state.tg_proxy.lock().await.start(&opts).await;
        match &result {
            Ok(st) => state.push_log(
                Some(&app),
                "tg-proxy",
                "success",
                AppMessage::new("log.tgProxyStarted").with("port", st.port as u64),
            ),
            Err(e) => state.push_log(Some(&app), "tg-proxy", "error", e.clone()),
        }
        result
    } else {
        let mut mgr = state.tg_proxy.lock().await;
        mgr.stop();
        state.push_log(Some(&app), "tg-proxy", "info", AppMessage::new("log.tgProxyStopped"));
        Ok(mgr.status(&opts))
    };
    state.emit_status(&app);
    status
}

#[tauri::command]
pub async fn open_tg_proxy_link(
    state: State<'_, Arc<AppState>>,
) -> Result<(), AppMessage> {
    let (opts, _changed) = {
        let mut cfg = state.config.lock().unwrap();
        let res = ensure_options(&mut cfg);
        if res.1 {
            let _ = save_config(&cfg);
        }
        res
    };
    let link = {
        let mut mgr = state.tg_proxy.lock().await;
        if mgr.is_running() {
            mgr.status(&opts).link
        } else {
            build_tg_link(opts.port, &opts.secret, &opts.link_ip)
        }
    };
    #[cfg(windows)]
    {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::UI::Shell::ShellExecuteW;
        use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

        let verb: Vec<u16> = OsStr::new("open").encode_wide().chain(Some(0)).collect();
        let target: Vec<u16> = OsStr::new(&link).encode_wide().chain(Some(0)).collect();
        let res = unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                verb.as_ptr(),
                target.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                SW_SHOWNORMAL,
            )
        };
        if (res as isize) <= 32 {
            return Err(AppMessage::new("err.tgProxyOpenLink"));
        }
    }
    #[cfg(not(windows))]
    {
        let _ = link;
    }
    Ok(())
}
