use crate::i18n::AppMessage;
use crate::models::ZapretOptions;
use crate::win_sys::{
    ensure_tcp_timestamps_enabled, query_service, run_capture, stop_zapret_and_windivert,
    write_installed_zapret_strategy,
};
use crate::zapret::options::{detect_zapret_binary, ensure_user_lists, read_options};
use std::fs;
use std::path::Path;
use std::time::Duration;
use tokio::time::sleep;
struct ExpandedVars {
    game_filter: String,
    game_filter_tcp: String,
    game_filter_udp: String,
    youtube_ws_options: String,
    youtube_ws_profile: String,
}

fn build_expanded_vars(zapret_dir: &str, opts: &ZapretOptions) -> ExpandedVars {
    let (gf, gf_tcp, gf_udp) = match opts.game_filter_mode.as_str() {
        "all" => (
            opts.game_filter_tcp.clone(),
            opts.game_filter_tcp.clone(),
            opts.game_filter_udp.clone(),
        ),
        "tcp" => (
            opts.game_filter_tcp.clone(),
            opts.game_filter_tcp.clone(),
            "12".to_string(),
        ),
        "udp" => (
            opts.game_filter_udp.clone(),
            "12".to_string(),
            opts.game_filter_udp.clone(),
        ),
        _ => ("12".to_string(), "12".to_string(), "12".to_string()),
    };

    let (yt_actions, yt_extra) = match opts.youtube_ws_mode.as_str() {
        "ws-fake" => (
            Some("--lua-desync=fake:blob=gz:tcp_seq=-10000:tcp_ack=-66000:ip_id=zero:repeats=5 --lua-desync=multidisorder:pos=1,midsld:ip_id=zero"),
            Some("--blob=gz:0x00000000"),
        ),
        "ws-disorder" => (
            Some("--lua-desync=multidisorder:pos=1,midsld-1:ip_id=zero"),
            None,
        ),
        "ws-disorder2" => (
            Some("--lua-desync=multidisorder:pos=1,sld+2,midsld+2,endhost-3:ip_id=zero"),
            None,
        ),
        _ => (None, None),
    };

    let lua_dir = Path::new(zapret_dir).join("lua");
    let has_ws_lua = lua_dir.join("wssize-compensate.lua").is_file()
        && lua_dir.join("wssize-retry.lua").is_file();

    let (youtube_ws_options, youtube_ws_profile) = if let Some(actions) = yt_actions.filter(|_| has_ws_lua) {
        let mut opt_str = r#"--wf-tcp-empty=1 --ipcache-hostname=1 --lua-init=@"..\lua\wssize-compensate.lua" --lua-init=@"..\lua\wssize-retry.lua""#.to_string();
        if let Some(extra) = yt_extra {
            opt_str.push(' ');
            opt_str.push_str(extra);
        }
        let prof_str = format!(
            "--name=GooglevideoWS --filter-tcp=443 --hostlist-domains=googlevideo.com --payload=all --in-range=-s1 --lua-desync=wssize_first_retry --lua-desync=wssize_compensate --in-range=x --lua-desync=wssize:wsize=1:scale=1 --payload=tls_client_hello {actions} --new"
        );
        (opt_str, prof_str)
    } else {
        (String::new(), String::new())
    };

    ExpandedVars {
        game_filter: gf,
        game_filter_tcp: gf_tcp,
        game_filter_udp: gf_udp,
        youtube_ws_options,
        youtube_ws_profile,
    }
}

pub fn parse_bat_raw_args(zapret_dir: &str, bat_file_name: &str) -> Result<String, AppMessage> {
    let bat_path = Path::new(zapret_dir).join(bat_file_name);
    let content = fs::read_to_string(&bat_path).map_err(|e| {
        AppMessage::new("err.strategyRead")
            .with("path", bat_path.display().to_string())
            .detail(e.to_string())
    })?;

    let opts = read_options(zapret_dir);
    let vars = build_expanded_vars(zapret_dir, &opts);

    let mut capture = 0u8;
    let mut parts: Vec<String> = Vec::new();

    for raw_line in content.lines() {
        let mut line = raw_line.trim().to_string();
        if line.is_empty() {
            continue;
        }

        if capture == 0 {
            let lower = line.to_lowercase();
            if lower.starts_with("start ") {
                let marker = if let Some(idx) = lower.find("winws2.exe\"") {
                    Some(idx + "winws2.exe\"".len())
                } else if let Some(idx) = lower.find("winws.exe\"") {
                    Some(idx + "winws.exe\"".len())
                } else if let Some(idx) = lower.find("winws2.exe") {
                    Some(idx + "winws2.exe".len())
                } else if let Some(idx) = lower.find("winws.exe") {
                    Some(idx + "winws.exe".len())
                } else {
                    None
                };
                if let Some(pos) = marker {
                    line = line[pos..].trim().to_string();
                    capture = 1;
                }
            }
        }

        if capture == 1 {
            if line.ends_with('^') {
                line.pop();
            } else {
                capture = 2;
            }
            let expanded = line
                .trim()
                .replace("%BIN%", r".\")
                .replace("%LISTS%", r"..\lists\")
                .replace("%LUA%", r"..\lua\")
                .replace("%GameFilterTCP%", &vars.game_filter_tcp)
                .replace("%GameFilterUDP%", &vars.game_filter_udp)
                .replace("%GameFilter%", &vars.game_filter)
                .replace("%YoutubeWSOptions%", &vars.youtube_ws_options)
                .replace("%YoutubeWSProfile%", &vars.youtube_ws_profile);

            let cleaned = expanded.trim();
            if !cleaned.is_empty() {
                parts.push(cleaned.to_string());
            }
        }
    }

    if capture != 2 || parts.is_empty() {
        return Err(AppMessage::new("err.strategyParse").with("file", bat_file_name.to_string()));
    }

    Ok(parts.join(" "))
}

pub fn split_windows_args(cmd: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let mut chars = cmd.chars().peekable();

    while let Some(c) = chars.next() {
        match c {
            '"' => {
                in_quotes = !in_quotes;
            }
            c if c.is_whitespace() && !in_quotes => {
                if !current.is_empty() {
                    args.push(std::mem::take(&mut current));
                }
            }
            _ => current.push(c),
        }
    }
    if !current.is_empty() {
        args.push(current);
    }
    args
}

pub async fn install_and_start_zapret_service(
    zapret_dir: &str,
    strategy_file: &str,
    autostart: bool,
) -> Result<Vec<AppMessage>, AppMessage> {
    let mut log_lines: Vec<AppMessage> = Vec::new();

    let (bin_path, bin_name) = detect_zapret_binary(zapret_dir)
        .ok_or_else(|| AppMessage::new("err.zapretBinaryNotFound").with("dir", zapret_dir.to_string()))?;

    ensure_user_lists(zapret_dir);

    match ensure_tcp_timestamps_enabled() {
        Ok(true) => log_lines.push(AppMessage::new("log.tcpTimestampsEnabled")),
        Ok(false) => {}
        Err(e) => log_lines.push(AppMessage::new("log.tcpTimestampsWarning").with_msg("error", &e)),
    }

    let raw_args = parse_bat_raw_args(zapret_dir, strategy_file)?;

    let full_bin_path = format!("\"{}\" --chdir {}", bin_path.display(), raw_args);

    let start_mode = if autostart { "auto" } else { "demand" };
    let existing = query_service("zapret");
    let mut configured = false;

    if existing.exists {
        let stop_logs = stop_zapret_service(false).await;
        log_lines.extend(stop_logs);

        let (cfg_code, cfg_out) = run_capture(
            "sc.exe",
            &[
                "config",
                "zapret",
                "binPath=",
                &full_bin_path,
                "DisplayName=",
                "zapret",
                "start=",
                start_mode,
            ],
        );
        log_lines.push(
            AppMessage::new("log.scConfigZapret")
                .with("bin", bin_name.clone())
                .with("startMode", start_mode)
                .with("code", cfg_code),
        );
        if cfg_code == 0 {
            configured = true;
        } else {
            log_lines.push(AppMessage::new("log.scConfigFallback").with("output", cfg_out));
            let del_logs = stop_zapret_service(true).await;
            log_lines.extend(del_logs);
        }
    }

    if !configured {

        for _ in 0..30 {
            if !query_service("zapret").exists {
                break;
            }
            sleep(Duration::from_millis(100)).await;
        }
        let (create_code, create_out) = run_capture(
            "sc.exe",
            &[
                "create",
                "zapret",
                "binPath=",
                &full_bin_path,
                "DisplayName=",
                "zapret",
                "start=",
                start_mode,
            ],
        );
        log_lines.push(
            AppMessage::new("log.scCreateZapret")
                .with("bin", bin_name)
                .with("startMode", start_mode)
                .with("code", create_code),
        );
        if create_code != 0 {
            return Err(AppMessage::new("err.serviceCreateFailed").with("output", create_out));
        }

        let _ = run_capture(
            "sc.exe",
            &["description", "zapret", "Zapret DPI bypass software"],
        );
    }

    let stem = Path::new(strategy_file)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(strategy_file);
    if let Err(e) = write_installed_zapret_strategy(stem) {
        log_lines.push(
            AppMessage::new("log.installedStrategyRegistryFailed").with_msg("error", &e),
        );
    }

    let (start_code, start_out) = run_capture("sc.exe", &["start", "zapret"]);
    log_lines.push(AppMessage::new("log.scStartZapret").with("code", start_code));
    if start_code != 0 {
        return Err(AppMessage::new("err.serviceStartFailed").with("output", start_out));
    }

    for _ in 0..60 {
        let info = query_service("zapret");
        if info.state == "RUNNING" {
            log_lines.push(AppMessage::new("log.zapretServiceStarted").with("strategy", stem));
            return Ok(log_lines);
        }
        if info.state == "STOPPED" {
            return Err(
                AppMessage::new("err.serviceStoppedImmediately")
                    .with("strategy", strategy_file.to_string()),
            );
        }
        sleep(Duration::from_millis(100)).await;
    }

    Err(AppMessage::new("err.serviceStoppedImmediately")
        .with("strategy", strategy_file.to_string()))
}

pub async fn stop_zapret_service(delete_service: bool) -> Vec<AppMessage> {
    let logs = tokio::task::spawn_blocking(move || stop_zapret_and_windivert(delete_service))
        .await
        .unwrap_or_default();
    for _ in 0..60 {
        let z = query_service("zapret");
        let wd = query_service("WinDivert");
        let wd14 = query_service("WinDivert14");
        let winws_alive = !crate::win_sys::list_matching_processes(&["winws2.exe", "winws.exe"]).is_empty();
        let z_ok = if delete_service {
            !z.exists
        } else {
            !z.exists || z.state == "STOPPED"
        };
        let wd_ok = (!wd.exists || wd.state == "STOPPED") && (!wd14.exists || wd14.state == "STOPPED");
        if z_ok && wd_ok && !winws_alive {
            break;
        }
        sleep(Duration::from_millis(100)).await;
    }
    logs
}
