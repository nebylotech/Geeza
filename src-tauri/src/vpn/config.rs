use crate::i18n::AppMessage;
use crate::models::{RoutingFallback, RoutingSettings, VpnMode, VpnProfile};
use crate::vpn::session::VpnController;
use crate::vpn::parser::{decode_b64_flexible, parse_ss_components, percent_decode, query_map, vmess_port};
use serde_json::{json, Value};
use std::collections::HashMap;
use url::Url;
fn build_tls_from_query(q: &HashMap<String, String>, server: &str, default_tls: bool) -> Option<Value> {
    let security = q
        .get("security")
        .map(|s| s.to_lowercase())
        .unwrap_or_else(|| if default_tls { "tls".to_string() } else { "none".to_string() });

    if security == "none" || security.is_empty() {
        return None;
    }

    let sni = q
        .get("sni")
        .filter(|s| !s.is_empty())
        .cloned()
        .unwrap_or_else(|| server.to_string());

    let insecure = q
        .get("allowinsecure")
        .or_else(|| q.get("insecure"))
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);

    let mut tls = json!({
        "enabled": true,
        "server_name": sni,
        "insecure": insecure
    });

    if let Some(alpn) = q.get("alpn").filter(|s| !s.is_empty()) {
        let list: Vec<String> = alpn
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        if !list.is_empty() {
            tls["alpn"] = json!(list);
        }
    }

    if let Some(fp) = q.get("fp").filter(|s| !s.is_empty()) {
        tls["utls"] = json!({
            "enabled": true,
            "fingerprint": fp
        });
    } else if security == "reality" {
        tls["utls"] = json!({
            "enabled": true,
            "fingerprint": "chrome"
        });
    }

    if security == "reality" {
        let pbk = q.get("pbk").cloned().unwrap_or_default();
        let sid = q.get("sid").cloned().unwrap_or_default();
        tls["reality"] = json!({
            "enabled": true,
            "public_key": pbk,
            "short_id": sid
        });
    }

    Some(tls)
}

fn build_transport_from_query(q: &HashMap<String, String>) -> Result<Option<Value>, AppMessage> {
    let net_type = q
        .get("type")
        .or_else(|| q.get("net"))
        .map(|s| s.to_lowercase())
        .unwrap_or_else(|| "tcp".to_string());

    Ok(match net_type.as_str() {
        "ws" => {
            let path = q
                .get("path")
                .cloned()
                .filter(|p| !p.is_empty())
                .unwrap_or_else(|| "/".to_string());
            let mut obj = json!({
                "type": "ws",
                "path": path
            });
            if let Some(host) = q.get("host").filter(|s| !s.is_empty()) {
                obj["headers"] = json!({ "Host": host });
            }
            Some(obj)
        }
        "grpc" => {
            let svc = q
                .get("servicename")
                .or_else(|| q.get("path"))
                .cloned()
                .unwrap_or_default();
            Some(json!({
                "type": "grpc",
                "service_name": svc
            }))
        }
        "httpupgrade" => {
            let path = q
                .get("path")
                .cloned()
                .filter(|p| !p.is_empty())
                .unwrap_or_else(|| "/".to_string());
            let mut obj = json!({
                "type": "httpupgrade",
                "path": path
            });
            if let Some(host) = q.get("host").filter(|s| !s.is_empty()) {
                obj["host"] = json!(host);
            }
            Some(obj)
        }
        "http" | "h2" => {
            let path = q
                .get("path")
                .cloned()
                .filter(|p| !p.is_empty())
                .unwrap_or_else(|| "/".to_string());
            let mut obj = json!({
                "type": "http",
                "path": path
            });
            if let Some(host) = q.get("host").filter(|s| !s.is_empty()) {
                obj["host"] = json!([host]);
            }
            Some(obj)
        }
        "quic" => Some(json!({ "type": "quic" })),
        "tcp" | "raw" | "" => {
            if q.get("headertype").is_some_and(|header| !header.is_empty() && header != "none") {
                return Err(AppMessage::new("err.unsupportedTransport").with("transport", "tcp header"));
            }
            None
        }
        _ => return Err(AppMessage::new("err.unsupportedTransport").with("transport", net_type)),
    })
}

pub fn build_sing_box_outbound(profile: &VpnProfile) -> Result<Value, AppMessage> {
    if profile.port == 0 || profile.server.trim().is_empty() {
        return Err(AppMessage::new("err.vpnInvalidPort"));
    }
    let raw = profile.raw_uri.trim();
    if let Some(json_str) = raw.strip_prefix("singbox-json:") {
        let mut val: Value = serde_json::from_str(json_str)
            .map_err(|e| AppMessage::new("err.embeddedJsonInvalid").detail(e.to_string()))?;
        if let Some(obj) = val.as_object_mut() {
            obj.insert("tag".to_string(), json!("proxy"));
            obj.remove("domain_strategy");
            if let Some(detour) = obj.get("detour").and_then(|d| d.as_str()) {
                if detour != "direct" {
                    obj.remove("detour");
                }
            }
        }
        return Ok(val);
    }
    let lower = raw.to_lowercase();

    if lower.starts_with("vless://") {
        let parsed = Url::parse(raw)
            .map_err(|e| AppMessage::new("err.uriParse").with("protocol", "vless").detail(e.to_string()))?;
        let uuid = percent_decode(parsed.username());
        uuid::Uuid::parse_str(&uuid).map_err(|_| AppMessage::new("err.vpnInvalidUuid"))?;
        let server = parsed
            .host_str()
            .ok_or_else(|| AppMessage::new("err.serverMissing").with("protocol", "vless"))?
            .trim_matches(&['[', ']'][..])
            .to_string();
        let port = parsed.port().unwrap_or(443);
        let q = query_map(&parsed);

        let mut out = json!({
            "type": "vless",
            "tag": "proxy",
            "server": server,
            "server_port": port,
            "uuid": uuid
        });

        if let Some(flow) = q.get("flow").filter(|s| !s.is_empty()) {
            out["flow"] = json!(flow);
        }
        if let Some(tls) = build_tls_from_query(&q, &server, false) {
            out["tls"] = tls;
        }
        if let Some(tr) = build_transport_from_query(&q)? {
            out["transport"] = tr;
        }
        Ok(out)
    } else if lower.starts_with("vmess://") {
        let decoded = decode_b64_flexible(&raw[8..])?;
        let v: Value = serde_json::from_slice(&decoded)
            .map_err(|e| AppMessage::new("err.vmessJson").detail(e.to_string()))?;

        let server = v["add"]
            .as_str()
            .ok_or_else(|| AppMessage::new("err.vmessMissingAdd"))?
            .to_string();
        let port = vmess_port(&v["port"])?;
        let uuid = v["id"]
            .as_str()
            .ok_or_else(|| AppMessage::new("err.vmessMissingId"))?
            .to_string();
        uuid::Uuid::parse_str(&uuid).map_err(|_| AppMessage::new("err.vpnInvalidUuid"))?;
        let aid = match &v["aid"] {
            Value::Number(n) => n.as_u64().unwrap_or(0),
            Value::String(s) => s.parse::<u64>().unwrap_or(0),
            _ => 0,
        };
        let scy = v["scy"]
            .as_str()
            .filter(|s| !s.is_empty())
            .unwrap_or("auto");

        let mut out = json!({
            "type": "vmess",
            "tag": "proxy",
            "server": server,
            "server_port": port,
            "uuid": uuid,
            "alter_id": aid,
            "security": scy
        });

        let tls_flag = v["tls"].as_str().unwrap_or("");
        if tls_flag.eq_ignore_ascii_case("tls") {
            let sni = v["sni"]
                .as_str()
                .or_else(|| v["host"].as_str())
                .filter(|s| !s.is_empty())
                .unwrap_or(&server);
            out["tls"] = json!({
                "enabled": true,
                "server_name": sni,
                "utls": { "enabled": true, "fingerprint": "chrome" }
            });
        }

        let mut q = HashMap::new();
        if let Some(net) = v["net"].as_str() {
            q.insert("type".to_string(), net.to_string());
        }
        if let Some(path) = v["path"].as_str() {
            q.insert("path".to_string(), path.to_string());
        }
        if let Some(host) = v["host"].as_str() {
            q.insert("host".to_string(), host.to_string());
        }
        if let Some(tr) = build_transport_from_query(&q)? {
            out["transport"] = tr;
        }
        Ok(out)
    } else if lower.starts_with("trojan://") {
        let parsed = Url::parse(raw)
            .map_err(|e| AppMessage::new("err.uriParse").with("protocol", "trojan").detail(e.to_string()))?;
        let password = percent_decode(parsed.username());
        let server = parsed
            .host_str()
            .ok_or_else(|| AppMessage::new("err.serverMissing").with("protocol", "trojan"))?
            .trim_matches(&['[', ']'][..])
            .to_string();
        let port = parsed.port().unwrap_or(443);
        let q = query_map(&parsed);

        let mut out = json!({
            "type": "trojan",
            "tag": "proxy",
            "server": server,
            "server_port": port,
            "password": password
        });

        if let Some(tls) = build_tls_from_query(&q, &server, true) {
            out["tls"] = tls;
        }
        if let Some(tr) = build_transport_from_query(&q)? {
            out["transport"] = tr;
        }
        Ok(out)
    } else if lower.starts_with("hysteria2://") || lower.starts_with("hy2://") {
        let normalized = if lower.starts_with("hy2://") {
            format!("hysteria2://{}", &raw[6..])
        } else {
            raw.to_string()
        };
        let parsed = Url::parse(&normalized).map_err(|e| {
            AppMessage::new("err.uriParse")
                .with("protocol", "hysteria2")
                .detail(e.to_string())
        })?;
        let mut password = percent_decode(parsed.username());
        if let Some(part) = parsed.password() {
            password.push(':');
            password.push_str(&percent_decode(part));
        }
        let server = parsed
            .host_str()
            .ok_or_else(|| AppMessage::new("err.serverMissing").with("protocol", "hysteria2"))?
            .trim_matches(&['[', ']'][..])
            .to_string();
        let port = parsed.port().unwrap_or(443);
        let q = query_map(&parsed);

        let sni = q
            .get("sni")
            .filter(|s| !s.is_empty())
            .cloned()
            .unwrap_or_else(|| server.clone());
        let insecure = q
            .get("insecure")
            .or_else(|| q.get("allowinsecure"))
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);

        let mut out = json!({
            "type": "hysteria2",
            "tag": "proxy",
            "server": server,
            "server_port": port,
            "password": password,
            "tls": {
                "enabled": true,
                "server_name": sni,
                "insecure": insecure
            }
        });

        if let Some(obfs) = q.get("obfs").filter(|s| !s.is_empty() && *s != "none") {
            let obfs_pw = q.get("obfs-password").cloned().unwrap_or_default();
            out["obfs"] = json!({
                "type": obfs,
                "password": obfs_pw
            });
        }

        Ok(out)
    } else if lower.starts_with("ss://") {
        let (server, port, _, method, password) = parse_ss_components(raw)?;
        let mut outbound = json!({
            "type": "shadowsocks", "tag": "proxy", "server": server,
            "server_port": port, "method": method, "password": password
        });
        if let Some(query) = raw.split('#').next().and_then(|link| link.split_once('?')).map(|(_, query)| query) {
            for (key, value) in url::form_urlencoded::parse(query.as_bytes()) {
                if key == "plugin" {
                    let (name, opts) = value.split_once(';').unwrap_or((&value, ""));
                    let name = if name == "simple-obfs" { "obfs-local" } else { name };
                    if !matches!(name, "obfs-local" | "v2ray-plugin") {
                        return Err(AppMessage::new("err.unsupportedTransport").with("transport", name.to_string()));
                    }
                    outbound["plugin"] = json!(name);
                    outbound["plugin_opts"] = json!(opts);
                }
            }
        }
        Ok(outbound)
    } else {
        Err(AppMessage::new("err.unsupportedVpnProtocol").with("protocol", profile.protocol.clone()))
    }
}

pub fn generate_sing_box_config(
    profile: &VpnProfile,
    vpn_mode: VpnMode,
    proxy_port: u16,
    routing_settings: &RoutingSettings,
    controller: &VpnController,
) -> Result<String, AppMessage> {
    let outbound = build_sing_box_outbound(profile)?;

    let local_domains = ["localhost", "local", "lan", "home.arpa"];
    let local_cidrs = [
        "127.0.0.0/8",
        "::1/128",
        "10.0.0.0/8",
        "172.16.0.0/12",
        "192.168.0.0/16",
        "169.254.0.0/16",
    ];

    let mut route_rules = vec![
        json!({ "action": "sniff" }),
        json!({ "protocol": "dns", "action": "hijack-dns" }),
        json!({ "domain_suffix": local_domains, "action": "route", "outbound": "direct" }),
        json!({ "ip_is_private": true, "action": "route", "outbound": "direct" }),
        json!({ "ip_cidr": local_cidrs, "action": "route", "outbound": "direct" }),
    ];

    let mut dns_rules = vec![
        json!({ "domain_suffix": local_domains, "action": "route", "server": "local" }),
    ];

    let routing = crate::vpn::routing::build(routing_settings);
    route_rules.extend(routing.route);
    dns_rules.extend(routing.dns);

    let mut inbounds = vec![json!({
        "type": "mixed",
        "tag": "mixed-in",
        "listen": "127.0.0.1",
        "listen_port": proxy_port
    })];

    if vpn_mode == VpnMode::Tun {
        inbounds.insert(
            0,
            json!({
                "type": "tun",
                "tag": "tun-in",
                "interface_name": "GEEZA-TUN",
                "address": ["172.19.0.1/30"],
                "auto_route": true,
                "strict_route": true,
                "route_exclude_address": local_cidrs,
                "stack": "mixed"
            }),
        );
    }

    let mut config = json!({
        "log": {
            "level": "info",
            "timestamp": true
        },
        "dns": {
            "servers": [
                {
                    "tag": "remote",
                    "type": "https",
                    "server": "1.1.1.1",
                    "detour": "proxy"
                },
                {
                    "tag": "local",
                    "type": "local"
                }
            ],
            "strategy": "ipv4_only",
            "final": "remote"
        },
        "inbounds": inbounds,
        "outbounds": [
            outbound,
            {
                "type": "direct",
                "tag": "direct"
            }
        ],
        "experimental": { "clash_api": controller.config() },
        "route": {
            "auto_detect_interface": true,
            "default_domain_resolver": "local",
            "rules": route_rules,
            "final": "proxy"
        }
    });

    if routing_settings.enabled && routing_settings.fallback == RoutingFallback::Direct {
        config["route"]["final"] = json!("direct");
        config["dns"]["final"] = json!("local");
    }

    if !routing.sets.is_empty() {
        config["route"]["rule_set"] = json!(routing.sets);
        config["experimental"]["cache_file"] = json!({
            "enabled": true,
            "path": crate::storage::app_data_dir().join("routing-cache.db")
        });
    }
    config["dns"]["rules"] = json!(dns_rules);

    serde_json::to_string_pretty(&config)
        .map_err(|e| AppMessage::new("err.singBoxConfigSerialize").detail(e.to_string()))
}
