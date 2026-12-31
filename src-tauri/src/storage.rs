use crate::i18n::AppMessage;
use crate::models::AppConfig;
use std::fs;
use std::path::PathBuf;

pub fn app_data_dir() -> PathBuf {
    let base = dirs::config_dir()
        .or_else(dirs::data_local_dir)
        .unwrap_or_else(|| PathBuf::from("."));
    let dir = base.join("GEEZA");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn log_file_path() -> PathBuf {
    let dir = app_data_dir().join("logs");
    let _ = fs::create_dir_all(&dir);
    dir.join("geeza.log")
}

pub fn append_log_line(source: &str, level: &str, text: &str) {
    use std::io::Write;
    use std::sync::{Mutex, OnceLock};

    const MAX_LOG_BYTES: u64 = 2 * 1024 * 1024;
    static LOG_LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    let _guard = LOG_LOCK.get_or_init(|| Mutex::new(())).lock().unwrap_or_else(|e| e.into_inner());

    let path = log_file_path();
    if let Ok(meta) = fs::metadata(&path) {
        if meta.len() >= MAX_LOG_BYTES {
            let old = path.with_file_name("geeza.log.old");
            let _ = fs::remove_file(&old);
            let _ = fs::rename(&path, &old);
        }
    }

    let ts = chrono::Local::now().format("%Y-%m-%d %H:%M:%S");
    let clean = text.replace('\r', " ").replace('\n', " | ");
    if let Ok(mut file) = fs::OpenOptions::new().create(true).append(true).open(&path) {
        let _ = writeln!(file, "[{ts}] [{source}] [{level}] {clean}");
    }
}

pub fn app_bin_dir() -> PathBuf {
    let dir = app_data_dir().join("bin");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn default_zapret_dir() -> PathBuf {
    app_data_dir().join("zapret")
}

pub fn config_file_path() -> PathBuf {
    app_data_dir().join("config.json")
}

pub fn sing_box_config_path() -> PathBuf {
    app_data_dir().join("sing-box-active.json")
}

pub fn resolve_sing_box_path(config: &AppConfig) -> PathBuf {
    if let Some(custom) = &config.sing_box_path {
        let trimmed = custom.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed);
        }
    }
    app_bin_dir().join("sing-box.exe")
}

pub fn resolve_tg_proxy_path() -> PathBuf {
    app_bin_dir().join("tg-ws-proxy.exe")
}

const DPAPI_MAGIC: &[u8] = b"GEEZA_DPAPI_V1\0";
#[cfg(windows)]
const DPAPI_ENTROPY: &[u8] = b"GEEZA-DPAPI-CONFIG-V1";

#[cfg(windows)]
fn dpapi_protect(plain: &[u8]) -> Result<Vec<u8>, String> {
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{
        CryptProtectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
    };

    let in_blob = CRYPT_INTEGER_BLOB {
        cbData: u32::try_from(plain.len()).map_err(|_| "config too large".to_string())?,
        pbData: plain.as_ptr() as *mut u8,
    };
    let entropy_blob = CRYPT_INTEGER_BLOB {
        cbData: DPAPI_ENTROPY.len() as u32,
        pbData: DPAPI_ENTROPY.as_ptr() as *mut u8,
    };
    let mut out_blob = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: std::ptr::null_mut(),
    };

    let ok = unsafe {
        CryptProtectData(
            &in_blob,
            std::ptr::null(),
            &entropy_blob,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out_blob,
        )
    };
    if ok == 0 || out_blob.pbData.is_null() {
        return Err(format!(
            "CryptProtectData failed: {}",
            std::io::Error::last_os_error()
        ));
    }

    let result =
        unsafe { std::slice::from_raw_parts(out_blob.pbData, out_blob.cbData as usize) }.to_vec();
    unsafe {
        LocalFree(out_blob.pbData as _);
    }
    Ok(result)
}

#[cfg(windows)]
fn dpapi_unprotect(cipher: &[u8]) -> Result<Vec<u8>, String> {
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{
        CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
    };

    let in_blob = CRYPT_INTEGER_BLOB {
        cbData: u32::try_from(cipher.len()).map_err(|_| "cipher too large".to_string())?,
        pbData: cipher.as_ptr() as *mut u8,
    };
    let entropy_blob = CRYPT_INTEGER_BLOB {
        cbData: DPAPI_ENTROPY.len() as u32,
        pbData: DPAPI_ENTROPY.as_ptr() as *mut u8,
    };
    let mut out_blob = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: std::ptr::null_mut(),
    };

    let ok = unsafe {
        CryptUnprotectData(
            &in_blob,
            std::ptr::null_mut(),
            &entropy_blob,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out_blob,
        )
    };
    if ok == 0 || out_blob.pbData.is_null() {
        return Err(format!(
            "CryptUnprotectData failed: {}",
            std::io::Error::last_os_error()
        ));
    }

    let result =
        unsafe { std::slice::from_raw_parts(out_blob.pbData, out_blob.cbData as usize) }.to_vec();
    unsafe {
        LocalFree(out_blob.pbData as _);
    }
    Ok(result)
}

#[cfg(not(windows))]
fn dpapi_protect(plain: &[u8]) -> Result<Vec<u8>, String> {
    Ok(plain.to_vec())
}

#[cfg(not(windows))]
fn dpapi_unprotect(cipher: &[u8]) -> Result<Vec<u8>, String> {
    Ok(cipher.to_vec())
}

pub fn load_config() -> AppConfig {
    let path = config_file_path();
    if let Ok(bytes) = fs::read(&path) {
        let (raw_opt, was_plaintext) = if let Some(cipher) = bytes.strip_prefix(DPAPI_MAGIC) {
            let plain = dpapi_unprotect(cipher)
                .ok()
                .and_then(|b| String::from_utf8(b).ok());
            (plain, false)
        } else {
            (String::from_utf8(bytes).ok(), true)
        };

        if let Some(raw) = raw_opt {
            if let Ok(mut cfg) = serde_json::from_str::<AppConfig>(&raw) {

                if !raw.contains("\"onboardingCompleted\"") {
                    cfg.onboarding_completed = true;
                }
                let mut needs_save = was_plaintext;
                if cfg.proxy_port == 0 {
                    cfg.proxy_port = 2080;
                }
                if !raw.contains("\"tgProxyOptions\"") {
                    if cfg.tg_proxy_port != 0 {
                        cfg.tg_proxy_options.port = cfg.tg_proxy_port;
                    }
                    if !cfg.tg_proxy_secret.trim().is_empty() {
                        cfg.tg_proxy_options.secret = cfg.tg_proxy_secret.clone();
                    }
                    needs_save = true;
                }

                let legacy_zapret = dirs::data_local_dir().map(|p| p.join("Zapret"));
                let is_legacy_default = legacy_zapret
                    .as_ref()
                    .is_some_and(|legacy| PathBuf::from(&cfg.zapret_dir) == *legacy && !legacy.exists());
                if cfg.routing.enabled
                    && (cfg.routing.actions.is_empty()
                        || crate::vpn::routing::validate(&cfg.routing).is_err())
                {
                    cfg.routing = crate::vpn::routing::settings_for_preset(
                        crate::models::RoutingPreset::Recommended,
                    );
                    needs_save = true;
                }
                if cfg.zapret_dir.trim().is_empty() || is_legacy_default {
                    cfg.zapret_dir = default_zapret_dir().to_string_lossy().to_string();
                    needs_save = true;
                }

                if !cfg.tg_proxy_defaults_migrated {
                    cfg.tg_proxy_defaults_migrated = true;
                    let o = &cfg.tg_proxy_options;
                    if !o.default_domains
                        && o.cf_domain.is_empty()
                        && o.cf_worker_domain.is_empty()
                        && o.pinned_upstream.is_empty()
                        && o.extra_args.is_empty()
                    {
                        cfg.tg_proxy_options.default_domains = true;
                    }
                    needs_save = true;
                }

                for p in &mut cfg.vpn_profiles {
                    p.latency_ms = None;
                }
                if needs_save {
                    let _ = save_config(&cfg);
                }
                return cfg;
            }
        }
    }
    let cfg = AppConfig::default();
    let _ = save_config(&cfg);
    cfg
}

pub fn save_config(config: &AppConfig) -> Result<(), AppMessage> {
    let path = config_file_path();
    let json = serde_json::to_string_pretty(config)
        .map_err(|e| AppMessage::new("err.configSerialize").detail(e.to_string()))?;
    let cipher = dpapi_protect(json.as_bytes()).map_err(|e| {
        AppMessage::new("err.configWrite")
            .with("path", path.display().to_string())
            .detail(e)
    })?;

    let mut payload = Vec::with_capacity(DPAPI_MAGIC.len() + cipher.len());
    payload.extend_from_slice(DPAPI_MAGIC);
    payload.extend_from_slice(&cipher);

    let write_res = atomic_write(&path, &payload);
    write_res.map_err(|e| {
        AppMessage::new("err.configWrite")
            .with("path", path.display().to_string())
            .detail(e.to_string())
    })
}

fn atomic_write(path: &std::path::Path, payload: &[u8]) -> std::io::Result<()> {
    let tmp_path = path.with_extension(format!("{}.tmp", uuid::Uuid::new_v4()));
    let write_res = (|| {
        use std::io::Write;
        let mut file = fs::OpenOptions::new().write(true).create_new(true).open(&tmp_path)?;
        file.write_all(payload)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&tmp_path, &path)
    })();
    let _ = fs::remove_file(&tmp_path);

    write_res
}
