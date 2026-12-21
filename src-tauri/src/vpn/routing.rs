use crate::i18n::AppMessage;
use crate::models::{RoutingAction, RoutingFallback, RoutingPreset, RoutingSettings};
use serde_json::{json, Value};

const CDN: &str = "https://cdn.jsdelivr.net/gh/hydraponique";

#[derive(Clone, Copy, PartialEq, Eq)]
enum RuleKind {
    Geosite,
    Geoip,
}

impl RuleKind {
    fn name(self) -> &'static str {
        match self {
            Self::Geosite => "geosite",
            Self::Geoip => "geoip",
        }
    }
}

struct Rule {
    kind: RuleKind,
    category: &'static str,
    recommended: RoutingAction,
}

impl Rule {
    fn id(&self) -> String {
        format!("{}-{}", self.kind.name(), self.category)
    }

    fn url(&self) -> String {
        format!(
            "{CDN}/roscomvpn-{}/release/sing-box/{}.srs",
            self.kind.name(),
            self.category
        )
    }
}

use RoutingAction::{Block, Direct, Off, Proxy};
use RuleKind::{Geoip, Geosite};

const RULES: &[Rule] = &[
    Rule {
        kind: Geosite,
        category: "whitelist",
        recommended: Direct,
    },
    Rule {
        kind: Geosite,
        category: "category-ru",
        recommended: Direct,
    },
    Rule {
        kind: Geosite,
        category: "category-geoblock-ru",
        recommended: Proxy,
    },
    Rule {
        kind: Geosite,
        category: "private",
        recommended: Direct,
    },
    Rule {
        kind: Geosite,
        category: "apple",
        recommended: Direct,
    },
    Rule {
        kind: Geosite,
        category: "microsoft",
        recommended: Direct,
    },
    Rule {
        kind: Geosite,
        category: "push",
        recommended: Direct,
    },
    Rule {
        kind: Geosite,
        category: "google-play",
        recommended: Proxy,
    },
    Rule {
        kind: Geosite,
        category: "google-deepmind",
        recommended: Proxy,
    },
    Rule {
        kind: Geosite,
        category: "github",
        recommended: Proxy,
    },
    Rule {
        kind: Geosite,
        category: "telegram",
        recommended: Proxy,
    },
    Rule {
        kind: Geosite,
        category: "youtube",
        recommended: Proxy,
    },
    Rule {
        kind: Geosite,
        category: "twitch",
        recommended: Direct,
    },
    Rule {
        kind: Geosite,
        category: "twitch-ads",
        recommended: Proxy,
    },
    Rule {
        kind: Geosite,
        category: "pinterest",
        recommended: Direct,
    },
    Rule {
        kind: Geosite,
        category: "steam",
        recommended: Direct,
    },
    Rule {
        kind: Geosite,
        category: "epicgames",
        recommended: Direct,
    },
    Rule {
        kind: Geosite,
        category: "riot",
        recommended: Direct,
    },
    Rule {
        kind: Geosite,
        category: "escapefromtarkov",
        recommended: Direct,
    },
    Rule {
        kind: Geosite,
        category: "faceit",
        recommended: Direct,
    },
    Rule {
        kind: Geosite,
        category: "origin",
        recommended: Direct,
    },
    Rule {
        kind: Geosite,
        category: "category-ads",
        recommended: Block,
    },
    Rule {
        kind: Geosite,
        category: "win-spy",
        recommended: Block,
    },
    Rule {
        kind: Geosite,
        category: "torrent",
        recommended: Off,
    },
    Rule {
        kind: Geoip,
        category: "whitelist",
        recommended: Direct,
    },
    Rule {
        kind: Geoip,
        category: "direct",
        recommended: Direct,
    },
    Rule {
        kind: Geoip,
        category: "private",
        recommended: Direct,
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

const YANDEX_DOMAINS: &[&str] = &[
    "yandex.ru",
    "yandex.net",
    "yandex.com",
    "yandex.by",
    "yandex.kz",
    "ya.ru",
    "yastatic.net",
    "yastat.net",
    "yandexcloud.net",
    "yandex-bank.net",
    "kinopoisk.ru",
];

pub fn build(settings: &RoutingSettings) -> RoutingRules {
    let mut result = RoutingRules {
        sets: Vec::new(),
        route: Vec::new(),
        dns: Vec::new(),
    };
    if !settings.enabled {
        return result;
    }

    result.route.push(json!({
        "domain_suffix": YANDEX_DOMAINS,
        "action": "route",
        "outbound": "direct"
    }));
    result.dns.push(json!({
        "domain_suffix": YANDEX_DOMAINS,
        "action": "route",
        "server": "local"
    }));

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
    settings.actions.get(&rule.id()).copied().unwrap_or(Off)
}
