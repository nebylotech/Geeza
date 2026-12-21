use crate::models::VpnProfile;
use crate::vpn::config::build_sing_box_outbound;
use crate::vpn::session::VpnController;
use serde_json::json;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

const MAX_PARALLEL_PROBES: usize = 16;
const MAX_BATCH: usize = 64;

pub async fn http_get_ping_profiles(
    profiles: &[VpnProfile],
    sing_box_path: &Path,
) -> Vec<(String, Option<u64>)> {
    let mut results = HashMap::new();
    if sing_box_path.is_file() {
        let mut batches: Vec<_> = profiles.chunks(MAX_BATCH).collect();
        while let Some(batch) = batches.pop() {
            if let Some(measured) = ping_batch(batch, sing_box_path).await {
                results.extend(measured);
            } else if batch.len() > 1 {

                let (left, right) = batch.split_at(batch.len() / 2);
                batches.push(right);
                batches.push(left);
            }
        }
    }
    profiles
        .iter()
        .map(|profile| {
            (
                profile.id.clone(),
                results.get(&profile.id).copied().flatten(),
            )
        })
        .collect()
}

struct TemporaryConfig(PathBuf);
impl Drop for TemporaryConfig {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

async fn ping_batch(
    profiles: &[VpnProfile],
    sing_box_path: &Path,
) -> Option<Vec<(String, Option<u64>)>> {
    let mut outbounds = Vec::new();
    let mut tags = Vec::new();
    for (index, profile) in profiles.iter().enumerate() {
        if let Ok(mut outbound) = build_sing_box_outbound(profile) {
            let tag = format!("p-{index}");
            outbound["tag"] = json!(tag);
            outbounds.push(outbound);
            tags.push((profile.id.clone(), tag));
        }
    }
    if tags.is_empty() {
        return Some(Vec::new());
    }

    let controller = VpnController::new().ok()?;
    outbounds.push(json!({ "type": "direct", "tag": "direct" }));
    let config = json!({
        "log": { "level": "error" },
        "dns": { "servers": [{ "tag": "local", "type": "local" }] },
        "outbounds": outbounds,
        "route": { "default_domain_resolver": "local", "final": "direct", "auto_detect_interface": true },
        "experimental": { "clash_api": controller.config() }
    });
    let config_path = TemporaryConfig(
        std::env::temp_dir().join(format!("geeza-ping-{}.json", uuid::Uuid::new_v4())),
    );
    std::fs::write(&config_path.0, serde_json::to_vec(&config).ok()?).ok()?;

    let mut command =
        crate::win_sys::hidden_tokio_command(sing_box_path.to_string_lossy().as_ref());
    command
        .args(["run", "-c", &config_path.0.to_string_lossy()])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .kill_on_drop(true);
    let mut child = command.spawn().ok()?;
    if let Some(pid) = child.id() {
        crate::win_sys::attach_child_kill_on_exit(pid);
    }
    let deadline = tokio::time::Instant::now() + Duration::from_secs(8);
    loop {
        if child.try_wait().ok()?.is_some() || tokio::time::Instant::now() >= deadline {
            let _ = child.kill().await;
            let _ = child.wait().await;
            return None;
        }
        if controller.ready().await {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }

    let limiter = std::sync::Arc::new(Semaphore::new(MAX_PARALLEL_PROBES));
    let mut jobs = JoinSet::new();
    for (id, tag) in tags {
        let controller = controller.clone();
        let limiter = limiter.clone();
        jobs.spawn(async move {
            let _permit = limiter.acquire_owned().await.ok()?;
            Some((id, controller.probe_delay(&tag).await))
        });
    }

    let mut results = Vec::new();
    while let Some(result) = jobs.join_next().await {
        if let Ok(Some(result)) = result {
            results.push(result);
        }
    }
    let _ = child.kill().await;
    let _ = child.wait().await;
    Some(results)
}
