use crate::i18n::AppMessage;
use crate::storage::app_data_dir;
use crate::win_sys::{hidden_command, is_elevated};
use serde::{Deserialize, Serialize};
use std::fs;
use std::net::IpAddr;
use std::path::PathBuf;
use url::Url;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemDnsStatus {
    pub enabled: bool,
    pub preset: String,
    pub custom_dns: String,
    pub endpoint: String,
    pub servers: Vec<String>,
    pub doh_supported: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct DnsBackup {
    interface_index: u32,
    server_addresses: Vec<String>,
}

fn backup_path() -> PathBuf {
    app_data_dir().join("dns-backup.json")
}

fn save_backup(backup: &DnsBackup) -> Result<(), AppMessage> {
    let json = serde_json::to_string_pretty(backup)
        .map_err(|e| AppMessage::new("err.dnsApplyFailed").detail(e.to_string()))?;
    fs::write(backup_path(), json)
        .map_err(|e| AppMessage::new("err.dnsApplyFailed").detail(e.to_string()))
}

fn load_backup() -> Option<DnsBackup> {
    fs::read_to_string(backup_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
}

fn clear_backup() {
    let _ = fs::remove_file(backup_path());
}

fn preset_endpoint(preset: &str, custom_dns: &str) -> String {
    match preset.trim().to_lowercase().as_str() {
        "" | "cloudflare" => "https://1.1.1.1/dns-query".to_string(),
        "google" => "https://dns.google/dns-query".to_string(),
        "dns-ai" => "https://dns.dns-ai.ru/dns-query".to_string(),
        "malw" => "https://dns.malw.link/dns-query".to_string(),
        "comss" => "https://dns.comss.one/dns-query".to_string(),
        "custom" => custom_dns.trim().to_string(),
        _ => "https://1.1.1.1/dns-query".to_string(),
    }
}

fn preset_static_ips(preset: &str) -> Option<Vec<String>> {
    match preset.trim().to_lowercase().as_str() {
        "" | "cloudflare" => Some(vec!["1.1.1.1".into(), "1.0.0.1".into()]),
        "google" => Some(vec!["8.8.8.8".into(), "8.8.4.4".into()]),
        "malw" => Some(vec!["179.254.166.171".into(), "164.5.224.81".into()]),
        "comss" => Some(vec!["92.38.152.163".into(), "93.115.24.204".into()]),
        _ => None,
    }
}

fn ps_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

fn run_ps(script: &str) -> Result<String, AppMessage> {
    let out = hidden_command("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .output()
        .map_err(|e| AppMessage::new("err.dnsApplyFailed").detail(e.to_string()))?;
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    if !out.status.success() {
        let detail = if stderr.is_empty() { stdout } else { stderr };
        return Err(AppMessage::new("err.dnsApplyFailed").detail(detail));
    }
    Ok(stdout)
}

fn active_interface_and_servers() -> Result<DnsBackup, AppMessage> {
    let script = r#"
$route = Get-NetRoute -DestinationPrefix '0.0.0.0/0' -ErrorAction SilentlyContinue |
  Sort-Object RouteMetric, InterfaceMetric |
  Select-Object -First 1
if (-not $route) { throw 'No active default route found' }
$idx = [int]$route.InterfaceIndex
$servers = @((Get-DnsClientServerAddress -InterfaceIndex $idx -AddressFamily IPv4 -ErrorAction SilentlyContinue).ServerAddresses | Where-Object { $_ })
[PSCustomObject]@{ interface_index = $idx; server_addresses = $servers } | ConvertTo-Json -Compress
"#;
    let raw = run_ps(script)?;
    serde_json::from_str::<DnsBackup>(&raw)
        .map_err(|e| AppMessage::new("err.dnsApplyFailed").detail(format!("{e}: {raw}")))
}

async fn resolve_target(preset: &str, custom_dns: &str) -> Result<(Vec<String>, Option<String>), AppMessage> {
    let norm = preset.trim().to_lowercase();
    let endpoint = preset_endpoint(&norm, custom_dns);
    if endpoint.is_empty() {
        return Err(AppMessage::new("err.routingInvalidDns").with("value", custom_dns.to_string()));
    }

    if let Some(ips) = preset_static_ips(&norm) {
        return Ok((ips, Some(endpoint)));
    }

    if let Ok(ip) = endpoint.parse::<IpAddr>() {
        return Ok((vec![ip.to_string()], None));
    }

    let url_str = if endpoint.contains("://") {
        endpoint.clone()
    } else if endpoint.contains('.') {
        format!("udp://{endpoint}")
    } else {
        return Err(AppMessage::new("err.routingInvalidDns").with("value", endpoint));
    };

    let parsed = Url::parse(&url_str)
        .map_err(|_| AppMessage::new("err.routingInvalidDns").with("value", endpoint.clone()))?;
    let doh_template = if parsed.scheme() == "https" {
        Some(endpoint.clone())
    } else {
        None
    };

    let host = parsed
        .host_str()
        .map(|h| h.trim_matches(&['[', ']'][..]).to_string())
        .filter(|h| !h.is_empty())
        .ok_or_else(|| AppMessage::new("err.routingInvalidDns").with("value", endpoint.clone()))?;

    if let Ok(ip) = host.parse::<IpAddr>() {
        return Ok((vec![ip.to_string()], doh_template));
    }

    let addrs = tokio::net::lookup_host((host.as_str(), 443))
        .await
        .map_err(|e| AppMessage::new("err.dnsResolveFailed").with("host", host.clone()).detail(e.to_string()))?;
    let mut ips: Vec<String> = Vec::new();
    for addr in addrs {
        if let IpAddr::V4(v4) = addr.ip() {
            let s = v4.to_string();
            if !ips.contains(&s) {
                ips.push(s);
            }
        }
        if ips.len() >= 2 {
            break;
        }
    }
    if ips.is_empty() {
        return Err(AppMessage::new("err.dnsResolveFailed").with("host", host));
    }
    Ok((ips, doh_template))
}

fn check_doh_supported() -> bool {
    #[cfg(windows)]
    {
        use winreg::enums::HKEY_LOCAL_MACHINE;
        use winreg::RegKey;

        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        let Ok(key) = hklm.open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion") else {
            return false;
        };
        let build: String = key.get_value("CurrentBuildNumber").unwrap_or_default();
        build.trim().parse::<u32>().map(|b| b >= 19041).unwrap_or(false)
    }
    #[cfg(not(windows))]
    {
        false
    }
}

pub async fn apply_system_dns(preset: &str, custom_dns: &str) -> Result<SystemDnsStatus, AppMessage> {
    if !is_elevated() {
        return Err(AppMessage::new("err.dnsAdminRequired"));
    }
    let (servers, doh_template) = resolve_target(preset, custom_dns).await?;
    let backup = match load_backup() {
        Some(existing) => existing,
        None => {
            let current = active_interface_and_servers()?;
            save_backup(&current)?;
            current
        }
    };

    let servers_literal = servers
        .iter()
        .map(|s| ps_quote(s))
        .collect::<Vec<_>>()
        .join(", ");

    let mut script = String::new();
    let doh_supported = doh_template.is_some() && check_doh_supported();
    if doh_supported {
        if let Some(tpl) = &doh_template {
            for ip in &servers {
                script.push_str(&format!(
                    "try {{ \
if (Get-DnsClientDohServerAddress -ServerAddress {ip_q} -ErrorAction SilentlyContinue) {{ \
Set-DnsClientDohServerAddress -ServerAddress {ip_q} -DohTemplate {tpl_q} -AllowFallbackToUdp $true -AutoUpgrade $true -ErrorAction SilentlyContinue | Out-Null \
}} else {{ \
Add-DnsClientDohServerAddress -ServerAddress {ip_q} -DohTemplate {tpl_q} -AllowFallbackToUdp $true -AutoUpgrade $true -ErrorAction SilentlyContinue | Out-Null \
}} \
}} catch {{}}\n",
                    ip_q = ps_quote(ip),
                    tpl_q = ps_quote(tpl),
                ));
            }
        }
    }
    script.push_str(&format!(
        "Set-DnsClientServerAddress -InterfaceIndex {} -ServerAddresses @({servers_literal})\nipconfig /flushdns | Out-Null",
        backup.interface_index
    ));

    run_ps(&script)?;

    let norm_preset = if preset.trim().is_empty() {
        "cloudflare".to_string()
    } else {
        preset.trim().to_lowercase()
    };

    Ok(SystemDnsStatus {
        enabled: true,
        endpoint: preset_endpoint(&norm_preset, custom_dns),
        preset: norm_preset,
        custom_dns: custom_dns.trim().to_string(),
        servers,
        doh_supported,
    })
}

pub fn restore_system_dns() -> Result<(), AppMessage> {
    let Some(backup) = load_backup() else {
        return Ok(());
    };
    if !is_elevated() {
        return Err(AppMessage::new("err.dnsAdminRequired"));
    }

    let script = if backup.server_addresses.is_empty() {
        format!(
            "Set-DnsClientServerAddress -InterfaceIndex {} -ResetServerAddresses\nipconfig /flushdns | Out-Null",
            backup.interface_index
        )
    } else {
        let list = backup
            .server_addresses
            .iter()
            .map(|s| ps_quote(s))
            .collect::<Vec<_>>()
            .join(", ");
        format!(
            "Set-DnsClientServerAddress -InterfaceIndex {} -ServerAddresses @({list})\nipconfig /flushdns | Out-Null",
            backup.interface_index
        )
    };
    run_ps(&script)?;
    clear_backup();
    Ok(())
}

pub fn build_status(enabled: bool, preset: &str, custom_dns: &str) -> SystemDnsStatus {
    let norm = if preset.trim().is_empty() {
        "cloudflare".to_string()
    } else {
        preset.trim().to_lowercase()
    };
    let servers = preset_static_ips(&norm).unwrap_or_default();
    SystemDnsStatus {
        enabled: enabled && load_backup().is_some(),
        endpoint: preset_endpoint(&norm, custom_dns),
        preset: norm,
        custom_dns: custom_dns.trim().to_string(),
        servers,
        doh_supported: check_doh_supported(),
    }
}
