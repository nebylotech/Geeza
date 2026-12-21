use crate::i18n::AppMessage;
use crate::models::{RoutingAction, RoutingFallback, RoutingPreset, RoutingSettings};
use serde_json::{json, Value};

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
        },
        RoutingPreset::AllVpn => RoutingSettings::default(),
    }
}

pub fn validate(settings: &RoutingSettings) -> Result<(), AppMessage> {
    for id in settings.actions.keys() {
        if !RULES.iter().any(|rule| &rule.id() == id) {
            return Err(AppMessage::new("err.routingUnknownCategory").with("id", id.clone()));
        }
    }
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
