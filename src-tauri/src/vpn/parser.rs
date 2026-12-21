use crate::i18n::AppMessage;
use crate::models::VpnProfile;
use base64::engine::general_purpose::{STANDARD, STANDARD_NO_PAD, URL_SAFE, URL_SAFE_NO_PAD};
use base64::Engine;
use serde_json::Value;
use std::collections::HashMap;
use url::Url;
use uuid::Uuid;

pub(crate) fn decode_b64_flexible(input: &str) -> Result<Vec<u8>, AppMessage> {
    let cleaned: String = input.chars().filter(|c| !c.is_whitespace()).collect();
    for engine in [&STANDARD, &STANDARD_NO_PAD, &URL_SAFE, &URL_SAFE_NO_PAD] {
        if let Ok(bytes) = engine.decode(&cleaned) {
            return Ok(bytes);
        }
    }

    let rem = cleaned.len() % 4;
    if rem != 0 {
        let padded = format!("{}{}", cleaned, "=".repeat(4 - rem));
        if let Ok(bytes) = STANDARD.decode(&padded) {
            return Ok(bytes);
        }
        if let Ok(bytes) = URL_SAFE.decode(&padded) {
            return Ok(bytes);
        }
    }
    Err(AppMessage::new("err.invalidBase64"))
}

pub(crate) fn percent_decode(s: &str) -> String {
    percent_encoding::percent_decode_str(s).decode_utf8_lossy().into_owned()
}

pub(crate) fn vmess_port(value: &Value) -> Result<u16, AppMessage> {
    let port = match value {
        Value::Number(number) => number.as_u64().and_then(|n| u16::try_from(n).ok()),
        Value::String(text) => text.parse::<u16>().ok(),
        Value::Null => Some(443),
        _ => None,
    };
    port.filter(|port| *port > 0).ok_or_else(|| AppMessage::new("err.vpnInvalidPort"))
}

pub(crate) fn query_map(url: &Url) -> HashMap<String, String> {
    url.query_pairs()
        .map(|(k, v)| (k.to_lowercase(), v.into_owned()))
        .collect()
}

fn parse_error(protocol: &str, e: impl std::fmt::Display) -> AppMessage {
    AppMessage::new("err.uriParse")
        .with("protocol", protocol.to_string())
        .detail(e.to_string())
}

pub fn parse_vpn_uri(
    raw: &str,
    subscription_id: Option<String>,
) -> Result<VpnProfile, AppMessage> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppMessage::new("err.emptyLink"));
    }

    let lower = trimmed.to_lowercase();
    if lower.starts_with("vless://") {
        let parsed = Url::parse(trimmed).map_err(|e| parse_error("vless", e))?;
        let server = parsed
            .host_str()
            .ok_or_else(|| AppMessage::new("err.serverMissing").with("protocol", "vless"))?
            .trim_matches(&['[', ']'][..])
            .to_string();
        let port = parsed.port().unwrap_or(443);
        let name = parsed
            .fragment()
            .map(percent_decode)
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| format!("VLESS {server}:{port}"));

        Ok(VpnProfile {
            id: Uuid::new_v4().to_string(),
            name,
            protocol: "vless".to_string(),
            server,
            port,
            raw_uri: trimmed.to_string(),
            subscription_id,
            latency_ms: None,
        })
    } else if lower.starts_with("vmess://") {
        let body = trimmed.get(8..).unwrap_or("");
        let decoded = decode_b64_flexible(body)?;
        let v: Value = serde_json::from_slice(&decoded)
            .map_err(|e| AppMessage::new("err.vmessJson").detail(e.to_string()))?;
        let server = v["add"]
            .as_str()
            .ok_or_else(|| AppMessage::new("err.serverMissing").with("protocol", "vmess"))?
            .to_string();
        let port = vmess_port(&v["port"])?;
        let name = v["ps"]
            .as_str()
            .filter(|s| !s.trim().is_empty())
            .map(|s| s.to_string())
            .unwrap_or_else(|| format!("VMess {server}:{port}"));

        Ok(VpnProfile {
            id: Uuid::new_v4().to_string(),
            name,
            protocol: "vmess".to_string(),
            server,
            port,
            raw_uri: trimmed.to_string(),
            subscription_id,
            latency_ms: None,
        })
    } else if lower.starts_with("trojan://") {
        let parsed = Url::parse(trimmed).map_err(|e| parse_error("trojan", e))?;
        let server = parsed
            .host_str()
            .ok_or_else(|| AppMessage::new("err.serverMissing").with("protocol", "trojan"))?
            .trim_matches(&['[', ']'][..])
            .to_string();
        let port = parsed.port().unwrap_or(443);
        let name = parsed
            .fragment()
            .map(percent_decode)
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| format!("Trojan {server}:{port}"));

        Ok(VpnProfile {
            id: Uuid::new_v4().to_string(),
            name,
            protocol: "trojan".to_string(),
            server,
            port,
            raw_uri: trimmed.to_string(),
            subscription_id,
            latency_ms: None,
        })
    } else if lower.starts_with("hysteria2://") || lower.starts_with("hy2://") {
        let normalized = if lower.starts_with("hy2://") {
            format!("hysteria2://{}", trimmed.get(6..).unwrap_or(""))
        } else {
            trimmed.to_string()
        };
        let parsed = Url::parse(&normalized).map_err(|e| parse_error("hysteria2", e))?;
        let server = parsed
            .host_str()
            .ok_or_else(|| AppMessage::new("err.serverMissing").with("protocol", "hysteria2"))?
            .trim_matches(&['[', ']'][..])
            .to_string();
        let port = parsed.port().unwrap_or(443);
        let name = parsed
            .fragment()
            .map(percent_decode)
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| format!("Hysteria2 {server}:{port}"));

        Ok(VpnProfile {
            id: Uuid::new_v4().to_string(),
            name,
            protocol: "hysteria2".to_string(),
            server,
            port,
            raw_uri: trimmed.to_string(),
            subscription_id,
            latency_ms: None,
        })
    } else if lower.starts_with("ss://") {
        let (server, port, name, _, _) = parse_ss_components(trimmed)?;
        Ok(VpnProfile {
            id: Uuid::new_v4().to_string(),
            name,
            protocol: "shadowsocks".to_string(),
            server,
            port,
            raw_uri: trimmed.to_string(),
            subscription_id,
            latency_ms: None,
        })
    } else {
        let sample = trimmed.split_once("://").map(|(scheme, _)| scheme).unwrap_or("?");
        Err(AppMessage::new("err.unsupportedProtocol").with("sample", sample.to_string()))
    }
}

pub(crate) fn parse_ss_components(
    uri: &str,
) -> Result<(String, u16, String, String, String), AppMessage> {
    let without_scheme = uri.get(5..).unwrap_or("");
    let (main_part, fragment) = match without_scheme.split_once('#') {
        Some((a, b)) => (a, Some(percent_decode(b))),
        None => (without_scheme, None),
    };
    let main_no_query = main_part.split('?').next().unwrap_or(main_part).trim_end_matches('/');

    let (method, password, host_port) = if let Some((userinfo, hp)) = main_no_query.rsplit_once('@') {
        let userinfo = percent_decode(userinfo);
        let decoded_userinfo = if userinfo.contains(':') {
            userinfo
        } else {
            String::from_utf8(decode_b64_flexible(&userinfo)?)
                .map_err(|_| AppMessage::new("err.ssInvalidUtf8"))?
        };
        let (m, p) = decoded_userinfo
            .split_once(':')
            .ok_or_else(|| AppMessage::new("err.ssInvalidCredentials"))?;
        (m.to_string(), p.to_string(), hp.to_string())
    } else {
        let full = String::from_utf8(decode_b64_flexible(main_no_query)?)
            .map_err(|_| AppMessage::new("err.ssInvalidUtf8"))?;
        let (cred, hp) = full
            .rsplit_once('@')
            .ok_or_else(|| AppMessage::new("err.ssMissingAt"))?;
        let (m, p) = cred
            .split_once(':')
            .ok_or_else(|| AppMessage::new("err.ssInvalidCredentials"))?;
        (m.to_string(), p.to_string(), hp.to_string())
    };

    let (server, port_str) = host_port
        .rsplit_once(':')
        .ok_or_else(|| AppMessage::new("err.ssPortMissing"))?;
    let server = server.trim_matches(|c| c == '[' || c == ']').to_string();
    let port = port_str.parse::<u16>().map_err(|_| {
        AppMessage::new("err.ssInvalidPort").with("port", port_str.to_string())
    })?;
    if server.is_empty() || port == 0 || method.is_empty() {
        return Err(AppMessage::new("err.ssInvalidCredentials"));
    }
    let name = fragment
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| format!("SS {server}:{port}"));

    Ok((server, port, name, method, password))
}

pub fn parse_multiple_uris(text: &str, subscription_id: Option<String>) -> Vec<VpnProfile> {
    let trimmed = text.trim();

    let source = if !trimmed.contains("://") {
        decode_b64_flexible(trimmed)
            .ok()
            .and_then(|b| String::from_utf8(b).ok())
            .unwrap_or_else(|| trimmed.to_string())
    } else {
        trimmed.to_string()
    };

    let mut out = Vec::new();
    for line in source.lines() {
        let l = line.trim();
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        if let Ok(profile) = parse_vpn_uri(l, subscription_id.clone()) {
            if super::validate_profile(&profile).is_ok() {
                out.push(profile);
            }
        }
    }
    out
}

fn parse_sing_box_json_outbounds(
    body: &str,
    subscription_id: Option<String>,
) -> Vec<VpnProfile> {
    let Ok(val) = serde_json::from_str::<Value>(body) else {
        return Vec::new();
    };
    let Some(outbounds) = val.get("outbounds").and_then(|v| v.as_array()) else {
        return Vec::new();
    };

    let skip_types = ["direct", "block", "dns", "selector", "urltest"];
    let mut profiles = Vec::new();

    for ob in outbounds {
        let Some(ob_type) = ob.get("type").and_then(|v| v.as_str()) else {
            continue;
        };
        let lower_type = ob_type.to_lowercase();
        if skip_types.contains(&lower_type.as_str()) {
            continue;
        }
        let server = ob
            .get("server")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        if server.is_empty() {
            continue;
        }
        let Ok(port) = vmess_port(&ob["server_port"]) else {
            continue;
        };
        let name = ob
            .get("tag")
            .and_then(|v| v.as_str())
            .filter(|s| !s.trim().is_empty())
            .map(|s| s.to_string())
            .unwrap_or_else(|| format!("{} {}:{}", ob_type.to_uppercase(), server, port));

        let Ok(raw_json) = serde_json::to_string(ob) else {
            continue;
        };

        let profile = VpnProfile {
            id: Uuid::new_v4().to_string(),
            name,
            protocol: lower_type,
            server,
            port,
            raw_uri: format!("singbox-json:{raw_json}"),
            subscription_id: subscription_id.clone(),
            latency_ms: None,
        };
        if super::validate_profile(&profile).is_ok() {
            profiles.push(profile);
        }
    }

    profiles
}

pub fn parse_subscription_body(body: &str, subscription_id: Option<String>) -> Vec<VpnProfile> {
    let trimmed = body.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }

    if trimmed.starts_with('{') {
        let json_profiles = parse_sing_box_json_outbounds(trimmed, subscription_id.clone());
        if !json_profiles.is_empty() {
            return json_profiles;
        }
    }

    let uri_profiles = parse_multiple_uris(trimmed, subscription_id.clone());
    if !uri_profiles.is_empty() {
        return uri_profiles;
    }

    if let Ok(bytes) = decode_b64_flexible(trimmed) {
        if let Ok(decoded) = String::from_utf8(bytes) {
            if decoded.trim().starts_with('{') {
                return parse_sing_box_json_outbounds(&decoded, subscription_id);
            }
        }
    }
    Vec::new()
}
