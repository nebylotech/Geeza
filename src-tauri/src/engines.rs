use crate::i18n::AppMessage;
use crate::models::AppMode;
use crate::orchestrator::AppState;
use crate::storage::{app_data_dir, resolve_sing_box_path};
use crate::win_sys::hidden_command;
use crate::zapret::detect_zapret_binary;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, State};

const ZAPRET_REPO_API: &str =
    "https://api.github.com/repos/Flowseal/zapret-discord-youtube/releases/latest";
const SING_BOX_REPO_API: &str =
    "https://api.github.com/repos/SagerNet/sing-box/releases/latest";
const TG_PROXY_REPO_API: &str =
    "https://api.github.com/repos/valnesfjord/tg-ws-proxy-rs/releases/latest";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineUpdateInfo {
    pub installed: bool,
    pub installed_version: Option<String>,
    pub latest_version: Option<String>,
    pub update_available: bool,
    pub error: Option<AppMessage>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineUpdates {
    pub zapret: EngineUpdateInfo,
    pub sing_box: EngineUpdateInfo,
    pub tg_proxy: EngineUpdateInfo,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct EngineVersions {
    zapret: Option<String>,
    sing_box: Option<String>,
    tg_proxy: Option<String>,
}

pub fn normalize_version(tag: &str) -> String {
    tag.trim()
        .trim_start_matches('v')
        .trim_start_matches('V')
        .to_string()
}

fn versions_path() -> PathBuf {
    app_data_dir().join("engine-versions.json")
}

fn load_versions() -> EngineVersions {
    fs::read_to_string(versions_path())
        .ok()
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}

fn save_versions(versions: &EngineVersions) {
    if let Ok(json) = serde_json::to_string_pretty(versions) {
        let _ = fs::write(versions_path(), json);
    }
}

pub fn record_zapret_version(tag: &str) {
    let mut versions = load_versions();
    versions.zapret = Some(normalize_version(tag));
    save_versions(&versions);
}

pub fn record_sing_box_version(tag: &str) {
    let mut versions = load_versions();
    versions.sing_box = Some(normalize_version(tag));
    save_versions(&versions);
}

pub fn record_tg_proxy_version(tag: &str) {
    let mut versions = load_versions();
    versions.tg_proxy = Some(normalize_version(tag));
    save_versions(&versions);
}

fn shared_http_client() -> Result<&'static reqwest::Client, AppMessage> {
    static CLIENT: std::sync::OnceLock<reqwest::Client> = std::sync::OnceLock::new();
    if let Some(client) = CLIENT.get() {
        return Ok(client);
    }
    let client = reqwest::Client::builder()
        .user_agent("GEEZA-Client/0.1")
        .build()
        .map_err(|e| AppMessage::new("err.httpClient").detail(e.to_string()))?;
    Ok(CLIENT.get_or_init(|| client))
}

async fn fetch_latest_release(
    client: &reqwest::Client,
    api_url: &str,
) -> Result<serde_json::Value, AppMessage> {
    let resp = client
        .get(api_url)
        .timeout(Duration::from_secs(20))
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|e| AppMessage::new("err.githubRequest").detail(e.to_string()))?;
    let status = resp.status();
    let body = resp
        .text()
        .await
        .map_err(|e| AppMessage::new("err.githubRead").detail(e.to_string()))?;
    if !status.is_success() {
        let preview: String = body.chars().take(220).collect();
        return Err(AppMessage::new("err.githubApi")
            .with("status", status.as_u16() as u64)
            .with("detail", preview));
    }
    serde_json::from_str(&body)
        .map_err(|e| AppMessage::new("err.githubParse").detail(e.to_string()))
}

async fn fetch_zapret_release(
    client: &reqwest::Client,
) -> Result<(String, String), AppMessage> {
    let release = fetch_latest_release(client, ZAPRET_REPO_API).await?;
    let raw_tag = release["tag_name"]
        .as_str()
        .ok_or_else(|| AppMessage::new("err.zapretNoTag"))?;
    let tag = normalize_version(raw_tag);
    let assets = release["assets"]
        .as_array()
        .ok_or_else(|| AppMessage::new("err.zapretNoAssets"))?;
    let asset = assets
        .iter()
        .find(|a| {
            a["name"]
                .as_str()
                .unwrap_or("")
                .to_lowercase()
                .ends_with(".zip")
        })
        .ok_or_else(|| AppMessage::new("err.zapretNoZip"))?;
    let url = asset["browser_download_url"]
        .as_str()
        .ok_or_else(|| AppMessage::new("err.zapretNoUrl"))?
        .to_string();
    Ok((tag, url))
}

async fn fetch_latest_sing_box_tag(
    client: &reqwest::Client,
) -> Result<String, AppMessage> {
    let release = fetch_latest_release(client, SING_BOX_REPO_API).await?;
    let raw_tag = release["tag_name"]
        .as_str()
        .ok_or_else(|| AppMessage::new("err.singBoxNoTag"))?;
    Ok(normalize_version(raw_tag))
}

async fn fetch_tg_proxy_release(
    client: &reqwest::Client,
) -> Result<(String, String, Option<String>), AppMessage> {
    let release = fetch_latest_release(client, TG_PROXY_REPO_API).await?;
    let raw_tag = release["tag_name"]
        .as_str()
        .ok_or_else(|| AppMessage::new("err.tgProxyNoTag"))?;
    let tag = normalize_version(raw_tag);
    let assets = release["assets"]
        .as_array()
        .ok_or_else(|| AppMessage::new("err.tgProxyNoAssets"))?;
    let asset = assets
        .iter()
        .find(|a| a["name"].as_str() == Some("tg-ws-proxy-x86_64-pc-windows-gnu.zip"))
        .or_else(|| {
            assets.iter().find(|a| {
                a["name"].as_str() == Some("tg-ws-proxy-x86_64-win7-windows-msvc.zip")
            })
        })
        .ok_or_else(|| AppMessage::new("err.tgProxyNoWindowsZip"))?;
    let url = asset["browser_download_url"]
        .as_str()
        .ok_or_else(|| AppMessage::new("err.tgProxyNoDownloadUrl"))?
        .to_string();
    let digest = asset["digest"]
        .as_str()
        .and_then(|d| d.strip_prefix("sha256:"))
        .map(|s| s.to_string());
    Ok((tag, url, digest))
}

fn read_sing_box_version(path: &Path) -> Option<String> {
    if !path.is_file() {
        return None;
    }
    let out = hidden_command(&path.to_string_lossy())
        .arg("version")
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let first = text.lines().next().unwrap_or("");
    let version = normalize_version(first.split_whitespace().last().unwrap_or(""));
    if version.is_empty() || version.eq_ignore_ascii_case("version") {
        None
    } else {
        Some(version)
    }
}

fn build_engine_info(
    installed: bool,
    installed_version: Option<String>,
    latest: Result<String, AppMessage>,
) -> EngineUpdateInfo {
    match latest {
        Ok(latest) => {
            let update_available = installed && installed_version.as_deref() != Some(latest.as_str());
            EngineUpdateInfo {
                installed,
                installed_version,
                latest_version: Some(latest),
                update_available,
                error: None,
            }
        }
        Err(e) => EngineUpdateInfo {
            installed,
            installed_version,
            latest_version: None,
            update_available: false,
            error: Some(e),
        },
    }
}

#[tauri::command]
pub async fn check_engine_updates(
    state: State<'_, Arc<AppState>>,
) -> Result<EngineUpdates, AppMessage> {
    let cfg = state.config.lock().unwrap().clone();
    let versions = load_versions();

    let zapret_installed = detect_zapret_binary(&cfg.zapret_dir).is_some();
    let sing_box_path = resolve_sing_box_path(&cfg);
    let sing_box_installed = sing_box_path.is_file();
    let tg_proxy_path = crate::storage::resolve_tg_proxy_path();
    let tg_proxy_installed = tg_proxy_path.is_file();

    let zapret_installed_version = if zapret_installed {
        versions.zapret.clone()
    } else {
        None
    };
    let sing_box_installed_version = if sing_box_installed {
        read_sing_box_version(&sing_box_path).or_else(|| versions.sing_box.clone())
    } else {
        None
    };
    let tg_proxy_installed_version = if tg_proxy_installed {
        crate::tg_proxy::read_tg_proxy_version(&tg_proxy_path)
            .or_else(|| versions.tg_proxy.clone())
    } else {
        None
    };

    let client = match shared_http_client() {
        Ok(c) => c,
        Err(e) => {
            return Ok(EngineUpdates {
                zapret: build_engine_info(
                    zapret_installed,
                    zapret_installed_version,
                    Err(e.clone()),
                ),
                sing_box: build_engine_info(
                    sing_box_installed,
                    sing_box_installed_version,
                    Err(e.clone()),
                ),
                tg_proxy: build_engine_info(
                    tg_proxy_installed,
                    tg_proxy_installed_version,
                    Err(e),
                ),
            });
        }
    };

    let (zapret_res, sing_box_res, tg_proxy_res) = tokio::join!(
        fetch_zapret_release(&client),
        fetch_latest_sing_box_tag(&client),
        fetch_tg_proxy_release(&client)
    );

    Ok(EngineUpdates {
        zapret: build_engine_info(
            zapret_installed,
            zapret_installed_version,
            zapret_res.map(|(tag, _)| tag),
        ),
        sing_box: build_engine_info(
            sing_box_installed,
            sing_box_installed_version,
            sing_box_res,
        ),
        tg_proxy: build_engine_info(
            tg_proxy_installed,
            tg_proxy_installed_version,
            tg_proxy_res.map(|(tag, _, _)| tag),
        ),
    })
}

fn should_preserve_existing(relative: &str, target: &Path) -> bool {
    if !target.exists() {
        return false;
    }
    if relative.starts_with("lists/") {
        return true;
    }
    if relative.starts_with("utils/") {
        return relative.ends_with(".enabled")
            || relative == "utils/targets.txt"
            || relative.starts_with("utils/test results");
    }
    false
}

fn extract_zapret_zip(bytes: &[u8], dest: &Path) -> Result<(), AppMessage> {
    fs::create_dir_all(dest).map_err(|e| {
        AppMessage::new("err.createDir")
            .with("path", dest.display().to_string())
            .detail(e.to_string())
    })?;

    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes))
        .map_err(|e| AppMessage::new("err.zapretOpenArchive").detail(e.to_string()))?;

    let mut root: Option<String> = None;
    let mut uniform_root = true;
    for i in 0..archive.len() {
        let entry = archive
            .by_index(i)
            .map_err(|e| AppMessage::new("err.zipRead").detail(e.to_string()))?;
        let raw = entry
            .name()
            .replace('\\', "/")
            .trim_start_matches("./")
            .trim_start_matches('/')
            .to_string();
        if raw.is_empty() {
            continue;
        }
        let (seg, has_slash) = match raw.find('/') {
            Some(idx) => (raw[..idx].to_string(), true),
            None => (raw.clone(), false),
        };
        if !has_slash {
            uniform_root = false;
        }
        match &root {
            None => root = Some(seg),
            Some(existing) if existing != &seg => uniform_root = false,
            _ => {}
        }
    }
    let root_prefix = if uniform_root {
        root.map(|r| format!("{r}/")).unwrap_or_default()
    } else {
        String::new()
    };

    let mut extracted = 0usize;
    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| AppMessage::new("err.zipRead").detail(e.to_string()))?;
        if entry.is_dir() {
            continue;
        }
        let raw = entry
            .name()
            .replace('\\', "/")
            .trim_start_matches("./")
            .trim_start_matches('/')
            .to_string();
        let relative = raw.strip_prefix(&root_prefix).unwrap_or(&raw);
        if relative.is_empty() {
            continue;
        }
        let rel_path = Path::new(relative);
        if rel_path.components().any(|c| {
            matches!(
                c,
                Component::ParentDir | Component::RootDir | Component::Prefix(_)
            )
        }) {
            continue;
        }
        let target = dest.join(rel_path);
        if should_preserve_existing(relative, &target) {
            continue;
        }
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|e| {
                AppMessage::new("err.createDir")
                    .with("path", parent.display().to_string())
                    .detail(e.to_string())
            })?;
        }
        let mut buf = Vec::new();
        entry
            .read_to_end(&mut buf)
            .map_err(|e| AppMessage::new("err.zapretExtract")
                .with("name", relative.to_string())
                .detail(e.to_string()))?;
        fs::write(&target, &buf).map_err(|e| {
            AppMessage::new("err.writeFile")
                .with("path", target.display().to_string())
                .detail(e.to_string())
        })?;
        extracted += 1;
    }

    if extracted == 0 {
        return Err(AppMessage::new("err.zapretEmptyArchive"));
    }
    Ok(())
}

async fn download_zapret_archive(dest: &str) -> Result<String, AppMessage> {
    let client = shared_http_client()?;
    let (tag, zip_url) = fetch_zapret_release(client).await?;
    let resp = client
        .get(&zip_url)
        .timeout(Duration::from_secs(180))
        .send()
        .await
        .map_err(|e| AppMessage::new("err.zapretDownload").detail(e.to_string()))?;
    let status = resp.status();
    if !status.is_success() {
        return Err(
            AppMessage::new("err.zapretHttp").with("status", status.as_u16() as u64),
        );
    }
    let bytes = resp
        .bytes()
        .await
        .map_err(|e| AppMessage::new("err.zapretArchiveLoad").detail(e.to_string()))?;
    extract_zapret_zip(&bytes, Path::new(dest))?;
    if detect_zapret_binary(dest).is_none() {
        return Err(AppMessage::new("err.zapretBinaryMissing").with("dir", dest.to_string()));
    }
    record_zapret_version(&tag);
    Ok(tag)
}

#[tauri::command]
pub async fn download_zapret_binary(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
) -> Result<String, AppMessage> {
    let dir = state.config.lock().unwrap().zapret_dir.clone();
    if *state.mode.lock().unwrap() == AppMode::Zapret {
        let _ = state.switch_mode(&app, AppMode::Off).await;
    }
    state.push_log(
        Some(&app),
        "engines",
        "info",
        AppMessage::new("log.downloadingZapret"),
    );
    let tag = download_zapret_archive(&dir).await?;
    state.push_log(
        Some(&app),
        "engines",
        "success",
        AppMessage::new("log.zapretInstalled")
            .with("tag", tag.clone())
            .with("dir", dir),
    );
    state.emit_status(&app);
    Ok(tag)
}

async fn download_tg_proxy_archive(dest: &Path) -> Result<String, AppMessage> {
    let client = shared_http_client()?;
    let (tag, url, digest) = fetch_tg_proxy_release(client).await?;
    let resp = client
        .get(&url)
        .timeout(Duration::from_secs(180))
        .send()
        .await
        .map_err(|e| AppMessage::new("err.tgProxyDownload").detail(e.to_string()))?;
    let status = resp.status();
    if !status.is_success() {
        return Err(AppMessage::new("err.tgProxyHttp")
            .with("status", status.as_u16() as u64));
    }
    let bytes = resp
        .bytes()
        .await
        .map_err(|e| AppMessage::new("err.tgProxyArchiveLoad").detail(e.to_string()))?;

    if let Some(expected) = digest {
        use sha2::Digest;
        let actual: String = sha2::Sha256::digest(&bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        if !actual.eq_ignore_ascii_case(&expected) {
            return Err(AppMessage::new("err.tgProxyIntegrity"));
        }
    }

    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(&bytes))
        .map_err(|e| AppMessage::new("err.tgProxyOpenArchive").detail(e.to_string()))?;
    let mut buf = Vec::new();
    let mut found = false;
    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| AppMessage::new("err.zipRead").detail(e.to_string()))?;
        if entry
            .name()
            .rsplit('/')
            .next()
            .is_some_and(|name| name.eq_ignore_ascii_case("tg-ws-proxy.exe"))
        {
            entry
                .read_to_end(&mut buf)
                .map_err(|e| AppMessage::new("err.tgProxyExtract").detail(e.to_string()))?;
            found = true;
            break;
        }
    }
    if !found || buf.len() < 100 * 1024 || &buf[..2] != b"MZ" {
        return Err(AppMessage::new("err.tgProxyBadExe"));
    }

    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).map_err(|e| {
            AppMessage::new("err.createDir")
                .with("path", parent.display().to_string())
                .detail(e.to_string())
        })?;
    }
    let staged = dest.with_file_name(format!("tg-ws-proxy-{}.exe", uuid::Uuid::new_v4()));
    fs::write(&staged, &buf).map_err(|e| {
        AppMessage::new("err.writeFile")
            .with("path", staged.display().to_string())
            .detail(e.to_string())
    })?;
    fs::rename(&staged, dest).map_err(|e| {
        let _ = fs::remove_file(&staged);
        AppMessage::new("err.writeFile")
            .with("path", dest.display().to_string())
            .detail(e.to_string())
    })?;
    record_tg_proxy_version(&tag);
    Ok(tag)
}

#[tauri::command]
pub async fn download_tg_proxy_binary(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
) -> Result<String, AppMessage> {
    install_tg_proxy_binary(app, state.inner()).await
}

pub async fn install_tg_proxy_binary(
    app: AppHandle,
    state: &Arc<AppState>,
) -> Result<String, AppMessage> {
    let was_running = {
        let mut mgr = state.tg_proxy.lock().await;
        let running = mgr.is_running();
        mgr.stop();
        running
    };
    state.push_log(
        Some(&app),
        "engines",
        "info",
        AppMessage::new("log.downloadingTgProxy"),
    );
    let dest = crate::storage::resolve_tg_proxy_path();
    let tag = download_tg_proxy_archive(&dest).await?;
    state.push_log(
        Some(&app),
        "engines",
        "success",
        AppMessage::new("log.tgProxyInstalled").with("tag", tag.clone()),
    );

    if was_running {
        let opts = state.config.lock().unwrap().tg_proxy_options.clone();
        let result = state.tg_proxy.lock().await.start(&opts).await;
        if let Err(e) = result {
            state.push_log(Some(&app), "tg-proxy", "error", e);
        }
    }
    state.emit_status(&app);
    Ok(tag)
}

pub async fn auto_update_tg_proxy(app: AppHandle, state: Arc<AppState>) {
    let client = match shared_http_client() {
        Ok(c) => c,
        Err(_) => return,
    };
    let Ok((tag, _, _)) = fetch_tg_proxy_release(client).await else {
        return;
    };
    let path = crate::storage::resolve_tg_proxy_path();
    let installed = crate::tg_proxy::read_tg_proxy_version(&path)
        .or_else(|| load_versions().tg_proxy.clone());
    if installed.as_deref() == Some(tag.as_str()) {
        return;
    }
    let _ = install_tg_proxy_binary(app, &state).await;
}
