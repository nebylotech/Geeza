use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use crate::i18n::AppMessage;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AppMode {
    Off,
    Switching,
    Zapret,
    Vpn,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum VpnMode {
    Tun,
    Proxy,
}

impl Default for VpnMode {
    fn default() -> Self {
        Self::Tun
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VpnProfile {
    pub id: String,
    pub name: String,
    pub protocol: String,
    pub server: String,
    pub port: u16,
    pub raw_uri: String,
    pub subscription_id: Option<String>,
    pub latency_ms: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VpnSubscription {
    pub id: String,
    pub name: String,
    pub url: String,
    pub updated_at: Option<String>,
    pub profile_count: usize,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RoutingPreset {
    Recommended,
    AllVpn,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RoutingAction {
    Off,
    Direct,
    Proxy,
    Block,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RoutingFallback {
    #[default]
    Proxy,
    Direct,
}

fn default_dns_preset() -> String {
    "cloudflare".to_string()
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RoutingSettings {
    pub enabled: bool,
    pub fallback: RoutingFallback,
    pub actions: BTreeMap<String, RoutingAction>,
    pub bypass_domains: Vec<String>,
    pub bypass_ips: Vec<String>,
    pub bypass_apps: Vec<String>,
    #[serde(default = "default_dns_preset")]
    pub dns_preset: String,
    pub custom_dns: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TgProxyOptions {
    pub port: u16,
    pub secret: String,
    pub host: String,
    pub link_ip: String,
    pub cf_domain: String,
    pub cf_worker_domain: String,
    pub default_domains: bool,
    pub socks_enabled: bool,
    pub socks_port: u16,
    pub pool_size: u32,
    pub pinned_upstream: String,
    pub extra_args: String,
    pub auto_update: bool,
}

impl Default for TgProxyOptions {
    fn default() -> Self {
        Self {
            port: crate::tg_proxy::DEFAULT_PORT,
            secret: crate::tg_proxy::generate_secret(),
            host: "127.0.0.1".to_string(),
            link_ip: "127.0.0.1".to_string(),
            cf_domain: String::new(),
            cf_worker_domain: String::new(),
            default_domains: true,
            socks_enabled: false,
            socks_port: 1080,
            pool_size: 4,
            pinned_upstream: String::new(),
            extra_args: String::new(),
            auto_update: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    pub zapret_dir: String,
    pub selected_strategy: Option<String>,
    pub zapret_service_autostart: bool,
    pub sing_box_path: Option<String>,
    pub vpn_mode: VpnMode,
    pub proxy_port: u16,
    pub selected_vpn_id: Option<String>,
    pub minimize_to_tray: bool,
    pub vpn_profiles: Vec<VpnProfile>,
    pub subscriptions: Vec<VpnSubscription>,
    #[serde(default)]
    pub routing: RoutingSettings,
    #[serde(default)]
    pub onboarding_completed: bool,
    #[serde(default)]
    pub kill_switch: bool,
    #[serde(default)]
    pub tg_proxy_enabled: bool,
    #[serde(default = "default_tg_proxy_port")]
    pub tg_proxy_port: u16,
    #[serde(default)]
    pub tg_proxy_secret: String,
    #[serde(default)]
    pub tg_proxy_options: TgProxyOptions,
    #[serde(default)]
    pub system_dns_enabled: bool,
    #[serde(default)]
    pub app_autostart: bool,
    #[serde(default)]
    pub last_mode: Option<AppMode>,
    #[serde(default)]
    pub tg_proxy_defaults_migrated: bool,
}

fn default_tg_proxy_port() -> u16 {
    crate::tg_proxy::DEFAULT_PORT
}

impl Default for AppConfig {
    fn default() -> Self {
        let default_zapret = crate::storage::default_zapret_dir()
            .to_string_lossy()
            .to_string();

        Self {
            zapret_dir: default_zapret,
            selected_strategy: None,
            zapret_service_autostart: true,
            sing_box_path: None,
            vpn_mode: VpnMode::Tun,
            proxy_port: 2080,
            selected_vpn_id: None,
            minimize_to_tray: true,
            vpn_profiles: Vec::new(),
            subscriptions: Vec::new(),
            routing: crate::vpn::routing::settings_for_preset(RoutingPreset::Recommended),
            onboarding_completed: false,
            kill_switch: false,
            tg_proxy_enabled: false,
            tg_proxy_port: crate::tg_proxy::DEFAULT_PORT,
            tg_proxy_secret: crate::tg_proxy::generate_secret(),
            tg_proxy_options: TgProxyOptions::default(),
            system_dns_enabled: false,
            app_autostart: false,
            last_mode: None,
            tg_proxy_defaults_migrated: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceStateInfo {
    pub name: String,
    pub exists: bool,
    pub state: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConflictReport {
    pub zapret_service: ServiceStateInfo,
    pub installed_zapret_strategy: Option<String>,
    pub windivert_service: ServiceStateInfo,
    pub winws_running: bool,
    pub external_processes: Vec<String>,
    pub conflicting_services: Vec<String>,
    pub system_proxy_enabled: bool,
    pub system_proxy_server: Option<String>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VpnTraffic {
    pub downloaded_bytes: u64,
    pub uploaded_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeStatus {
    pub mode: AppMode,
    pub is_admin: bool,
    pub connected_since: Option<i64>,
    pub active_strategy: Option<String>,
    pub active_vpn_name: Option<String>,
    pub active_vpn_id: Option<String>,
    pub vpn_mode: VpnMode,
    pub sing_box_installed: bool,
    pub sing_box_path: String,
    pub zapret_dir_valid: bool,
    pub zapret_binary_name: Option<String>,
    pub last_error: Option<AppMessage>,
    pub conflicts: ConflictReport,
    pub test_running: bool,
    pub vpn_paused: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogEntry {
    pub timestamp: String,
    pub source: String,
    pub level: String,
    pub message: AppMessage,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZapretStrategyInfo {
    pub file_name: String,
    pub display_name: String,
    pub is_installed_service: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZapretOptions {
    pub game_filter_mode: String,
    pub game_filter_tcp: String,
    pub game_filter_udp: String,
    pub youtube_ws_mode: String,
    pub ipset_status: String,
    #[serde(default)]
    pub ipset_count: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StrategyTestType {
    Standard,
    Dpi,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TargetTestLine {
    pub name: String,
    pub http: Option<String>,
    pub tls12: Option<String>,
    pub tls13: Option<String>,
    pub ping: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StrategyScore {
    pub file_name: String,
    pub display_name: String,
    pub ok_count: u32,
    pub err_count: u32,
    pub unsup_count: u32,
    pub blocked_count: u32,
    pub ping_ok: u32,
    pub ping_fail: u32,
    pub failed_to_start: bool,
    pub details: Vec<TargetTestLine>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StrategyTestProgress {
    pub running: bool,
    pub test_type: StrategyTestType,
    pub current_index: usize,
    pub total_count: usize,
    pub current_strategy: Option<String>,
    pub stage: AppMessage,
    pub scores: Vec<StrategyScore>,
    pub best_strategy: Option<String>,
    pub report_path: Option<String>,
    pub finished: bool,
    pub cancelled: bool,
}
