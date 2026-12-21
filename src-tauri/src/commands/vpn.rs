use crate::i18n::AppMessage;
use crate::models::{
    AppConfig, AppMode, RuntimeStatus, VpnProfile, VpnSubscription,
};
use crate::orchestrator::AppState;
use crate::storage::{resolve_sing_box_path, save_config};
use crate::vpn;
use chrono::Local;
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;
use tauri::{AppHandle, State};
use uuid::Uuid;
#[tauri::command]
pub async fn import_vpn_links(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    text: String,
) -> Result<AppConfig, AppMessage> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err(AppMessage::new("err.emptySubscriptionInput"));
    }

    let mut sub_urls = Vec::new();
    let mut direct_lines = Vec::new();

    for line in trimmed.lines() {
        let l = line.trim();
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        let lower = l.to_lowercase();
        if lower.starts_with("http://") || lower.starts_with("https://") {
            sub_urls.push(l.to_string());
        } else {
            direct_lines.push(l.to_string());
        }
    }

    let mut subscriptions = Vec::new();
    let mut imported = Vec::new();
    let mut urls = HashSet::new();
    for url in sub_urls {
        if !urls.insert(url.clone()) {
            continue;
        }
        let sub_id = Uuid::new_v4().to_string();
        let fetched = vpn::fetch_subscription(&url, sub_id.clone()).await?;
        let default_name = url::Url::parse(&url).ok()
            .and_then(|u| u.host_str().map(str::to_string))
            .unwrap_or_else(|| url.clone());
        let sub = VpnSubscription {
            id: sub_id,
            name: fetched.title.unwrap_or(default_name),
            url,
            updated_at: Some(Local::now().format("%d.%m.%Y %H:%M").to_string()),
            profile_count: fetched.profiles.len(),
        };
        subscriptions.push((sub, fetched.profiles));
    }
    if !direct_lines.is_empty() {
        imported = vpn::parse_subscription_body(&direct_lines.join("\n"), None);
    }
    if subscriptions.is_empty() && imported.is_empty() {
        return Err(AppMessage::new("err.noValidVpnLinks"));
    }
    let final_cfg = {
        let mut current = state.config.lock().unwrap();
        let mut cfg = current.clone();
        let mut added = 0usize;
        for (sub, profiles) in subscriptions {
            if cfg.subscriptions.iter().any(|existing| existing.url == sub.url) {
                continue;
            }
            added += profiles.len();
            cfg.subscriptions.push(sub);
            cfg.vpn_profiles.extend(profiles);
        }

        let mut manual_keys: HashSet<_> = cfg.vpn_profiles.iter()
            .filter(|p| p.subscription_id.is_none()).map(profile_key).collect();
        for profile in imported {
            if manual_keys.insert(profile_key(&profile)) {
                cfg.vpn_profiles.push(profile);
                added += 1;
            }
        }
        if cfg.selected_vpn_id.is_none() {
            cfg.selected_vpn_id = cfg.vpn_profiles.first().map(|p| p.id.clone());
        }
        save_config(&cfg)?;
        *current = cfg.clone();
        state.push_log(Some(&app), "vpn", "success", AppMessage::new("log.vpnProfilesImported").with("count", added as u64));
        cfg
    };
    state.emit_status(&app);
    Ok(final_cfg)
}

fn profile_key(profile: &VpnProfile) -> String {

    vpn::profile_identity(profile)
}

fn preserve_profile_ids(old: &[VpnProfile], new: &mut [VpnProfile]) {
    let mut previous: HashMap<String, VecDeque<&VpnProfile>> = HashMap::new();
    for profile in old {
        previous.entry(profile_key(profile)).or_default().push_back(profile);
    }
    for profile in new {
        if let Some(old) = previous.get_mut(&profile_key(profile)).and_then(VecDeque::pop_front) {
            profile.id = old.id.clone();
            profile.latency_ms = old.latency_ms;
        }
    }
}

#[tauri::command]
pub async fn refresh_vpn_subscription(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    subscription_id: String,
) -> Result<AppConfig, AppMessage> {
    let sub_url = {
        let cfg = state.config.lock().unwrap();
        cfg.subscriptions
            .iter()
            .find(|s| s.id == subscription_id)
            .map(|s| s.url.clone())
            .ok_or_else(|| AppMessage::new("err.subscriptionNotFound"))?
    };

    let mut fetched = vpn::fetch_subscription(&sub_url, subscription_id.clone()).await?;
    let count = fetched.profiles.len();

    let cloned = {
        let mut current = state.config.lock().unwrap();
        let mut cfg = current.clone();
        let sub = cfg.subscriptions.iter_mut().find(|sub| sub.id == subscription_id && sub.url == sub_url)
            .ok_or_else(|| AppMessage::new("err.subscriptionNotFound"))?;
        sub.updated_at = Some(Local::now().format("%d.%m.%Y %H:%M").to_string());
        sub.profile_count = count;
        if let Some(title) = fetched.title {
            sub.name = title;
        }

        let old: Vec<_> = cfg.vpn_profiles.iter()
            .filter(|p| p.subscription_id.as_deref() == Some(subscription_id.as_str()))
            .cloned().collect();
        preserve_profile_ids(&old, &mut fetched.profiles);
        cfg.vpn_profiles.retain(|p| p.subscription_id.as_deref() != Some(subscription_id.as_str()));
        let replacement = fetched.profiles.first().map(|p| p.id.clone());
        cfg.vpn_profiles.extend(fetched.profiles);
        if cfg.selected_vpn_id.as_ref().is_none_or(|id| !cfg.vpn_profiles.iter().any(|p| &p.id == id)) {
            cfg.selected_vpn_id = replacement.or_else(|| cfg.vpn_profiles.first().map(|p| p.id.clone()));
        }
        save_config(&cfg)?;
        *current = cfg.clone();
        cfg
    };

    state.push_log(
        Some(&app),
        "vpn",
        "info",
        AppMessage::new("log.subscriptionRefreshed").with("count", count as u64),
    );
    state.emit_status(&app);
    Ok(cloned)
}

#[tauri::command]
pub async fn delete_vpn_subscription(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    subscription_id: String,
) -> Result<AppConfig, AppMessage> {
    let _operation = state.switch_lock.lock().await;
    if state.active_subscription().as_deref() == Some(subscription_id.as_str()) {
        state.switch_mode_locked(&app, AppMode::Off).await?;
    }
    let cloned = {
        let mut current = state.config.lock().unwrap();
        let mut cfg = current.clone();
        cfg.subscriptions.retain(|s| s.id != subscription_id);
        cfg.vpn_profiles.retain(|p| p.subscription_id.as_deref() != Some(subscription_id.as_str()));
        if cfg.selected_vpn_id.as_ref().is_some_and(|id| !cfg.vpn_profiles.iter().any(|p| &p.id == id)) {
            cfg.selected_vpn_id = cfg.vpn_profiles.first().map(|p| p.id.clone());
        }
        save_config(&cfg)?;
        *current = cfg.clone();
        cfg
    };
    state.emit_status(&app);
    Ok(cloned)
}

#[tauri::command]
pub async fn select_vpn_profile(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    profile_id: String,
    reconnect_if_active: bool,
    connect: Option<bool>,
) -> Result<RuntimeStatus, AppMessage> {
    let _operation = state.switch_lock.lock().await;
    if state.silent_pause.load(std::sync::atomic::Ordering::SeqCst) ||
        state.test_running.load(std::sync::atomic::Ordering::SeqCst)
    {
        return Err(AppMessage::new("err.vpnOperationBusy"));
    }
    {
        let mut current = state.config.lock().unwrap();
        let mut cfg = current.clone();
        if !cfg.vpn_profiles.iter().any(|p| p.id == profile_id) {
            return Err(AppMessage::new("err.vpnProfileNotFound"));
        }
        cfg.selected_vpn_id = Some(profile_id);
        save_config(&cfg)?;
        *current = cfg;
    }
    let current = *state.mode.lock().unwrap();
    if connect.unwrap_or(false) || reconnect_if_active && current == AppMode::Vpn {
        return state.switch_mode_locked(&app, AppMode::Vpn).await;
    }
    Ok(state.emit_status(&app))
}

#[tauri::command]
pub async fn ping_all_vpn_profiles(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    profile_ids: Option<Vec<String>>,
) -> Result<Vec<VpnProfile>, AppMessage> {
    let (profiles, sb_path) = {
        let cfg = state.config.lock().unwrap();
        let filtered: Vec<VpnProfile> = match &profile_ids {
            Some(ids) => cfg
                .vpn_profiles
                .iter()
                .filter(|p| ids.iter().any(|id| id == &p.id))
                .cloned()
                .collect(),
            None => cfg.vpn_profiles.clone(),
        };
        (filtered, resolve_sing_box_path(&cfg))
    };

    let count = profiles.len();
    if count == 0 { return Ok(state.config.lock().unwrap().vpn_profiles.clone()); }
    if !sb_path.is_file() { return Err(AppMessage::new("err.singBoxMissing").with("path", sb_path.display().to_string())); }

    let paused_mode = state.pause_silently(&app, false).await?;
    let results = vpn::http_get_ping_profiles(&profiles, &sb_path).await;
    state.resume_silently(&app, paused_mode).await;

    let mut current = state.config.lock().unwrap();
    let mut cfg = current.clone();
    for (id, ms) in results {
        if let Some(p) = cfg.vpn_profiles.iter_mut().find(|x| x.id == id) {
            p.latency_ms = ms;
        }
    }
    save_config(&cfg)?;
    let updated = cfg.vpn_profiles.clone();
    *current = cfg;
    drop(current);

    state.push_log(
        Some(&app),
        "vpn",
        "info",
        AppMessage::new("log.vpnPingDone").with("count", count as u64),
    );
    Ok(updated)
}

#[tauri::command]
pub async fn download_sing_box_binary(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
) -> Result<String, AppMessage> {
    let dest = {
        let cfg = state.config.lock().unwrap();
        resolve_sing_box_path(&cfg)
    };
    if *state.mode.lock().unwrap() == AppMode::Vpn {
        state.switch_mode(&app, AppMode::Off).await?;
    }
    let _operation = state.switch_lock.lock().await;
    if *state.mode.lock().unwrap() == AppMode::Vpn || state.silent_pause.load(std::sync::atomic::Ordering::SeqCst) {
        return Err(AppMessage::new("err.vpnOperationBusy"));
    }
    state.push_log(
        Some(&app),
        "vpn",
        "info",
        AppMessage::new("log.downloadingSingBox"),
    );
    let raw_tag = vpn::download_sing_box(dest.clone()).await?;
    let tag = crate::engines::normalize_version(&raw_tag);
    crate::engines::record_sing_box_version(&tag);
    state.push_log(
        Some(&app),
        "vpn",
        "success",
        AppMessage::new("log.singBoxInstalled")
            .with("tag", tag.clone())
            .with("dir", dest.display().to_string()),
    );
    state.emit_status(&app);
    Ok(tag)
}
