use crate::i18n::AppMessage;
use crate::win_sys::{hidden_command, is_elevated};
use serde::Serialize;
use std::fs;
use std::net::IpAddr;
use std::path::PathBuf;

const HOSTS_REMOTE_URL: &str =
    "https://raw.githubusercontent.com/Flowseal/zapret-discord-youtube/refs/heads/main/.service/hosts";

const BLOCK_START: &str = "# --- GEEZA START ---";
const BLOCK_END: &str = "# --- GEEZA END ---";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HostsStatus {
    pub installed: bool,
    pub entry_count: usize,
    pub is_admin: bool,
}

fn hosts_file_path() -> PathBuf {
    let sys_root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".to_string());
    PathBuf::from(sys_root)
        .join("System32")
        .join("drivers")
        .join("etc")
        .join("hosts")
}

fn is_valid_hosts_entry(line: &str) -> bool {
    let mut parts = line.split_whitespace();
    let (Some(ip_str), Some(host)) = (parts.next(), parts.next()) else {
        return false;
    };
    if ip_str.parse::<IpAddr>().is_err() {
        return false;
    }
    !host.is_empty()
        && host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_')
}

fn parse_managed_entries(content: &str) -> (bool, usize) {
    let mut in_block = false;
    let mut found = false;
    let mut count = 0usize;
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed == BLOCK_START {
            in_block = true;
            found = true;
            continue;
        }
        if trimmed == BLOCK_END {
            in_block = false;
            continue;
        }
        if in_block && !trimmed.is_empty() && !trimmed.starts_with('#') && is_valid_hosts_entry(trimmed) {
            count += 1;
        }
    }
    (found, count)
}

fn strip_managed_block(content: &str) -> String {
    let mut kept = Vec::new();
    let mut in_block = false;
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed == BLOCK_START {
            in_block = true;
            continue;
        }
        if trimmed == BLOCK_END {
            in_block = false;
            continue;
        }
        if !in_block {
            kept.push(line);
        }
    }
    while kept.last().is_some_and(|l| l.trim().is_empty()) {
        kept.pop();
    }
    if kept.is_empty() {
        String::new()
    } else {
        let mut out = kept.join("\r\n");
        out.push_str("\r\n");
        out
    }
}

fn flush_dns_cache() {
    #[cfg(windows)]
    {
        let _ = hidden_command("ipconfig.exe").arg("/flushdns").output();
    }
}

pub fn get_hosts_status() -> HostsStatus {
    let is_admin = is_elevated();
    let Ok(content) = fs::read_to_string(hosts_file_path()) else {
        return HostsStatus {
            installed: false,
            entry_count: 0,
            is_admin,
        };
    };
    let (installed, entry_count) = parse_managed_entries(&content);
    HostsStatus {
        installed,
        entry_count,
        is_admin,
    }
}

pub async fn update_hosts_from_remote() -> Result<HostsStatus, AppMessage> {
    if !is_elevated() {
        return Err(AppMessage::new("err.hostsAdminRequired"));
    }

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
        .get(HOSTS_REMOTE_URL)
        .timeout(std::time::Duration::from_secs(30))
        .send()
        .await
        .map_err(|e| AppMessage::new("err.hostsDownload").detail(e.to_string()))?;
    if !resp.status().is_success() {
        return Err(
            AppMessage::new("err.hostsDownload").detail(format!("HTTP {}", resp.status().as_u16()))
        );
    }

    let raw = resp
        .text()
        .await
        .map_err(|e| AppMessage::new("err.hostsDownload").detail(e.to_string()))?;

    let mut entries = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if is_valid_hosts_entry(trimmed) {
            entries.push(trimmed.to_string());
        }
    }

    if entries.is_empty() {
        return Err(AppMessage::new("err.hostsInvalid"));
    }

    let path = hosts_file_path();
    let existing = fs::read_to_string(&path).unwrap_or_default();
    let base = strip_managed_block(&existing);

    let mut next = base;
    if !next.is_empty() {
        next.push_str("\r\n");
    }
    next.push_str(BLOCK_START);
    next.push_str("\r\n");
    next.push_str(&entries.join("\r\n"));
    next.push_str("\r\n");
    next.push_str(BLOCK_END);
    next.push_str("\r\n");

    fs::write(&path, next.as_bytes())
        .map_err(|e| AppMessage::new("err.hostsWrite").detail(e.to_string()))?;

    flush_dns_cache();
    Ok(get_hosts_status())
}

pub fn remove_hosts_block() -> Result<HostsStatus, AppMessage> {
    if !is_elevated() {
        return Err(AppMessage::new("err.hostsAdminRequired"));
    }
    let path = hosts_file_path();
    if let Ok(existing) = fs::read_to_string(&path) {
        let next = strip_managed_block(&existing);
        if next != existing {
            fs::write(&path, next.as_bytes())
                .map_err(|e| AppMessage::new("err.hostsWrite").detail(e.to_string()))?;
            flush_dns_cache();
        }
    }
    Ok(get_hosts_status())
}
