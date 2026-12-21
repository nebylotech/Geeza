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

pub fn set_ipset_mode(zapret_dir: &str, mode: &str) -> Result<String, AppMessage> {
    let lists_dir = Path::new(zapret_dir).join("lists");
    let list_file = lists_dir.join("ipset-all.txt");
    let backup_file = lists_dir.join("ipset-all.txt.backup");

    match mode {
        "any" => {
            if list_file.exists() && !backup_file.exists() && read_ipset_status(zapret_dir) == "loaded" {
                let _ = fs::copy(&list_file, &backup_file);
            }
            fs::write(&list_file, "")
                .map_err(|e| AppMessage::new("err.ipsetWrite").detail(e.to_string()))?;
        }
        "none" => {
            if list_file.exists() && !backup_file.exists() && read_ipset_status(zapret_dir) == "loaded" {
                let _ = fs::copy(&list_file, &backup_file);
            }
            fs::write(&list_file, "203.0.113.113/32\r\n")
                .map_err(|e| AppMessage::new("err.ipsetWrite").detail(e.to_string()))?;
        }
        "loaded" => {
            if backup_file.exists() {
                fs::copy(&backup_file, &list_file).map_err(|e| {
                    AppMessage::new("err.ipsetRestoreBackup").detail(e.to_string())
                })?;
            } else {
                return Err(AppMessage::new("err.ipsetBackupMissing"));
            }
        }
        other => {
            return Err(AppMessage::new("err.ipsetUnknownMode").with("mode", other.to_string()))
        }
    }

    Ok(read_ipset_status(zapret_dir))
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

    let mut youtube_ws_mode = "ws-disorder".to_string();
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

    ZapretOptions {
        game_filter_mode,
        game_filter_tcp,
        game_filter_udp,
        youtube_ws_mode,
        ipset_status,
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
