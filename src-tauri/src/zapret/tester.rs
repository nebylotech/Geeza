use crate::i18n::AppMessage;
use crate::models::{
    StrategyScore, StrategyTestProgress, StrategyTestType, TargetTestLine,
};
use crate::zapret::options::{
    detect_zapret_binary, ensure_user_lists, list_strategies, read_ipset_status,
};
use crate::zapret::service::{parse_bat_raw_args, split_windows_args, stop_zapret_service};
use chrono::Local;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::time::sleep;

#[derive(Debug, Clone)]
struct StandardTarget {
    name: String,
    url: Option<String>,
    ping_target: String,
}

#[derive(Debug, Clone, serde::Deserialize)]
struct DpiSuiteItem {
    id: String,
    provider: String,
    country: Option<String>,
    host: String,
}

fn load_standard_targets(zapret_dir: &str) -> Vec<StandardTarget> {
    let targets_path = Path::new(zapret_dir).join("utils").join("targets.txt");
    let mut list = Vec::new();
    if let Ok(raw) = fs::read_to_string(&targets_path) {
        for line in raw.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            if let Some((k, v)) = trimmed.split_once('=') {
                let name = k.trim().to_string();
                let val = v.trim().trim_matches('"').to_string();
                if let Some(ping) = val.strip_prefix("PING:") {
                    list.push(StandardTarget {
                        name,
                        url: None,
                        ping_target: ping.trim().to_string(),
                    });
                } else {
                    let host = val
                        .trim_start_matches("https://")
                        .trim_start_matches("http://")
                        .split('/')
                        .next()
                        .unwrap_or("")
                        .to_string();
                    list.push(StandardTarget {
                        name,
                        url: Some(val),
                        ping_target: host,
                    });
                }
            }
        }
    }

    if list.is_empty() {
        for (name, url) in [
            ("DiscordMain", "https://discord.com"),
            ("DiscordGateway", "https://gateway.discord.gg"),
            ("YouTubeWeb", "https://www.youtube.com"),
            ("YouTubeImage", "https://i.ytimg.com"),
            ("GoogleMain", "https://www.google.com"),
            ("CloudflareWeb", "https://www.cloudflare.com"),
        ] {
            let host = url.trim_start_matches("https://").to_string();
            list.push(StandardTarget {
                name: name.to_string(),
                url: Some(url.to_string()),
                ping_target: host,
            });
        }
    }
    list
}

async fn run_curl_standard_check(url: &str, extra_args: &[&str]) -> String {
    let mut args = vec![
        "-q",
        "--noproxy",
        "*",
        "-I",
        "-s",
        "-m",
        "4",
        "--connect-timeout",
        "2",
        "-o",
        "NUL",
        "-w",
        "%{http_code}",
        "--show-error",
    ];
    args.extend_from_slice(extra_args);
    args.push(url);

    let output = crate::win_sys::hidden_tokio_command("curl.exe")
        .args(&args)
        .output()
        .await;
    match output {
        Ok(out) => {
            let stderr = String::from_utf8_lossy(&out.stderr).to_lowercase();
            let code = out.status.code().unwrap_or(-1);

            if stderr.contains("could not resolve host")
                || stderr.contains("certificate")
                || stderr.contains("ssl certificate problem")
                || stderr.contains("self-signed")
            {
                return "SSL".to_string();
            }
            if code == 35
                || stderr.contains("not supported")
                || stderr.contains("unsupported protocol")
                || stderr.contains("schannel")
            {
                return "UNSUP".to_string();
            }
            if code == 0 {
                "OK".to_string()
            } else {
                "ERROR".to_string()
            }
        }
        Err(_) => "ERROR".to_string(),
    }
}

async fn run_ping_host(host: &str) -> String {
    let output = crate::win_sys::hidden_tokio_command("ping.exe")
        .args(["-n", "1", "-w", "1000", host])
        .output()
        .await;
    let Ok(out) = output else {
        return "Timeout".to_string();
    };
    if !out.status.success() {
        return "Timeout".to_string();
    }
    let text = String::from_utf8_lossy(&out.stdout);

    for token in text.split_whitespace() {
        let lower = token.to_lowercase();
        if let Some(rest) = lower
            .strip_prefix("time=")
            .or_else(|| lower.strip_prefix("time<"))
            .or_else(|| lower.strip_prefix("время="))
            .or_else(|| lower.strip_prefix("время<"))
        {
            let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
            if !digits.is_empty() {
                return format!("{digits} ms");
            }
            return "<1 ms".to_string();
        }
    }
    "OK".to_string()
}

async fn run_standard_suite(targets: &[StandardTarget]) -> Vec<TargetTestLine> {
    let mut handles = Vec::new();
    for target in targets.iter().cloned() {
        handles.push(tokio::spawn(async move {
            let (http, tls12, tls13) = if let Some(ref url) = target.url {
                let (h, t12, t13) = tokio::join!(
                    run_curl_standard_check(url, &["--http1.1"]),
                    run_curl_standard_check(url, &["--tlsv1.2", "--tls-max", "1.2"]),
                    run_curl_standard_check(url, &["--tlsv1.3", "--tls-max", "1.3"]),
                );
                (Some(h), Some(t12), Some(t13))
            } else {
                (None, None, None)
            };
            let ping = run_ping_host(&target.ping_target).await;
            TargetTestLine {
                name: target.name,
                http,
                tls12,
                tls13,
                ping,
            }
        }));
    }

    let mut lines = Vec::new();
    for h in handles {
        if let Ok(line) = h.await {
            lines.push(line);
        }
    }
    lines
}

async fn fetch_dpi_suite() -> Vec<DpiSuiteItem> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(6))
        .build();
    let Ok(client) = client else {
        return Vec::new();
    };
    let Ok(resp) = client
        .get("https://hyperion-cs.github.io/dpi-checkers/ru/tcp-16-20/suite.v2.json")
        .send()
        .await
    else {
        return Vec::new();
    };
    resp.json::<Vec<DpiSuiteItem>>().await.unwrap_or_default()
}

async fn run_curl_dpi_check(host: &str, payload_path: &str, extra_args: &[&str]) -> String {
    let data_arg = format!("@{payload_path}");
    let url = format!("https://{host}");
    let mut args = vec![
        "-q",
        "--noproxy",
        "*",
        "--range",
        "0-65535",
        "-m",
        "5",
        "--connect-timeout",
        "3",
        "-w",
        "%{http_code} %{size_upload} %{size_download} %{time_total}",
        "-o",
        "NUL",
        "-X",
        "POST",
        "--data-binary",
        &data_arg,
        "-s",
    ];
    args.extend_from_slice(extra_args);
    args.push(&url);

    let output = crate::win_sys::hidden_tokio_command("curl.exe")
        .args(&args)
        .output()
        .await;
    let Ok(out) = output else {
        return "FAIL".to_string();
    };
    let code = out.status.code().unwrap_or(-1);
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).to_lowercase();

    if code == 35 || stderr.contains("not supported") || stderr.contains("schannel") {
        return "UNSUP".to_string();
    }

    let parts: Vec<&str> = text.split_whitespace().collect();
    if parts.len() == 4 {
        let up: u64 = parts[1].parse().unwrap_or(0);
        let down: u64 = parts[2].parse().unwrap_or(0);
        let time: f64 = parts[3].parse().unwrap_or(0.0);
        if up > 0 && down == 0 && time >= 4.9 && code != 0 {
            return "BLOCKED".to_string();
        }
        if code == 0 {
            return "OK".to_string();
        }
    }
    "FAIL".to_string()
}

async fn run_dpi_suite(targets: &[DpiSuiteItem], payload_path: &str) -> Vec<TargetTestLine> {
    let mut handles = Vec::new();
    for t in targets.iter().cloned() {
        let p = payload_path.to_string();
        handles.push(tokio::spawn(async move {
            let (h, t12, t13) = tokio::join!(
                run_curl_dpi_check(&t.host, &p, &["--http1.1"]),
                run_curl_dpi_check(&t.host, &p, &["--tlsv1.2", "--tls-max", "1.2"]),
                run_curl_dpi_check(&t.host, &p, &["--tlsv1.3", "--tls-max", "1.3"]),
            );
            let label = match &t.country {
                Some(c) if !c.is_empty() => format!("[{c}] {} ({})", t.id, t.provider),
                _ => format!("{} ({})", t.id, t.provider),
            };
            TargetTestLine {
                name: label,
                http: Some(h),
                tls12: Some(t12),
                tls13: Some(t13),
                ping: "n/a".to_string(),
            }
        }));
    }
    let mut lines = Vec::new();
    for h in handles {
        if let Ok(line) = h.await {
            lines.push(line);
        }
    }
    lines
}

fn pick_best_strategy(scores: &[StrategyScore]) -> Option<String> {
    scores
        .iter()
        .filter(|s| !s.failed_to_start)
        .max_by(|a, b| a.ok_count.cmp(&b.ok_count).then(a.ping_ok.cmp(&b.ping_ok)))
        .map(|s| s.file_name.clone())
}

fn save_test_report(
    zapret_dir: &str,
    test_type: StrategyTestType,
    scores: &[StrategyScore],
    best: &Option<String>,
) -> Option<String> {
    let results_dir = Path::new(zapret_dir).join("utils").join("test results");
    let _ = fs::create_dir_all(&results_dir);
    let ts = Local::now().format("%Y-%m-%d_%H-%M-%S");
    let path = results_dir.join(format!("test_results_{ts}.txt"));

    let mut out = String::new();
    out.push_str(&format!(
        "GEEZA Zapret Strategy Test Report ({})\r\nType: {:?}\r\n\r\n",
        Local::now().format("%Y-%m-%d %H:%M:%S"),
        test_type
    ));
    for s in scores {
        out.push_str(&format!("Config: {}\r\n", s.file_name));
        if s.failed_to_start {
            out.push_str("  [FAILED TO START]\r\n");
        } else {
            for d in &s.details {
                out.push_str(&format!(
                    "  {:24} HTTP:{:<7} TLS1.2:{:<7} TLS1.3:{:<7} | Ping: {}\r\n",
                    d.name,
                    d.http.as_deref().unwrap_or("-"),
                    d.tls12.as_deref().unwrap_or("-"),
                    d.tls13.as_deref().unwrap_or("-"),
                    d.ping
                ));
            }
        }
        out.push_str("\r\n");
    }
    out.push_str("=== ANALYTICS ===\r\n");
    for s in scores {
        out.push_str(&format!(
            "{:36} : OK:{:3}, ERR:{:3}, UNSUP:{:3}, BLOCKED:{:3}, PingOK:{:3}, PingFail:{:3}\r\n",
            s.file_name,
            s.ok_count,
            s.err_count,
            s.unsup_count,
            s.blocked_count,
            s.ping_ok,
            s.ping_fail
        ));
    }
    out.push_str(&format!(
        "\r\nBest strategy: {}\r\n",
        best.as_deref().unwrap_or("none")
    ));

    if fs::write(&path, out).is_ok() {
        Some(path.to_string_lossy().to_string())
    } else {
        None
    }
}

async fn wait_for_cancel(cancel: &AtomicBool) {
    while !cancel.load(Ordering::Relaxed) {
        sleep(Duration::from_millis(50)).await;
    }
}

pub async fn run_strategy_tests<F>(
    zapret_dir: String,
    test_type: StrategyTestType,
    selected_files: Vec<String>,
    cancel_flag: Arc<AtomicBool>,
    mut on_progress: F,
) -> Result<StrategyTestProgress, AppMessage>
where
    F: FnMut(StrategyTestProgress),
{
    let (bin_path, _) = detect_zapret_binary(&zapret_dir)
        .ok_or_else(|| AppMessage::new("err.zapretBinaryMissing").with("dir", zapret_dir.clone()))?;
    let bin_dir = Path::new(&zapret_dir).join("bin");
    ensure_user_lists(&zapret_dir);

    let strategies = if selected_files.is_empty() {
        list_strategies(&zapret_dir)?
    } else {
        list_strategies(&zapret_dir)?
            .into_iter()
            .filter(|s| selected_files.contains(&s.file_name))
            .collect()
    };

    if strategies.is_empty() {
        return Err(AppMessage::new("err.noStrategiesSelected"));
    }

    let _ = stop_zapret_service(false).await;

    let standard_targets = if test_type == StrategyTestType::Standard {
        load_standard_targets(&zapret_dir)
    } else {
        Vec::new()
    };

    let mut dpi_targets = Vec::new();
    let mut temp_payload_file: Option<PathBuf> = None;
    let mut ipset_backup_path: Option<PathBuf> = None;
    let ipset_file = Path::new(&zapret_dir).join("lists").join("ipset-all.txt");

    if test_type == StrategyTestType::Dpi {
        on_progress(StrategyTestProgress {
            running: true,
            test_type,
            current_index: 0,
            total_count: strategies.len(),
            current_strategy: None,
            stage: AppMessage::new("stage.loadingDpiSuite"),
            scores: Vec::new(),
            best_strategy: None,
            report_path: None,
            finished: false,
            cancelled: false,
        });
        dpi_targets = fetch_dpi_suite().await;
        if dpi_targets.is_empty() {
            return Err(AppMessage::new("err.dpiSuiteFetchFailed"));
        }

        let orig_status = read_ipset_status(&zapret_dir);
        if orig_status != "any" && ipset_file.exists() {
            let bak = Path::new(&zapret_dir)
                .join("lists")
                .join("ipset-all.test-backup.txt");
            if fs::copy(&ipset_file, &bak).is_ok() {
                ipset_backup_path = Some(bak);
                let _ = fs::write(&ipset_file, "");
            }
        }

        let payload_path = std::env::temp_dir().join("geeza_dpi_payload.bin");
        let payload: Vec<u8> = (0..65536).map(|i| ((i * 73 + 19) % 251) as u8).collect();
        let _ = fs::write(&payload_path, payload);
        temp_payload_file = Some(payload_path);
    }

    let mut scores = Vec::new();
    let total = strategies.len();

    for (idx, strat) in strategies.iter().enumerate() {
        if cancel_flag.load(Ordering::Relaxed) {
            break;
        }

        on_progress(StrategyTestProgress {
            running: true,
            test_type,
            current_index: idx + 1,
            total_count: total,
            current_strategy: Some(strat.file_name.clone()),
            stage: AppMessage::new("stage.testingStrategy")
                .with("name", strat.display_name.clone())
                .with("index", (idx + 1) as u64)
                .with("total", total as u64),
            scores: scores.clone(),
            best_strategy: pick_best_strategy(&scores),
            report_path: None,
            finished: false,
            cancelled: false,
        });

        let raw_args = match parse_bat_raw_args(&zapret_dir, &strat.file_name) {
            Ok(a) => a,
            Err(_) => {
                scores.push(StrategyScore {
                    file_name: strat.file_name.clone(),
                    display_name: strat.display_name.clone(),
                    ok_count: 0,
                    err_count: 0,
                    unsup_count: 0,
                    blocked_count: 0,
                    ping_ok: 0,
                    ping_fail: 0,
                    failed_to_start: true,
                    details: Vec::new(),
                });
                continue;
            }
        };

        let argv = split_windows_args(&raw_args);
        let child_res = crate::win_sys::hidden_command(bin_path.to_string_lossy().as_ref())
            .current_dir(&bin_dir)
            .args(&argv)
            .spawn();

        let mut child = match child_res {
            Ok(c) => c,
            Err(_) => {
                scores.push(StrategyScore {
                    file_name: strat.file_name.clone(),
                    display_name: strat.display_name.clone(),
                    ok_count: 0,
                    err_count: 0,
                    unsup_count: 0,
                    blocked_count: 0,
                    ping_ok: 0,
                    ping_fail: 0,
                    failed_to_start: true,
                    details: Vec::new(),
                });
                continue;
            }
        };

        let cancelled_during_warmup = tokio::select! {
            _ = sleep(Duration::from_millis(700)) => false,
            _ = wait_for_cancel(&cancel_flag) => true,
        };
        if cancelled_during_warmup {
            let _ = child.kill();
            let _ = child.wait();
            let _ = tokio::task::spawn_blocking(|| crate::win_sys::stop_zapret_and_windivert(false)).await;
            break;
        }

        let exited_early = matches!(child.try_wait(), Ok(Some(_)));

        let mut score = StrategyScore {
            file_name: strat.file_name.clone(),
            display_name: strat.display_name.clone(),
            ok_count: 0,
            err_count: 0,
            unsup_count: 0,
            blocked_count: 0,
            ping_ok: 0,
            ping_fail: 0,
            failed_to_start: exited_early,
            details: Vec::new(),
        };

        let mut was_cancelled = false;
        if !exited_early {
            let suite_opt = match test_type {
                StrategyTestType::Standard => {
                    tokio::select! {
                        res = run_standard_suite(&standard_targets) => Some(res),
                        _ = wait_for_cancel(&cancel_flag) => None,
                    }
                }
                StrategyTestType::Dpi => {
                    let p_str = temp_payload_file
                        .as_ref()
                        .map(|p| p.to_string_lossy().to_string())
                        .unwrap_or_default();
                    tokio::select! {
                        res = run_dpi_suite(&dpi_targets, &p_str) => Some(res),
                        _ = wait_for_cancel(&cancel_flag) => None,
                    }
                }
            };

            if let Some(details) = suite_opt {
                for d in &details {
                    for tok in [&d.http, &d.tls12, &d.tls13].into_iter().flatten() {
                        match tok.as_str() {
                            "OK" => score.ok_count += 1,
                            "UNSUP" => score.unsup_count += 1,
                            "BLOCKED" => score.blocked_count += 1,
                            _ => score.err_count += 1,
                        }
                    }
                    if d.ping != "n/a" {
                        if d.ping == "Timeout" {
                            score.ping_fail += 1;
                        } else {
                            score.ping_ok += 1;
                        }
                    }
                }
                score.details = details;
            } else {
                was_cancelled = true;
            }
        }

        let _ = child.kill();
        let _ = child.wait();
        let _ = tokio::task::spawn_blocking(|| crate::win_sys::stop_zapret_and_windivert(false)).await;

        if was_cancelled || cancel_flag.load(Ordering::Relaxed) {
            break;
        }

        sleep(Duration::from_millis(120)).await;
        scores.push(score);
    }

    if let Some(bak) = ipset_backup_path {
        let _ = fs::rename(&bak, &ipset_file);
    }
    if let Some(p) = temp_payload_file {
        let _ = fs::remove_file(p);
    }

    let cancelled = cancel_flag.load(Ordering::Relaxed);
    let best = pick_best_strategy(&scores);
    let report_path = if !scores.is_empty() {
        save_test_report(&zapret_dir, test_type, &scores, &best)
    } else {
        None
    };

    let final_state = StrategyTestProgress {
        running: false,
        test_type,
        current_index: scores.len(),
        total_count: total,
        current_strategy: None,
        stage: if cancelled {
            AppMessage::new("stage.cancelled")
        } else {
            AppMessage::new("stage.completed")
        },
        scores,
        best_strategy: best,
        report_path,
        finished: true,
        cancelled,
    };

    on_progress(final_state.clone());
    Ok(final_state)
}
