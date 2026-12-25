use crate::i18n::AppMessage;
use crate::models::{RoutingAction, RoutingFallback, RoutingPreset, RoutingSettings};
use serde_json::{json, Value};
use std::net::IpAddr;
use url::Url;

const SAGERNET_GEOSITE: &str = "https://raw.githubusercontent.com/SagerNet/sing-geosite/rule-set";
const SAGERNET_GEOIP: &str = "https://raw.githubusercontent.com/SagerNet/sing-geoip/rule-set";
const LEGIZ_BASE: &str = "https://raw.githubusercontent.com/legiz-ru/sb-rule-sets/main";
const METACUBEX_GEOIP: &str = "https://raw.githubusercontent.com/MetaCubeX/meta-rules-dat/sing/geo/geoip";

#[derive(Clone, Copy, PartialEq, Eq)]
enum RuleKind {
    Geosite,
    Geoip,
}

#[derive(Clone, Copy)]
enum RuleSource {
    SagerNetSite(&'static str),
    SagerNetIp(&'static str),
    MetaCubeXIp(&'static str),
    Legiz(&'static str),
}

struct Rule {
    id: &'static str,
    kind: RuleKind,
    source: RuleSource,
    recommended: RoutingAction,
}

impl Rule {
    fn id(&self) -> String {
        self.id.to_string()
    }

    fn url(&self) -> String {
        match self.source {
            RuleSource::SagerNetSite(name) => format!("{SAGERNET_GEOSITE}/geosite-{name}.srs"),
            RuleSource::SagerNetIp(name) => format!("{SAGERNET_GEOIP}/geoip-{name}.srs"),
            RuleSource::MetaCubeXIp(name) => format!("{METACUBEX_GEOIP}/{name}.srs"),
            RuleSource::Legiz(file) => format!("{LEGIZ_BASE}/{file}"),
        }
    }
}

use RoutingAction::{Block, Direct, Off, Proxy};
use RuleKind::{Geoip, Geosite};

const RULES: &[Rule] = &[
    Rule {
        id: "geosite-category-ru",
        kind: Geosite,
        source: RuleSource::SagerNetSite("category-ru"),
        recommended: Direct,
    },
    Rule {
        id: "legiz-inside-ru",
        kind: Geosite,
        source: RuleSource::Legiz("itdoginfo-inside-russia.srs"),
        recommended: Direct,
    },
    Rule {
        id: "legiz-ru-bundle",
        kind: Geosite,
        source: RuleSource::Legiz("ru-bundle.srs"),
        recommended: Proxy,
    },
    Rule {
        id: "geosite-private",
        kind: Geosite,
        source: RuleSource::SagerNetSite("private"),
        recommended: Direct,
    },
    Rule {
        id: "geosite-apple",
        kind: Geosite,
        source: RuleSource::SagerNetSite("apple"),
        recommended: Direct,
    },
    Rule {
        id: "geosite-microsoft",
        kind: Geosite,
        source: RuleSource::SagerNetSite("microsoft"),
        recommended: Direct,
    },
    Rule {
        id: "geosite-google-play",
        kind: Geosite,
        source: RuleSource::SagerNetSite("google-play"),
        recommended: Proxy,
    },
    Rule {
        id: "geosite-google-deepmind",
        kind: Geosite,
        source: RuleSource::SagerNetSite("google-deepmind"),
        recommended: Proxy,
    },
    Rule {
        id: "geosite-github",
        kind: Geosite,
        source: RuleSource::SagerNetSite("github"),
        recommended: Proxy,
    },
    Rule {
        id: "geosite-telegram",
        kind: Geosite,
        source: RuleSource::SagerNetSite("telegram"),
        recommended: Proxy,
    },
    Rule {
        id: "geosite-youtube",
        kind: Geosite,
        source: RuleSource::SagerNetSite("youtube"),
        recommended: Proxy,
    },
    Rule {
        id: "geosite-twitch",
        kind: Geosite,
        source: RuleSource::SagerNetSite("twitch"),
        recommended: Direct,
    },
    Rule {
        id: "geosite-pinterest",
        kind: Geosite,
        source: RuleSource::SagerNetSite("pinterest"),
        recommended: Direct,
    },
    Rule {
        id: "geosite-steam",
        kind: Geosite,
        source: RuleSource::SagerNetSite("steam"),
        recommended: Direct,
    },
    Rule {
        id: "geosite-epicgames",
        kind: Geosite,
        source: RuleSource::SagerNetSite("epicgames"),
        recommended: Direct,
    },
    Rule {
        id: "geosite-riot",
        kind: Geosite,
        source: RuleSource::SagerNetSite("riot"),
        recommended: Direct,
    },
    Rule {
        id: "geosite-category-games",
        kind: Geosite,
        source: RuleSource::SagerNetSite("category-games"),
        recommended: Direct,
    },
    Rule {
        id: "geosite-category-ads-all",
        kind: Geosite,
        source: RuleSource::SagerNetSite("category-ads-all"),
        recommended: Block,
    },
    Rule {
        id: "legiz-torrent-clients",
        kind: Geosite,
        source: RuleSource::Legiz("torrent-clients.srs"),
        recommended: Direct,
    },
    Rule {
        id: "geoip-ru",
        kind: Geoip,
        source: RuleSource::SagerNetIp("ru"),
        recommended: Direct,
    },
    Rule {
        id: "geoip-telegram",
        kind: Geoip,
        source: RuleSource::MetaCubeXIp("telegram"),
        recommended: Proxy,
    },
];

pub fn settings_for_preset(preset: RoutingPreset) -> RoutingSettings {
    match preset {
        RoutingPreset::Recommended => RoutingSettings {
            enabled: true,
            fallback: RoutingFallback::Proxy,
            actions: RULES.iter().map(|rule| (rule.id(), rule.recommended)).collect(),
            bypass_domains: Vec::new(),
            bypass_ips: Vec::new(),
            bypass_apps: Vec::new(),
            dns_preset: "cloudflare".to_string(),
            custom_dns: String::new(),
        },
        RoutingPreset::AllVpn => RoutingSettings {
            dns_preset: "cloudflare".to_string(),
            ..RoutingSettings::default()
        },
    }
}

pub fn build_remote_dns_server(settings: &RoutingSettings) -> Result<Value, AppMessage> {
    let preset = settings.dns_preset.trim().to_lowercase();
    let endpoint = match preset.as_str() {
        "" | "cloudflare" => "https://1.1.1.1/dns-query",
        "google" => "https://dns.google/dns-query",
        "dns-ai" => "https://dns.dns-ai.ru/dns-query",
        "malw" => "https://dns.malw.link/dns-query",
        "comss" => "https://dns.comss.one/dns-query",
        "custom" => settings.custom_dns.trim(),
        _ => return Err(AppMessage::new("err.routingInvalidDns").with("value", settings.dns_preset.clone())),
    };
    if endpoint.is_empty() {
        return Err(AppMessage::new("err.routingInvalidDns").with("value", endpoint.to_string()));
    }
    parse_dns_endpoint(endpoint)
}

fn parse_dns_endpoint(raw: &str) -> Result<Value, AppMessage> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppMessage::new("err.routingInvalidDns").with("value", raw.to_string()));
    }

    if let Ok(ip) = trimmed.parse::<IpAddr>() {
        return Ok(json!({
            "tag": "remote",
            "type": "udp",
            "server": ip.to_string(),
            "detour": "proxy"
        }));
    }

    let normalized = if trimmed.contains("://") {
        trimmed.to_string()
    } else if trimmed.starts_with('[') || trimmed.contains('.') {
        format!("udp://{trimmed}")
    } else {
        return Err(AppMessage::new("err.routingInvalidDns").with("value", raw.to_string()));
    };

    let url = Url::parse(&normalized)
        .map_err(|_| AppMessage::new("err.routingInvalidDns").with("value", raw.to_string()))?;
    let host = url
        .host_str()
        .map(|h| h.trim_matches(&['[', ']'][..]).to_string())
        .filter(|h| !h.is_empty())
        .ok_or_else(|| AppMessage::new("err.routingInvalidDns").with("value", raw.to_string()))?;
    let is_ip = host.parse::<IpAddr>().is_ok();

    let dns_type = match url.scheme() {
        "https" => "https",
        "tls" => "tls",
        "quic" => "quic",
        "udp" => "udp",
        _ => return Err(AppMessage::new("err.routingInvalidDns").with("value", raw.to_string())),
    };

    let mut obj = json!({
        "tag": "remote",
        "type": dns_type,
        "server": host,
        "detour": "proxy"
    });
    if let Some(port) = url.port() {
        obj["server_port"] = json!(port);
    }
    if dns_type == "https" {
        let path = url.path();
        if !path.is_empty() && path != "/" {
            obj["path"] = json!(path);
        }
    }
    if !is_ip {
        obj["domain_resolver"] = json!("local");
    }
    Ok(obj)
}

fn clean_entry(raw: &str) -> String {
    raw.trim()
        .trim_matches(|c| c == '"' || c == '\'')
        .trim()
        .to_string()
}

pub fn normalize_domain(raw: &str) -> String {
    let mut s = clean_entry(raw).to_lowercase();
    if let Some(rest) = s.strip_prefix("https://").or_else(|| s.strip_prefix("http://")) {
        s = rest.to_string();
    }
    if let Some((host, _)) = s.split_once(['/', '?', '#']) {
        s = host.to_string();
    }
    if let Some((host, port)) = s.rsplit_once(':') {
        if !host.contains(':') && port.chars().all(|c| c.is_ascii_digit()) {
            s = host.to_string();
        }
    }
    s.trim_start_matches("*.")
        .trim_start_matches('.')
        .trim_end_matches('.')
        .to_string()
}

pub fn normalize_ip_cidr(raw: &str) -> Option<String> {
    let s = clean_entry(raw);
    if s.is_empty() {
        return None;
    }
    if let Some((addr_s, prefix_s)) = s.split_once('/') {
        let addr: IpAddr = addr_s.trim().parse().ok()?;
        let prefix: u8 = prefix_s.trim().parse().ok()?;
        let max = match addr {
            IpAddr::V4(_) => 32,
            IpAddr::V6(_) => 128,
        };
        if prefix > max {
            return None;
        }
        Some(format!("{addr}/{prefix}"))
    } else {
        let addr: IpAddr = s.parse().ok()?;
        let max = match addr {
            IpAddr::V4(_) => 32,
            IpAddr::V6(_) => 128,
        };
        Some(format!("{addr}/{max}"))
    }
}

fn is_windows_path(entry: &str) -> bool {
    entry.contains('\\') || entry.contains('/') || entry.contains(':')
}

fn dedup_preserve(items: Vec<String>) -> Vec<String> {
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        if !item.is_empty() && !out.iter().any(|existing: &String| existing.eq_ignore_ascii_case(&item)) {
            out.push(item);
        }
    }
    out
}

pub fn normalize_settings(settings: &mut RoutingSettings) {
    settings.bypass_domains = dedup_preserve(
        settings
            .bypass_domains
            .iter()
            .map(|d| normalize_domain(d))
            .collect(),
    );
    settings.bypass_ips = dedup_preserve(
        settings
            .bypass_ips
            .iter()
            .filter_map(|ip| normalize_ip_cidr(ip))
            .collect(),
    );
    settings.bypass_apps = dedup_preserve(
        settings
            .bypass_apps
            .iter()
            .map(|a| clean_entry(a))
            .collect(),
    );
    let preset = settings.dns_preset.trim().to_lowercase();
    settings.dns_preset = if preset.is_empty() {
        "cloudflare".to_string()
    } else {
        preset
    };
    settings.custom_dns = settings.custom_dns.trim().to_string();
}

pub fn validate(settings: &RoutingSettings) -> Result<(), AppMessage> {
    for id in settings.actions.keys() {
        if !RULES.iter().any(|rule| &rule.id() == id) {
            return Err(AppMessage::new("err.routingUnknownCategory").with("id", id.clone()));
        }
    }
    for raw in &settings.bypass_ips {
        if normalize_ip_cidr(raw).is_none() {
            return Err(AppMessage::new("err.routingInvalidIp").with("value", raw.clone()));
        }
    }
    for raw in &settings.bypass_domains {
        let d = normalize_domain(raw);
        if d.is_empty() || d.chars().any(char::is_whitespace) || !d.contains('.') {
            return Err(AppMessage::new("err.routingInvalidDomain").with("value", raw.clone()));
        }
    }
    for raw in &settings.bypass_apps {
        if clean_entry(raw).is_empty() {
            return Err(AppMessage::new("err.routingInvalidApp").with("value", raw.clone()));
        }
    }
    build_remote_dns_server(settings)?;
    Ok(())
}

pub struct RoutingRules {
    pub sets: Vec<Value>,
    pub route: Vec<Value>,
    pub dns: Vec<Value>,
}

pub fn build(settings: &RoutingSettings) -> RoutingRules {
    let mut result = RoutingRules {
        sets: Vec::new(),
        route: Vec::new(),
        dns: Vec::new(),
    };

    let (mut app_paths, mut app_names) = (Vec::new(), Vec::new());
    for raw in &settings.bypass_apps {
        let app = clean_entry(raw);
        if app.is_empty() {
            continue;
        }
        if is_windows_path(&app) {
            app_paths.push(app);
        } else {
            app_names.push(app);
        }
    }
    if !app_paths.is_empty() {
        result.route.push(json!({
            "process_path": app_paths,
            "action": "route",
            "outbound": "direct"
        }));
    }
    if !app_names.is_empty() {
        result.route.push(json!({
            "process_name": app_names,
            "action": "route",
            "outbound": "direct"
        }));
    }

    let custom_domains: Vec<String> = dedup_preserve(
        settings
            .bypass_domains
            .iter()
            .map(|d| normalize_domain(d))
            .collect(),
    );
    if !custom_domains.is_empty() {
        result.route.push(json!({
            "domain_suffix": custom_domains,
            "action": "route",
            "outbound": "direct"
        }));
        result.dns.push(json!({
            "domain_suffix": custom_domains,
            "action": "route",
            "server": "local"
        }));
    }

    let custom_ips: Vec<String> = dedup_preserve(
        settings
            .bypass_ips
            .iter()
            .filter_map(|ip| normalize_ip_cidr(ip))
            .collect(),
    );
    if !custom_ips.is_empty() {
        result.route.push(json!({
            "ip_cidr": custom_ips,
            "action": "route",
            "outbound": "direct"
        }));
    }

    if !settings.enabled {
        return result;
    }

    let ru_action = settings
        .actions
        .get("geosite-category-ru")
        .copied()
        .unwrap_or(Off);
    let ru_suffixes = ["ru", "su", "xn--p1ai"];
    match ru_action {
        Direct => {
            result.route.push(json!({
                "domain_suffix": ru_suffixes,
                "action": "route",
                "outbound": "direct"
            }));
            result.dns.push(json!({
                "domain_suffix": ru_suffixes,
                "action": "route",
                "server": "local"
            }));
        }
        Block => {
            result.route.push(json!({
                "domain_suffix": ru_suffixes,
                "action": "reject"
            }));
            result.dns.push(json!({
                "domain_suffix": ru_suffixes,
                "action": "reject"
            }));
        }
        Proxy => {
            result.route.push(json!({
                "domain_suffix": ru_suffixes,
                "action": "route",
                "outbound": "proxy"
            }));
            result.dns.push(json!({
                "domain_suffix": ru_suffixes,
                "action": "route",
                "server": "remote"
            }));
        }
        Off => {}
    }

    for kind in [Geosite, Geoip] {
        let group = RULES.iter().filter(|rule| rule.kind == kind);
        if kind == Geoip && group.clone().any(|rule| active(settings, rule) != Off) {
            result
                .route
                .push(json!({ "action": "resolve", "server": "remote" }));
        }
        for action in [Block, Proxy, Direct] {
            let matching = group
                .clone()
                .filter(|rule| active(settings, rule) == action);
            let mut tags = Vec::new();
            for rule in matching {
                let tag = rule.id();
                result.sets.push(json!({
                    "type": "remote",
                    "tag": tag,
                    "format": "binary",
                    "url": rule.url(),
                    "download_detour": "proxy",
                    "update_interval": "24h"
                }));
                tags.push(tag);
            }
            if tags.is_empty() {
                continue;
            }

            let route = match action {
                Block => json!({ "rule_set": tags, "action": "reject" }),
                Proxy => json!({ "rule_set": tags, "action": "route", "outbound": "proxy" }),
                Direct => json!({ "rule_set": tags, "action": "route", "outbound": "direct" }),
                Off => unreachable!(),
            };
            result.route.push(route);
            if kind == Geosite {
                result.dns.push(match action {
                    Block => json!({ "rule_set": tags, "action": "reject" }),
                    Proxy => json!({ "rule_set": tags, "action": "route", "server": "remote" }),
                    Direct => json!({ "rule_set": tags, "action": "route", "server": "local" }),
                    Off => unreachable!(),
                });
            }
        }
    }
    result
}

fn active(settings: &RoutingSettings, rule: &Rule) -> RoutingAction {
    if matches!(rule.id, "legiz-inside-ru" | "geoip-ru") {
        if let Some(&ru) = settings.actions.get("geosite-category-ru") {
            if ru != Off {
                return ru;
            }
        }
    }
    settings.actions.get(rule.id).copied().unwrap_or(Off)
}
