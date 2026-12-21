use crate::i18n::AppMessage;
use crate::models::{ZapretOptions, ZapretStrategyInfo};
use crate::win_sys::read_installed_zapret_strategy;
use std::fs;
use std::path::{Path, PathBuf};
pub fn detect_zapret_binary(zapret_dir: &str) -> Option<(PathBuf, String)> {
    let bin_dir = Path::new(zapret_dir).join("bin");
    let winws2 = bin_dir.join("winws2.exe");
    if winws2.is_file() {
        return Some((winws2, "winws2.exe".to_string()));
    }
    let winws = bin_dir.join("winws.exe");
    if winws.is_file() {
        return Some((winws, "winws.exe".to_string()));
    }
    None
}

fn natural_sort_key(s: &str) -> Vec<(u8, String, u64)> {
    let mut parts = Vec::new();
    let lower = s.to_lowercase();
    let mut chars = lower.chars().peekable();
    while let Some(&c) = chars.peek() {
        if c.is_ascii_digit() {
            let mut num_str = String::new();
            while let Some(&d) = chars.peek() {
                if d.is_ascii_digit() {
                    num_str.push(d);
                    chars.next();
                } else {
                    break;
                }
            }
            let num = num_str.parse::<u64>().unwrap_or(0);
            parts.push((1, String::new(), num));
        } else {
            let mut txt = String::new();
            while let Some(&ch) = chars.peek() {
                if !ch.is_ascii_digit() {
                    txt.push(ch);
                    chars.next();
                } else {
                    break;
                }
            }
            parts.push((0, txt, 0));
        }
    }
    parts
}

pub fn list_strategies(zapret_dir: &str) -> Result<Vec<ZapretStrategyInfo>, AppMessage> {
    let root = Path::new(zapret_dir);
    if !root.is_dir() {
        return Err(
            AppMessage::new("err.zapretFolderNotFound").with("dir", root.display().to_string()),
        );
    }
    let installed_stem = read_installed_zapret_strategy();
    let mut files = Vec::new();

    let entries = fs::read_dir(root)
        .map_err(|e| AppMessage::new("err.zapretReadFolder").detail(e.to_string()))?;
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        let lower = name.to_lowercase();
        if !lower.ends_with(".bat") || lower.starts_with("service") {
            continue;
        }
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or(name)
            .to_string();
        let is_installed = installed_stem
            .as_deref()
            .map(|inst| inst.eq_ignore_ascii_case(&stem))
            .unwrap_or(false);
        files.push(ZapretStrategyInfo {
            file_name: name.to_string(),
            display_name: stem,
            is_installed_service: is_installed,
        });
    }

    files.sort_by(|a, b| natural_sort_key(&a.file_name).cmp(&natural_sort_key(&b.file_name)));
    Ok(files)
}

pub fn ensure_user_lists(zapret_dir: &str) {
    let lists_dir = Path::new(zapret_dir).join("lists");
    let _ = fs::create_dir_all(&lists_dir);

    let ipset_ex = lists_dir.join("ipset-exclude-user.txt");
    if !ipset_ex.exists() {
        let _ = fs::write(ipset_ex, "203.0.113.113/32\r\n");
    }
    let gen_user = lists_dir.join("list-general-user.txt");
    if !gen_user.exists() {
        let _ = fs::write(
            gen_user,
            "# Never leave this file empty\r\ndomain.example.abc\r\n",
        );
    }
    let ex_user = lists_dir.join("list-exclude-user.txt");
    if !ex_user.exists() {
        let _ = fs::write(ex_user, "domain.example.abc\r\n");
    }
}

pub fn read_ipset_status(zapret_dir: &str) -> String {
    let file = Path::new(zapret_dir).join("lists").join("ipset-all.txt");
    let Ok(raw) = fs::read_to_string(&file) else {
        return "none".to_string();
    };
    if raw.trim().is_empty() {
        return "any".to_string();
    }
    if raw.contains("203.0.113.113/32") && raw.lines().filter(|l| !l.trim().is_empty()).count() <= 2 {
        return "none".to_string();
    }
    "loaded".to_string()
}

pub fn read_ipset_entry_count(zapret_dir: &str) -> usize {
    let file = Path::new(zapret_dir).join("lists").join("ipset-all.txt");
    let Ok(raw) = fs::read_to_string(&file) else {
        return 0;
    };
    raw.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#') && *line != "203.0.113.113/32")
        .count()
}

fn is_valid_ip_or_cidr(line: &str) -> bool {
    let (addr_part, prefix_part) = match line.split_once('/') {
        Some((a, p)) => (a, Some(p)),
        None => (line, None),
    };
    if let Ok(ip) = addr_part.parse::<std::net::IpAddr>() {
        if let Some(p) = prefix_part {
            let max = if ip.is_ipv4() { 32 } else { 128 };
            return p.parse::<u8>().is_ok_and(|n| n <= max);
        }
        return true;
    }
    false
}

const IPSET_REMOTE_URL: &str =
    "https://raw.githubusercontent.com/Flowseal/zapret-discord-youtube/refs/heads/main/.service/ipset-service.txt";

pub async fn update_ipset_from_remote(zapret_dir: &str) -> Result<usize, AppMessage> {
    static CLIENT: std::sync::OnceLock<reqwest::Client> = std::sync::OnceLock::new();
    let client = match CLIENT.get() {
        Some(c) => c,
        None => {
            let built = reqwest::Client::builder()
                .user_agent("GEEZA-Client/0.1")
                .build()
                .map_err(|e| AppMessage::new("err.httpClient").detail(e.to_string()))?;
            CLIENT.get_or_init(|| built)
        }
    };

    let resp = client
        .get(IPSET_REMOTE_URL)
        .timeout(std::time::Duration::from_secs(30))
        .send()
        .await
        .map_err(|e| AppMessage::new("err.ipsetDownload").detail(e.to_string()))?;
    if !resp.status().is_success() {
        return Err(
            AppMessage::new("err.ipsetDownload").detail(format!("HTTP {}", resp.status().as_u16()))
        );
    }
    let text = resp
        .text()
        .await
        .map_err(|e| AppMessage::new("err.ipsetDownload").detail(e.to_string()))?;

    let mut clean_lines = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if is_valid_ip_or_cidr(trimmed) {
            clean_lines.push(trimmed);
        }
    }

    if clean_lines.len() < 10 {
        return Err(AppMessage::new("err.ipsetInvalid"));
    }

    let lists_dir = Path::new(zapret_dir).join("lists");
    fs::create_dir_all(&lists_dir)
        .map_err(|e| AppMessage::new("err.ipsetWrite").detail(e.to_string()))?;

    let list_file = lists_dir.join("ipset-all.txt");
    let backup_file = lists_dir.join("ipset-all.txt.backup");
    let tmp_file = lists_dir.join(format!("ipset-all.{}.tmp", uuid::Uuid::new_v4()));

    let mut payload = clean_lines.join("\r\n");
    payload.push_str("\r\n");

    fs::write(&tmp_file, payload.as_bytes())
        .map_err(|e| AppMessage::new("err.ipsetWrite").detail(e.to_string()))?;
    if let Err(e) = fs::rename(&tmp_file, &list_file) {
        let _ = fs::remove_file(&tmp_file);
        return Err(AppMessage::new("err.ipsetWrite").detail(e.to_string()));
    }
    let _ = fs::remove_file(&backup_file);

    Ok(clean_lines.len())
}

pub fn read_options(zapret_dir: &str) -> ZapretOptions {
    let utils_dir = Path::new(zapret_dir).join("utils");

    let mut game_filter_mode = "disabled".to_string();
    let mut game_filter_tcp = "1024-65535".to_string();
    let mut game_filter_udp = "1024-65535".to_string();

    let gf_path = utils_dir.join("game_filter.enabled");
    if let Ok(raw) = fs::read_to_string(&gf_path) {
        for line in raw.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Some((k, v)) = trimmed.split_once('=') {
                let key = k.trim().to_lowercase();
                let val = v.trim().to_string();
                match key.as_str() {
                    "mode" => game_filter_mode = val.to_lowercase(),
                    "tcp" if !val.is_empty() => game_filter_tcp = val,
                    "udp" if !val.is_empty() => game_filter_udp = val,
                    _ => {}
                }
            } else {
                match trimmed.to_lowercase().as_str() {
                    "all" => game_filter_mode = "all".to_string(),
                    "tcp" => game_filter_mode = "tcp".to_string(),
                    "udp" => game_filter_mode = "udp".to_string(),
                    _ => {}
                }
            }
        }
    }
    if !matches!(game_filter_mode.as_str(), "disabled" | "all" | "tcp" | "udp") {
        game_filter_mode = "disabled".to_string();
    }

    let mut youtube_ws_mode = "disabled".to_string();
    let yt_path = utils_dir.join("youtube_ws.enabled");
    if let Ok(raw) = fs::read_to_string(&yt_path) {
        for line in raw.lines() {
            if let Some((k, v)) = line.trim().split_once('=') {
                if k.trim().eq_ignore_ascii_case("mode") {
                    youtube_ws_mode = v.trim().to_lowercase();
                }
            }
        }
    }
    if !matches!(
        youtube_ws_mode.as_str(),
        "disabled" | "ws-disorder" | "ws-disorder2" | "ws-fake"
    ) {
        youtube_ws_mode = "disabled".to_string();
    }

    let ipset_status = read_ipset_status(zapret_dir);
    let ipset_count = read_ipset_entry_count(zapret_dir);

    ZapretOptions {
        game_filter_mode,
        game_filter_tcp,
        game_filter_udp,
        youtube_ws_mode,
        ipset_status,
        ipset_count,
    }
}

pub fn save_options(zapret_dir: &str, opts: &ZapretOptions) -> Result<(), AppMessage> {
    let utils_dir = Path::new(zapret_dir).join("utils");
    fs::create_dir_all(&utils_dir)
        .map_err(|e| AppMessage::new("err.createUtilsDir").detail(e.to_string()))?;

    let gf_content = format!(
        "mode={}\r\ntcp={}\r\nudp={}\r\n",
        opts.game_filter_mode, opts.game_filter_tcp, opts.game_filter_udp
    );
    fs::write(utils_dir.join("game_filter.enabled"), gf_content)
        .map_err(|e| AppMessage::new("err.writeGameFilter").detail(e.to_string()))?;

    let yt_content = format!("mode={}\r\n", opts.youtube_ws_mode);
    fs::write(utils_dir.join("youtube_ws.enabled"), yt_content)
        .map_err(|e| AppMessage::new("err.writeYoutubeWs").detail(e.to_string()))?;

    Ok(())
}

pub fn read_list_file(zapret_dir: &str, file_name: &str) -> Result<String, AppMessage> {
    const ALLOWED: &[&str] = &[
        "list-general-user.txt",
        "list-exclude-user.txt",
        "ipset-exclude-user.txt",
        "list-general.txt",
        "list-exclude.txt",
    ];
    if !ALLOWED.contains(&file_name) {
        return Err(AppMessage::new("err.listFileNotAllowed").with("file", file_name.to_string()));
    }
    ensure_user_lists(zapret_dir);
    let path = Path::new(zapret_dir).join("lists").join(file_name);
    fs::read_to_string(&path).map_err(|e| {
        AppMessage::new("err.listRead")
            .with("file", file_name.to_string())
            .detail(e.to_string())
    })
}

pub fn save_list_file(zapret_dir: &str, file_name: &str, content: &str) -> Result<(), AppMessage> {
    const ALLOWED: &[&str] = &[
        "list-general-user.txt",
        "list-exclude-user.txt",
        "ipset-exclude-user.txt",
        "list-general.txt",
        "list-exclude.txt",
    ];
    if !ALLOWED.contains(&file_name) {
        return Err(AppMessage::new("err.listFileNotAllowed").with("file", file_name.to_string()));
    }
    let path = Path::new(zapret_dir).join("lists").join(file_name);
    fs::write(&path, content).map_err(|e| {
        AppMessage::new("err.listSave")
            .with("file", file_name.to_string())
            .detail(e.to_string())
    })
}
