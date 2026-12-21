use crate::i18n::AppMessage;
use crate::models::VpnProfile;
use crate::vpn::parser::{decode_b64_flexible, parse_subscription_body, percent_decode};
use std::time::Duration;
pub struct FetchedSubscription {
    pub title: Option<String>,
    pub profiles: Vec<VpnProfile>,
}

fn decode_profile_title_header(val: &str) -> Option<String> {
    let trimmed = val.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(b64) = trimmed.strip_prefix("base64:") {
        if let Ok(bytes) = decode_b64_flexible(b64) {
            if let Ok(s) = String::from_utf8(bytes) {
                let s = s.trim().to_string();
                if !s.is_empty() {
                    return Some(s);
                }
            }
        }
    }
    Some(percent_decode(trimmed))
}

fn is_placeholder_profile(profile: &VpnProfile) -> bool {
    let host = profile.server.trim().to_lowercase();
    if host.is_empty()
        || host == "0.0.0.0"
        || host == "127.0.0.1"
        || host == "::"
        || host == "::1"
        || host == "localhost"
        || profile.port <= 1
    {
        return true;
    }
    false
}

enum SingleFetchOutcome {
    Real(FetchedSubscription),
    Empty { max_devices: bool },
    HttpError(u16),
    NetworkError(AppMessage),
}

async fn fetch_subscription_once(
    client: &reqwest::Client,
    url: &str,
    ua: &str,
    device: &crate::win_sys::DeviceSubscriptionInfo,
    subscription_id: &str,
) -> SingleFetchOutcome {
    let mut resp = match client
        .get(url)
        .header(reqwest::header::USER_AGENT, ua)
        .header("x-hwid", &device.hwid)
        .header("x-device-os", &device.os)
        .header("x-ver-os", &device.os_version)
        .header("x-device-model", &device.device_model)
        .send()
        .await
    {
        Ok(r) => r,
        Err(e) => {
            return SingleFetchOutcome::NetworkError(
                AppMessage::new("err.subscriptionFetch").detail(e.without_url().to_string()),
            );
        }
    };

    if !resp.status().is_success() {
        return SingleFetchOutcome::HttpError(resp.status().as_u16());
    }

    let max_devices = resp
        .headers()
        .get("x-hwid-max-devices-reached")
        .and_then(|v| v.to_str().ok())
        .map(|v| v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);

    let title = resp
        .headers()
        .get("profile-title")
        .and_then(|v| v.to_str().ok())
        .and_then(decode_profile_title_header);

    const MAX_BODY: usize = 16 * 1024 * 1024;
    let mut body = Vec::new();
    if resp.content_length().is_some_and(|size| size > MAX_BODY as u64) {
        return SingleFetchOutcome::NetworkError(AppMessage::new("err.subscriptionTooLarge"));
    }
    loop {
        match resp.chunk().await {
            Ok(Some(chunk)) if body.len() + chunk.len() <= MAX_BODY => body.extend_from_slice(&chunk),
            Ok(Some(_)) => return SingleFetchOutcome::NetworkError(AppMessage::new("err.subscriptionTooLarge")),
            Ok(None) => break,
            Err(error) => return SingleFetchOutcome::NetworkError(
                AppMessage::new("err.subscriptionRead").detail(error.without_url().to_string()),
            ),
        }
    }

    let body = String::from_utf8_lossy(&body);
    let mut profiles = parse_subscription_body(&body, Some(subscription_id.to_string()));
    profiles.retain(|profile| !is_placeholder_profile(profile));
    if profiles.is_empty() || max_devices {
        SingleFetchOutcome::Empty { max_devices }
    } else {
        SingleFetchOutcome::Real(FetchedSubscription { title, profiles })
    }
}

fn http_error(code: u16) -> AppMessage {
    AppMessage::new("err.subscriptionHttp").with("status", code as u64)
}

pub async fn fetch_subscription(
    url: &str,
    subscription_id: String,
) -> Result<FetchedSubscription, AppMessage> {
    let device = std::sync::Arc::new(crate::win_sys::get_device_subscription_info());
    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(8))
        .timeout(Duration::from_secs(15))
        .build()
        .map_err(|e| AppMessage::new("err.httpClient").detail(e.to_string()))?;

    let mut last_error: Option<AppMessage> = None;
    let primary = fetch_subscription_once(&client, url, "Happ/2.4.0/windows", &device, &subscription_id).await;
    let mut had_empty = matches!(&primary, SingleFetchOutcome::Empty { .. });
    match primary {
        SingleFetchOutcome::Real(sub) => return Ok(sub),
        SingleFetchOutcome::Empty { max_devices: true } => return Err(AppMessage::new("err.subscriptionHwidLimit")),
        SingleFetchOutcome::HttpError(code) => last_error = Some(http_error(code)),
        SingleFetchOutcome::NetworkError(error) => last_error = Some(error),
        SingleFetchOutcome::Empty { .. } => {}
    }

    let fallback_uas = ["FlClash/0.8.80", "v2raytun/3.0.0", "HiddifyNext/2.5.0", "v2rayN/7.10", "sing-box/1.12.0"];
    let mut jobs = tokio::task::JoinSet::new();
    for ua in fallback_uas {
        let client = client.clone();
        let url = url.to_string();
        let device = device.clone();
        let sub_id = subscription_id.clone();
        jobs.spawn(async move { fetch_subscription_once(&client, &url, ua, &device, &sub_id).await });
    }

    let mut max_devices_reached = false;
    while let Some(outcome) = jobs.join_next().await {
        match outcome {
            Ok(SingleFetchOutcome::Real(sub)) => {
                jobs.abort_all();
                return Ok(sub);
            }
            Ok(SingleFetchOutcome::Empty { max_devices }) => {
                max_devices_reached |= max_devices;
                had_empty = true;
            }
            Ok(SingleFetchOutcome::HttpError(code)) => {
                last_error = Some(http_error(code));
            }
            Ok(SingleFetchOutcome::NetworkError(error)) => {
                if last_error.is_none() {
                    last_error = Some(error);
                }
            }
            Err(_) => {}
        }
    }
    if max_devices_reached {
        return Err(AppMessage::new("err.subscriptionHwidLimit"));
    }
    if !had_empty {
        if let Some(error) = last_error {
            return Err(error);
        }
    }
    Err(AppMessage::new("err.subscriptionNoSupportedServers"))
}
