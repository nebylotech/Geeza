import { invoke } from "@tauri-apps/api/core";
import type {
  AppConfig,
  AppMode,
  AppUpdateInfo,
  EngineUpdates,
  RuntimeStatus,
  RoutingPreset,
  RoutingSettings,
  StrategyTestType,
  TrayLabels,
  VpnMode,
  VpnProfile,
  VpnTraffic,
  ZapretOptions,
  ZapretStrategyInfo,
  HostsStatus,
  SystemDnsStatus,
  TgProxyStatus,
  TgProxyOptions,
} from "./types";

export const api = {
  getStatus: () => invoke<RuntimeStatus>("get_status"),
  getVpnTraffic: () => invoke<VpnTraffic | null>("get_vpn_traffic"),
  getConfig: () => invoke<AppConfig>("get_config"),
  updateSettings: (payload: {
    zapretDir?: string;
    zapretServiceAutostart?: boolean;
    singBoxPath?: string;
    vpnMode?: VpnMode;
    proxyPort?: number;
    minimizeToTray?: boolean;
    onboardingCompleted?: boolean;
    killSwitch?: boolean;
    appAutostart?: boolean;
  }) => invoke<AppConfig>("update_settings", payload),

  applyRoutingPreset: (preset: RoutingPreset) => invoke<AppConfig>("apply_routing_preset", { preset }),
  updateRoutingSettings: (settings: RoutingSettings) =>
    invoke<AppConfig>("update_routing_settings", { settings }),
  switchMode: (target: AppMode) => invoke<RuntimeStatus>("switch_mode", { target }),
  relaunchAsAdmin: () => invoke<void>("relaunch_as_admin"),
  exitApp: () => invoke<void>("exit_app"),
  emergencyReset: (removeZapretService: boolean) =>
    invoke<RuntimeStatus>("emergency_reset", { removeZapretService }),
  killExternalProcess: (processName: string) =>
    invoke<RuntimeStatus>("kill_external_process", { processName }),

  listZapretStrategies: () => invoke<ZapretStrategyInfo[]>("list_zapret_strategies"),
  selectZapretStrategy: (strategyFile: string, applyImmediately: boolean) =>
    invoke<RuntimeStatus>("select_zapret_strategy", { strategyFile, applyImmediately }),
  getZapretOptions: () => invoke<ZapretOptions>("get_zapret_options"),
  saveZapretOptions: (options: ZapretOptions) =>
    invoke<ZapretOptions>("save_zapret_options", { options }),
  updateZapretIpset: () => invoke<ZapretOptions>("update_zapret_ipset"),
  getZapretHostsStatus: () => invoke<HostsStatus>("get_zapret_hosts_status"),
  updateZapretHosts: () => invoke<HostsStatus>("update_zapret_hosts"),
  removeZapretHosts: () => invoke<HostsStatus>("remove_zapret_hosts"),
  getTgProxyStatus: () => invoke<TgProxyStatus>("get_tg_proxy_status"),
  getTgProxyOptions: () => invoke<TgProxyOptions>("get_tg_proxy_options"),
  saveTgProxyOptions: (options: TgProxyOptions) =>
    invoke<TgProxyStatus>("save_tg_proxy_options", { options }),
  regenerateTgProxySecret: () => invoke<TgProxyStatus>("regenerate_tg_proxy_secret"),
  setTgProxyEnabled: (enabled: boolean) => invoke<TgProxyStatus>("set_tg_proxy_enabled", { enabled }),
  openTgProxyLink: () => invoke<void>("open_tg_proxy_link"),
  getSystemDnsStatus: () => invoke<SystemDnsStatus>("get_system_dns_status"),
  setSystemDns: (enabled: boolean, preset: string, customDns: string) =>
    invoke<SystemDnsStatus>("set_system_dns", { enabled, preset, customDns }),
  readZapretList: (fileName: string) => invoke<string>("read_zapret_list", { fileName }),
  saveZapretList: (fileName: string, content: string) =>
    invoke<void>("save_zapret_list", { fileName, content }),
  startStrategyTest: (testType: StrategyTestType, selectedFiles: string[]) =>
    invoke<void>("start_strategy_test", { testType, selectedFiles }),
  cancelStrategyTest: () => invoke<void>("cancel_strategy_test"),

  importVpnLinks: (text: string) => invoke<AppConfig>("import_vpn_links", { text }),
  refreshVpnSubscription: (subscriptionId: string) =>
    invoke<AppConfig>("refresh_vpn_subscription", { subscriptionId }),
  deleteVpnSubscription: (subscriptionId: string) =>
    invoke<AppConfig>("delete_vpn_subscription", { subscriptionId }),
  selectVpnProfile: (profileId: string, reconnectIfActive: boolean, connect = false) =>
    invoke<RuntimeStatus>("select_vpn_profile", { profileId, reconnectIfActive, connect }),
  pingAllVpnProfiles: (profileIds?: string[]) =>
    invoke<VpnProfile[]>("ping_all_vpn_profiles", { profileIds: profileIds ?? null }),
  downloadSingBox: () => invoke<string>("download_sing_box_binary"),

  checkEngineUpdates: () => invoke<EngineUpdates>("check_engine_updates"),
  downloadZapret: () => invoke<string>("download_zapret_binary"),
  downloadTgProxy: () => invoke<string>("download_tg_proxy_binary"),
  checkAppUpdate: (force = false) => invoke<AppUpdateInfo>("check_app_update", { force }),
  downloadAndInstallUpdate: (downloadUrl: string, version: string) =>
    invoke<void>("download_and_install_update", { downloadUrl, version }),
  showUpdateNotification: (title: string, body: string) =>
    invoke<void>("show_update_notification", { title, body }),

  setTrayLabels: (labels: TrayLabels) => invoke<void>("set_tray_labels", { labels }),
};
