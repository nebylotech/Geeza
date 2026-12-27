export type AppMode = "off" | "switching" | "zapret" | "vpn";
export type VpnMode = "tun" | "proxy";
export type StrategyTestType = "standard" | "dpi";

export interface AppMessage {
  code: string;
  params?: Record<string, unknown>;
}

export interface TrayLabels {
  show: string;
  modeOff: string;
  modeZapret: string;
  modeVpn: string;
  quit: string;
  tooltip: string;
}

export interface VpnProfile {
  id: string;
  name: string;
  protocol: string;
  server: string;
  port: number;
  rawUri: string;
  subscriptionId: string | null;
  latencyMs: number | null;
}

export interface VpnSubscription {
  id: string;
  name: string;
  url: string;
  updatedAt: string | null;
  profileCount: number;
}

export type RoutingAction = "off" | "direct" | "proxy" | "block";
export type RoutingPreset = "recommended" | "allVpn";

export type DnsPreset = "cloudflare" | "google" | "dns-ai" | "malw" | "comss" | "custom";

export interface RoutingSettings {
  enabled: boolean;
  fallback: "proxy" | "direct";
  actions: Record<string, RoutingAction>;
  bypassDomains: string[];
  bypassIps: string[];
  bypassApps: string[];
  dnsPreset: DnsPreset;
  customDns: string;
}

export interface AppConfig {
  zapretDir: string;
  selectedStrategy: string | null;
  zapretServiceAutostart: boolean;
  singBoxPath: string | null;
  vpnMode: VpnMode;
  proxyPort: number;
  selectedVpnId: string | null;
  minimizeToTray: boolean;
  vpnProfiles: VpnProfile[];
  subscriptions: VpnSubscription[];
  routing: RoutingSettings;
  onboardingCompleted: boolean;
  killSwitch: boolean;
  appAutostart: boolean;
}

export interface EngineUpdateInfo {
  installed: boolean;
  installedVersion: string | null;
  latestVersion: string | null;
  updateAvailable: boolean;
  error: AppMessage | null;
}

export interface EngineUpdates {
  zapret: EngineUpdateInfo;
  singBox: EngineUpdateInfo;
  tgProxy: EngineUpdateInfo;
}

export interface AppUpdateInfo {
  currentVersion: string;
  latestVersion: string | null;
  updateAvailable: boolean;
  downloadUrl: string | null;
  assetName: string | null;
  releaseUrl: string | null;
  notes: string | null;
}

export interface AppUpdateProgress {
  stage: "downloading" | "installing" | string;
  downloadedBytes: number;
  totalBytes: number | null;
  percent: number | null;
}

export interface ServiceStateInfo {
  name: string;
  exists: boolean;
  state: string;
}

export interface ConflictReport {
  zapretService: ServiceStateInfo;
  installedZapretStrategy: string | null;
  windivertService: ServiceStateInfo;
  winwsRunning: boolean;
  externalProcesses: string[];
  conflictingServices: string[];
  systemProxyEnabled: boolean;
  systemProxyServer: string | null;
}

export interface VpnTraffic {
  downloadedBytes: number;
  uploadedBytes: number;
}

export interface RuntimeStatus {
  mode: AppMode;
  isAdmin: boolean;
  connectedSince: number | null;
  activeStrategy: string | null;
  activeVpnName: string | null;
  activeVpnId: string | null;
  vpnMode: VpnMode;
  singBoxInstalled: boolean;
  singBoxPath: string;
  zapretDirValid: boolean;
  zapretBinaryName: string | null;
  lastError: AppMessage | null;
  conflicts: ConflictReport;
  testRunning: boolean;
  vpnPaused: boolean;
}

export interface ZapretStrategyInfo {
  fileName: string;
  displayName: string;
  isInstalledService: boolean;
}

export interface ZapretOptions {
  gameFilterMode: string;
  gameFilterTcp: string;
  gameFilterUdp: string;
  youtubeWsMode: string;
  ipsetStatus: string;
  ipsetCount: number;
}

export interface HostsStatus {
  installed: boolean;
  entryCount: number;
  isAdmin: boolean;
}

export interface TgProxyOptions {
  port: number;
  secret: string;
  host: string;
  linkIp: string;
  cfDomain: string;
  cfWorkerDomain: string;
  defaultDomains: boolean;
  socksEnabled: boolean;
  socksPort: number;
  poolSize: number;
  pinnedUpstream: string;
  extraArgs: string;
  autoUpdate: boolean;
}

export interface TgProxyStatus {
  running: boolean;
  port: number;
  secret: string;
  link: string;
  installed: boolean;
  version: string | null;
}

export interface SystemDnsStatus {
  enabled: boolean;
  preset: DnsPreset;
  customDns: string;
  endpoint: string;
  servers: string[];
  dohSupported: boolean;
}

export interface TargetTestLine {
  name: string;
  http: string | null;
  tls12: string | null;
  tls13: string | null;
  ping: string;
}

export interface StrategyScore {
  fileName: string;
  displayName: string;
  okCount: number;
  errCount: number;
  unsupCount: number;
  blockedCount: number;
  pingOk: number;
  pingFail: number;
  failedToStart: boolean;
  details: TargetTestLine[];
}

export interface StrategyTestProgress {
  running: boolean;
  testType: StrategyTestType;
  currentIndex: number;
  totalCount: number;
  currentStrategy: string | null;
  stage: AppMessage;
  scores: StrategyScore[];
  bestStrategy: string | null;
  reportPath: string | null;
  finished: boolean;
  cancelled: boolean;
}
