use crate::i18n::AppMessage;
use crate::orchestrator::AppState;
use serde::Serialize;
use std::fs::File;
use std::io::Write;
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Emitter, State};

const GEEZA_RELEASES_API: &str =
    "https://api.github.com/repos/nebylotech/geeza/releases?per_page=30";
const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
const CHECK_CACHE_TTL: Duration = Duration::from_secs(300);

fn read_update_cache() -> Option<AppUpdateInfo> {
    static CACHE: std::sync::Mutex<Option<(std::time::Instant, AppUpdateInfo)>> =
        std::sync::Mutex::new(None);
    let guard = CACHE.lock().ok()?;
    let (at, info) = guard.as_ref()?;
    (at.elapsed() < CHECK_CACHE_TTL).then(|| info.clone())
}

fn write_update_cache(info: AppUpdateInfo) {
    static CACHE: std::sync::Mutex<Option<(std::time::Instant, AppUpdateInfo)>> =
        std::sync::Mutex::new(None);
    if let Ok(mut guard) = CACHE.lock() {
        *guard = Some((std::time::Instant::now(), info));
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppUpdateInfo {
    pub current_version: String,
    pub latest_version: Option<String>,
    pub update_available: bool,
    pub download_url: Option<String>,
    pub asset_name: Option<String>,
    pub release_url: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppUpdateProgress {
    pub stage: String,
    pub downloaded_bytes: u64,
    pub total_bytes: Option<u64>,
    pub percent: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ParsedVersion {
    major: u64,
    minor: u64,
    patch: u64,
    prerelease: Option<String>,
}

fn normalize_tag(tag: &str) -> String {
    tag.trim()
        .trim_start_matches('v')
        .trim_start_matches('V')
        .to_string()
}

fn parse_version(raw: &str) -> Option<ParsedVersion> {
    let cleaned = normalize_tag(raw);
    let (core, pre) = match cleaned.split_once('-') {
        Some((c, p)) => (c, Some(p.split('+').next().unwrap_or(p).to_string())),
        None => (cleaned.split('+').next().unwrap_or(&cleaned), None),
    };
    let mut parts = core.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next().unwrap_or("0").parse().ok()?;
    let patch = parts.next().unwrap_or("0").parse().ok()?;
    Some(ParsedVersion {
        major,
        minor,
        patch,
        prerelease: pre.filter(|s| !s.is_empty()),
    })
}

fn compare_prerelease(a: &str, b: &str) -> std::cmp::Ordering {
    let mut pa = a.split('.');
    let mut pb = b.split('.');
    loop {
        match (pa.next(), pb.next()) {
            (None, None) => return std::cmp::Ordering::Equal,
            (None, Some(_)) => return std::cmp::Ordering::Less,
            (Some(_), None) => return std::cmp::Ordering::Greater,
            (Some(sa), Some(sb)) => {
                if sa == sb {
                    continue;
                }
                match (sa.parse::<u64>(), sb.parse::<u64>()) {
                    (Ok(na), Ok(nb)) => return na.cmp(&nb),
                    (Ok(_), Err(_)) => return std::cmp::Ordering::Less,
                    (Err(_), Ok(_)) => return std::cmp::Ordering::Greater,
                    (Err(_), Err(_)) => {
                        let ord = sa.to_lowercase().cmp(&sb.to_lowercase());
                        if ord != std::cmp::Ordering::Equal {
                            return ord;
                        }
                    }
                }
            }
        }
    }
}

fn is_newer_version(candidate: &str, current: &str) -> bool {
    let (Some(cand), Some(curr)) = (parse_version(candidate), parse_version(current)) else {
        return false;
    };
    match (cand.major, cand.minor, cand.patch).cmp(&(curr.major, curr.minor, curr.patch)) {
        std::cmp::Ordering::Greater => return true,
        std::cmp::Ordering::Less => return false,
        std::cmp::Ordering::Equal => {}
    }
    match (cand.prerelease, curr.prerelease) {
        (None, Some(_)) => true,
        (Some(_), None) => false,
        (None, None) => false,
        (Some(a), Some(b)) => compare_prerelease(&a, &b) == std::cmp::Ordering::Greater,
    }
}

fn shared_http_client() -> Result<&'static reqwest::Client, AppMessage> {
    static CLIENT: std::sync::OnceLock<reqwest::Client> = std::sync::OnceLock::new();
    if let Some(client) = CLIENT.get() {
        return Ok(client);
    }
    let client = reqwest::Client::builder()
        .user_agent(format!("GEEZA-Client/{CURRENT_VERSION}"))
        .build()
        .map_err(|e| AppMessage::new("err.httpClient").detail(e.to_string()))?;
    Ok(CLIENT.get_or_init(|| client))
}

fn pick_windows_installer(assets: &[serde_json::Value]) -> Option<(String, String)> {
    let preferred_arch = if cfg!(target_arch = "aarch64") {
        "arm64"
    } else {
        "x64"
    };
    let opposite_arch = if preferred_arch == "arm64" {
        "x64"
    } else {
        "arm64"
    };
    let mut setup_fallback: Option<(String, String)> = None;
    let mut any_exe: Option<(String, String)> = None;
    for asset in assets {
        let Some(name) = asset["name"].as_str() else {
            continue;
        };
        let Some(url) = asset["browser_download_url"].as_str() else {
            continue;
        };
        let lower = name.to_lowercase();
        if !lower.ends_with(".exe") {
            continue;
        }
        let is_setup = lower.contains("setup");
        if is_setup && lower.contains(preferred_arch) {
            return Some((name.to_string(), url.to_string()));
        }
        if is_setup && !lower.contains(opposite_arch) && setup_fallback.is_none() {
            setup_fallback = Some((name.to_string(), url.to_string()));
        }
        if !lower.contains(opposite_arch) && any_exe.is_none() {
            any_exe = Some((name.to_string(), url.to_string()));
        }
    }
    setup_fallback.or(any_exe)
}

#[cfg(windows)]
const TOAST_ICON_PNG: &[u8] = include_bytes!("../icons/128x128.png");

#[cfg(windows)]
fn ensure_toast_aumid(aumid: &str) -> Option<std::path::PathBuf> {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;

    let icon_path = crate::storage::app_data_dir().join("toast-icon.png");
    if !icon_path.is_file() {
        let _ = std::fs::write(&icon_path, TOAST_ICON_PNG);
    }

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let path = format!(r"Software\Classes\AppUserModelId\{aumid}");
    if let Ok((key, _)) = hkcu.create_subkey(&path) {
        let _ = key.set_value("DisplayName", &"GEEZA");
        if icon_path.is_file() {
            let _ = key.set_value("IconUri", &icon_path.to_string_lossy().as_ref());
        }
    }

    icon_path.is_file().then_some(icon_path)
}

#[tauri::command]
pub fn show_update_notification(title: String, body: String) -> Result<(), AppMessage> {
    #[cfg(windows)]
    {
        use base64::Engine;

        const AUMID: &str = "com.geeza.client";
        let icon_path = ensure_toast_aumid(AUMID);

        let xml_escape = |s: &str| {
            s.replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;")
                .replace('"', "&quot;")
                .replace('\'', "&apos;")
        };
        let ps_escape = |s: &str| s.replace('\'', "''");

        let title_esc = ps_escape(&xml_escape(&title));
        let body_esc = ps_escape(&xml_escape(&body));
        let logo_xml = icon_path
            .map(|p| {
                let uri = format!("file:///{}", p.to_string_lossy().replace('\\', "/"));
                format!(
                    "<image placement=\"appLogoOverride\" hint-crop=\"circle\" src=\"{}\"/>",
                    ps_escape(&xml_escape(&uri))
                )
            })
            .unwrap_or_default();
        let script = format!(
            "[Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime] | Out-Null; \
             [Windows.Data.Xml.Dom.XmlDocument, Windows.Data.Xml.Dom.XmlDocument, ContentType = WindowsRuntime] | Out-Null; \
             $xml = New-Object Windows.Data.Xml.Dom.XmlDocument; \
             $xml.LoadXml('<toast><visual><binding template=\"ToastGeneric\">{logo_xml}<text>{title_esc}</text><text>{body_esc}</text></binding></visual></toast>'); \
             $toast = [Windows.UI.Notifications.ToastNotification]::new($xml); \
             [Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier('{AUMID}').Show($toast)"
        );

        let utf16_bytes: Vec<u8> = script
            .encode_utf16()
            .flat_map(|u| u.to_le_bytes())
            .collect();
        let encoded = base64::engine::general_purpose::STANDARD.encode(&utf16_bytes);

        let _ = crate::win_sys::hidden_command("powershell.exe")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
                "-WindowStyle",
                "Hidden",
                "-EncodedCommand",
                &encoded,
            ])
            .spawn();
    }
    #[cfg(not(windows))]
    {
        let _ = (title, body);
    }
    Ok(())
}

#[tauri::command]
pub async fn check_app_update(force: Option<bool>) -> Result<AppUpdateInfo, AppMessage> {
    if !force.unwrap_or(false) {
        if let Some(cached) = read_update_cache() {
            return Ok(cached);
        }
    }
    let client = shared_http_client()?;
    let resp = client
        .get(GEEZA_RELEASES_API)
        .timeout(Duration::from_secs(15))
        .header("Accept", "application/vnd.github+json")
        .header("Cache-Control", "no-cache")
        .send()
        .await
        .map_err(|e| AppMessage::new("err.githubRequest").detail(e.to_string()))?;

    let status = resp.status();
    let body = resp
        .text()
        .await
        .map_err(|e| AppMessage::new("err.githubRead").detail(e.to_string()))?;

    if status.as_u16() == 404 {
        let info = AppUpdateInfo {
            current_version: CURRENT_VERSION.to_string(),
            latest_version: None,
            update_available: false,
            download_url: None,
            asset_name: None,
            release_url: None,
            notes: None,
        };
        write_update_cache(info.clone());
        return Ok(info);
    }
    if !status.is_success() {
        let preview: String = body.chars().take(220).collect();
        return Err(AppMessage::new("err.githubApi")
            .with("status", status.as_u16() as u64)
            .with("detail", preview));
    }

    let releases: Vec<serde_json::Value> = serde_json::from_str(&body)
        .map_err(|e| AppMessage::new("err.githubParse").detail(e.to_string()))?;

    let mut best: Option<(String, &serde_json::Value)> = None;
    for rel in &releases {
        if rel["draft"].as_bool().unwrap_or(false) {
            continue;
        }
        let Some(tag) = rel["tag_name"].as_str() else {
            continue;
        };
        let norm = normalize_tag(tag);
        if parse_version(&norm).is_none() {
            continue;
        }
        let replace = match &best {
            None => true,
            Some((best_ver, _)) => is_newer_version(&norm, best_ver),
        };
        if replace {
            best = Some((norm, rel));
        }
    }

    let Some((latest_ver, rel)) = best else {
        let info = AppUpdateInfo {
            current_version: CURRENT_VERSION.to_string(),
            latest_version: None,
            update_available: false,
            download_url: None,
            asset_name: None,
            release_url: None,
            notes: None,
        };
        write_update_cache(info.clone());
        return Ok(info);
    };

    let (asset_name, download_url) = rel["assets"]
        .as_array()
        .and_then(|assets| pick_windows_installer(assets))
        .map(|(n, u)| (Some(n), Some(u)))
        .unwrap_or((None, None));

    let available = is_newer_version(&latest_ver, CURRENT_VERSION);

    let info = AppUpdateInfo {
        current_version: CURRENT_VERSION.to_string(),
        latest_version: Some(latest_ver),
        update_available: available,
        download_url,
        asset_name,
        release_url: rel["html_url"].as_str().map(str::to_string),
        notes: rel["body"].as_str().map(str::to_string),
    };
    write_update_cache(info.clone());
    Ok(info)
}

fn sanitize_filename(input: &str) -> String {
    input
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '.' || *c == '-' || *c == '_')
        .collect()
}

#[tauri::command]
pub async fn download_and_install_update(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    download_url: String,
    version: String,
) -> Result<(), AppMessage> {
    if !download_url.starts_with("https://") {
        return Err(AppMessage::new("err.updateInvalidUrl"));
    }

    let safe_ver = sanitize_filename(&version);
    let temp_installer = std::env::temp_dir().join(format!(
        "geeza-update-{}.exe",
        if safe_ver.is_empty() { "latest" } else { &safe_ver }
    ));

    let client = shared_http_client()?;
    let mut resp = client
        .get(&download_url)
        .timeout(Duration::from_secs(300))
        .send()
        .await
        .map_err(|e| AppMessage::new("err.updateDownloadFailed").detail(e.to_string()))?;

    if !resp.status().is_success() {
        return Err(AppMessage::new("err.updateDownloadFailed")
            .detail(format!("HTTP {}", resp.status().as_u16())));
    }

    let total_bytes = resp.content_length();
    let mut downloaded: u64 = 0;
    let mut last_percent: Option<u8> = None;

    let mut file = File::create(&temp_installer)
        .map_err(|e| AppMessage::new("err.updateDownloadFailed").detail(e.to_string()))?;

    let _ = app.emit(
        "app-update-progress",
        AppUpdateProgress {
            stage: "downloading".to_string(),
            downloaded_bytes: 0,
            total_bytes,
            percent: total_bytes.map(|_| 0),
        },
    );

    let mut header = [0u8; 2];
    let mut header_filled = 0usize;

    while let Some(chunk) = resp
        .chunk()
        .await
        .map_err(|e| AppMessage::new("err.updateDownloadFailed").detail(e.to_string()))?
    {
        if header_filled < 2 {
            let take = (2 - header_filled).min(chunk.len());
            header[header_filled..header_filled + take].copy_from_slice(&chunk[..take]);
            header_filled += take;
        }
        file.write_all(&chunk)
            .map_err(|e| AppMessage::new("err.updateDownloadFailed").detail(e.to_string()))?;
        downloaded = downloaded.saturating_add(chunk.len() as u64);

        let percent = total_bytes.and_then(|total| {
            if total > 0 {
                Some(((downloaded.saturating_mul(100)) / total).min(100) as u8)
            } else {
                None
            }
        });
        if percent != last_percent || total_bytes.is_none() {
            last_percent = percent;
            let _ = app.emit(
                "app-update-progress",
                AppUpdateProgress {
                    stage: "downloading".to_string(),
                    downloaded_bytes: downloaded,
                    total_bytes,
                    percent,
                },
            );
        }
    }

    file.flush()
        .map_err(|e| AppMessage::new("err.updateDownloadFailed").detail(e.to_string()))?;
    drop(file);

    if downloaded < 100_000 || header != [b'M', b'Z'] {
        let _ = std::fs::remove_file(&temp_installer);
        return Err(AppMessage::new("err.updateInvalidInstaller"));
    }

    let _ = app.emit(
        "app-update-progress",
        AppUpdateProgress {
            stage: "installing".to_string(),
            downloaded_bytes: downloaded,
            total_bytes,
            percent: Some(100),
        },
    );

    #[cfg(windows)]
    {
        let current_exe = std::env::current_exe()
            .map_err(|e| AppMessage::new("err.currentExeFailed").detail(e.to_string()))?;
        let pid = std::process::id();

        let installer_esc = temp_installer.to_string_lossy().replace('\'', "''");
        let exe_esc = current_exe.to_string_lossy().replace('\'', "''");

        let ps_script = format!(
            "$pidToWait = {pid}; \
             for ($i = 0; $i -lt 50; $i++) {{ if (-not (Get-Process -Id $pidToWait -ErrorAction SilentlyContinue)) {{ break }}; Start-Sleep -Milliseconds 300 }}; \
             Start-Process -FilePath '{installer_esc}' -ArgumentList '/S' -Wait; \
             if (Test-Path '{exe_esc}') {{ Start-Process -FilePath '{exe_esc}' }}; \
             Remove-Item -Path '{installer_esc}' -Force -ErrorAction SilentlyContinue"
        );

        state.cleanup_on_exit().await;
        crate::win_sys::release_single_instance();

        crate::win_sys::hidden_command("powershell.exe")
            .args([
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-WindowStyle",
                "Hidden",
                "-Command",
                &ps_script,
            ])
            .spawn()
            .map_err(|e| AppMessage::new("err.updateInstallFailed").detail(e.to_string()))?;

        app.exit(0);
    }

    #[cfg(not(windows))]
    {
        let _ = (state, temp_installer);
        return Err(AppMessage::new("err.windowsOnly"));
    }

    #[allow(unreachable_code)]
    Ok(())
}
