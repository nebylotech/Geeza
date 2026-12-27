import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { api } from "./api";
import { getDict, translateError, type Lang } from "./i18n";
import { Header } from "./components/Header";
import { ModeSwitcher } from "./components/ModeSwitcher";
import { UpdateBanner } from "./components/UpdateBanner";
import { modeTheme } from "./components/modeTheme";
import { VpnCard } from "./components/VpnCard";
import { ZapretCard } from "./components/ZapretCard";
import { TgProxyCard } from "./components/TgProxyCard";
import { DnsCard } from "./components/DnsCard";
import { OnboardingWizard } from "./components/onboarding/OnboardingWizard";
import { SettingsView } from "./components/sheets/SettingsView";
import { TesterSheet } from "./components/sheets/TesterSheet";
import { ZapretOptionsSheet } from "./components/sheets/ZapretOptionsSheet";
import type {
  AppConfig,
  AppMessage,
  AppMode,
  AppUpdateInfo,
  AppUpdateProgress,
  DnsPreset,
  RuntimeStatus,
  StrategyTestProgress,
  SystemDnsStatus,
  TgProxyStatus,
  VpnMode,
  VpnTraffic,
  ZapretStrategyInfo,
} from "./types";
import {
  applyThemePreference,
  readBoolStorage,
  readThemePreference,
  writeBoolStorage,
  writeThemePreference,
  type ThemePreference,
} from "./utils/storage";

type SheetKind = "tester" | "zapret-options" | "settings" | "onboarding" | null;

export default function App() {
  const [status, setStatus] = useState<RuntimeStatus | null>(null);
  const [traffic, setTraffic] = useState<VpnTraffic | null>(null);
  const [config, setConfig] = useState<AppConfig | null>(null);
  const [strategies, setStrategies] = useState<ZapretStrategyInfo[]>([]);
  const [testProgress, setTestProgress] = useState<StrategyTestProgress | null>(null);

  const [sheet, setSheet] = useState<SheetKind>(null);
  const [mountedSheet, setMountedSheet] = useState<Exclude<SheetKind, null | "onboarding"> | null>(null);
  const [sheetVisible, setSheetVisible] = useState(false);
  const [busy, setBusy] = useState(false);
  const [switchingTarget, setSwitchingTarget] = useState<AppMode | null>(null);

  const [importing, setImporting] = useState(false);
  const [pinging, setPinging] = useState(false);
  const [downloadingSb, setDownloadingSb] = useState(false);
  const [refreshingSubId, setRefreshingSubId] = useState<string | null>(null);
  const [activeSubId, setActiveSubId] = useState<string | null>(null);
  const [appUpdate, setAppUpdate] = useState<AppUpdateInfo | null>(null);
  const [updateDismissed, setUpdateDismissed] = useState(false);
  const [updateProgress, setUpdateProgress] = useState<AppUpdateProgress | null>(null);
  const [installingUpdate, setInstallingUpdate] = useState(false);
  const [updateError, setUpdateError] = useState<string | null>(null);
  const [tgProxy, setTgProxy] = useState<TgProxyStatus | null>(null);
  const [togglingTg, setTogglingTg] = useState(false);
  const [systemDns, setSystemDns] = useState<SystemDnsStatus | null>(null);
  const [updatingDns, setUpdatingDns] = useState(false);
  const notifiedVersionRef = useRef<string | null>(null);

  const [hideHosts, setHideHosts] = useState(() => readBoolStorage("geeza_hide_hosts"));
  const [sortByPing, setSortByPing] = useState(() => readBoolStorage("geeza_sort_ping", true));
  const [lang, setLang] = useState<Lang>(() => {
    try {
      return localStorage.getItem("geeza_lang") === "en" ? "en" : "ru";
    } catch {
      return "ru";
    }
  });
  const [theme, setTheme] = useState<ThemePreference>(() => readThemePreference());
  const t = useMemo(() => getDict(lang), [lang]);
  const tRef = useRef(t);
  tRef.current = t;

  const setLangPersist = useCallback((next: Lang) => {
    setLang(next);
    try {
      localStorage.setItem("geeza_lang", next);
    } catch {}
  }, []);

  const setThemePersist = useCallback((next: ThemePreference) => {
    setTheme(next);
    writeThemePreference(next);
  }, []);

  useEffect(() => {
    applyThemePreference(theme);
    if (theme !== "system" || !window.matchMedia) return;
    const mq = window.matchMedia("(prefers-color-scheme: light)");
    const onChange = () => applyThemePreference("system");
    mq.addEventListener("change", onChange);
    return () => mq.removeEventListener("change", onChange);
  }, [theme]);
  const [stableMode, setStableMode] = useState<Exclude<AppMode, "switching">>("off");

  useEffect(() => {
    if (status && status.mode !== "switching") {
      setStableMode(status.mode);
    }
  }, [status?.mode]);

  useEffect(() => {
    if (sheet === "settings" || sheet === "tester" || sheet === "zapret-options") {
      setMountedSheet(sheet);
      let raf2 = 0;
      const raf1 = window.requestAnimationFrame(() => {
        raf2 = window.requestAnimationFrame(() => setSheetVisible(true));
      });
      return () => {
        window.cancelAnimationFrame(raf1);
        window.cancelAnimationFrame(raf2);
      };
    }
    setSheetVisible(false);
    const id = window.setTimeout(() => setMountedSheet(null), 550);
    return () => window.clearTimeout(id);
  }, [sheet]);

  const notifyError = useCallback(
    (msg: unknown) => console.error(translateError(t, msg)),
    [t]
  );

  useEffect(() => {
    document.documentElement.lang = lang;
    api
      .setTrayLabels({
        show: t.trayShow,
        modeOff: t.trayModeOff,
        modeZapret: t.trayModeZapret,
        modeVpn: t.trayModeVpn,
        quit: t.trayQuit,
        tooltip: t.trayTooltip,
      })
      .catch((e) => console.error(translateError(t, e)));
  }, [lang, t]);

  const refreshAll = useCallback(async () => {
    try {
      const [st, cfg, stratList, tg, dns] = await Promise.all([
        api.getStatus(),
        api.getConfig(),
        api.listZapretStrategies().catch(() => [] as ZapretStrategyInfo[]),
        api.getTgProxyStatus().catch(() => null),
        api.getSystemDnsStatus().catch(() => null),
      ]);
      setStatus(st);
      setConfig(cfg);
      setStrategies(stratList);
      if (tg) setTgProxy(tg);
      if (dns) setSystemDns(dns);
    } catch (e) {
      notifyError(e);
    }
  }, [notifyError]);

  const checkForUpdates = useCallback(() => {
    api
      .checkAppUpdate()
      .then((info) => {
        if (info.updateAvailable && info.latestVersion) {
          setAppUpdate(info);
          setUpdateDismissed(false);
          if (notifiedVersionRef.current !== info.latestVersion) {
            notifiedVersionRef.current = info.latestVersion;
            api
              .showUpdateNotification(
                tRef.current.updateToastTitle,
                tRef.current.updateToastBody.replace("{version}", `v${info.latestVersion}`)
              )
              .catch(() => {});
          }
        }
      })
      .catch(() => {});
  }, []);

  useEffect(() => {
    refreshAll();
    const u1 = listen<RuntimeStatus>("status-changed", (ev) => setStatus(ev.payload));
    const u2 = listen<StrategyTestProgress>("strategy-test-progress", (ev) =>
      setTestProgress(ev.payload)
    );
    const u3 = listen<AppMessage>("strategy-test-error", (ev) => notifyError(ev.payload));
    const u4 = listen<AppUpdateProgress>("app-update-progress", (ev) =>
      setUpdateProgress(ev.payload)
    );
    const u5 = listen<void>("app-focused", () => checkForUpdates());
    const timer = window.setTimeout(checkForUpdates, 3000);
    const interval = window.setInterval(checkForUpdates, 60 * 1000);
    return () => {
      window.clearTimeout(timer);
      window.clearInterval(interval);
      u1.then((f) => f());
      u2.then((f) => f());
      u3.then((f) => f());
      u4.then((f) => f());
      u5.then((f) => f());
    };
  }, [refreshAll, notifyError, checkForUpdates]);

  const handleInstallUpdate = useCallback(async () => {
    if (!appUpdate?.downloadUrl || !appUpdate.latestVersion || installingUpdate) return;
    setInstallingUpdate(true);
    setUpdateError(null);
    setUpdateProgress({ stage: "downloading", downloadedBytes: 0, totalBytes: null, percent: 0 });
    try {
      await api.downloadAndInstallUpdate(appUpdate.downloadUrl, appUpdate.latestVersion);
    } catch (e) {
      setInstallingUpdate(false);
      setUpdateProgress(null);
      setUpdateError(translateError(t, e));
    }
  }, [appUpdate, installingUpdate, t]);

  useEffect(() => {
    setTraffic(null);
    if (status?.mode !== "vpn") return;
    let cancelled = false;
    let timer: number | undefined;
    const schedule = (delay = 1500) => {
      if (cancelled) return;
      if (timer !== undefined) window.clearTimeout(timer);
      timer = window.setTimeout(() => void poll(), delay);
    };
    const poll = async () => {
      if (cancelled || document.hidden) return;
      try {
        const sample = await api.getVpnTraffic();
        if (!cancelled) setTraffic(sample);
      } catch {
        if (!cancelled) setTraffic(null);
      } finally {
        schedule(1500);
      }
    };
    const onVisibility = () => {
      if (document.hidden) {
        if (timer !== undefined) {
          window.clearTimeout(timer);
          timer = undefined;
        }
      } else {
        void poll();
      }
    };
    document.addEventListener("visibilitychange", onVisibility);
    void poll();
    return () => {
      cancelled = true;
      document.removeEventListener("visibilitychange", onVisibility);
      if (timer !== undefined) window.clearTimeout(timer);
    };
  }, [status?.mode, status?.connectedSince]);

  useEffect(() => {
    if (!config) return;
    const hasManual = config.vpnProfiles.some((p) => !p.subscriptionId);
    const validSub =
      activeSubId === "__manual__"
        ? hasManual
        : activeSubId !== null && config.subscriptions.some((s) => s.id === activeSubId);

    if (!validSub) {
      const selectedProfile = config.vpnProfiles.find((p) => p.id === config.selectedVpnId);
      if (selectedProfile?.subscriptionId) {
        setActiveSubId(selectedProfile.subscriptionId);
      } else if (config.subscriptions.length > 0) {
        setActiveSubId(config.subscriptions[0].id);
      } else if (hasManual) {
        setActiveSubId("__manual__");
      } else {
        setActiveSubId(null);
      }
    }
  }, [config, activeSubId]);

  const toggleHideHosts = useCallback(() => {
    setHideHosts((prev) => {
      const next = !prev;
      writeBoolStorage("geeza_hide_hosts", next);
      return next;
    });
  }, []);

  const setSortByPingPersist = useCallback((val: boolean) => {
    setSortByPing(val);
    writeBoolStorage("geeza_sort_ping", val);
  }, []);

  const handleSwitchMode = async (mode: AppMode) => {
    if (!status || status.testRunning) return;
    if (busy && mode !== "off") return;
    setBusy(true);
    setSwitchingTarget(mode);
    try {
      const st = await api.switchMode(mode);
      setStatus(st);
      api.listZapretStrategies().then(setStrategies).catch(() => {});
    } catch (e) {
      notifyError(e);
      setStatus(await api.getStatus());
    } finally {
      setBusy(false);
      setSwitchingTarget(null);
    }
  };

  const handleSelectStrategy = async (fileName: string, applyImmediately: boolean) => {
    setBusy(true);
    try {
      const st = await api.selectZapretStrategy(fileName, applyImmediately);
      setConfig(await api.getConfig());
      setStatus(st);
      api.listZapretStrategies().then(setStrategies).catch(() => {});
    } catch (e) {
      notifyError(e);
    } finally {
      setBusy(false);
    }
  };

  const handleVpnMode = async (vpnMode: VpnMode) => {
    try {
      const cfg = await api.updateSettings({ vpnMode });
      setConfig(cfg);
      const st = await api.getStatus();
      setStatus(st);
      if (st.mode === "vpn") handleSwitchMode("vpn");
    } catch (e) {
      notifyError(e);
    }
  };

  const handleSmartImport = async (text: string): Promise<string | null> => {
    setImporting(true);
    try {
      const prevSubIds = new Set(config?.subscriptions.map((s) => s.id) ?? []);
      const cfg = await api.importVpnLinks(text);
      setConfig(cfg);
      const newSub = cfg.subscriptions.find((s) => !prevSubIds.has(s.id));
      if (newSub) {
        setActiveSubId(newSub.id);
      } else if (cfg.vpnProfiles.some((p) => !p.subscriptionId)) {
        setActiveSubId("__manual__");
      }
      setStatus(await api.getStatus());
      return null;
    } catch (e) {
      const msg = translateError(t, e);
      notifyError(msg);
      return msg || t.onboardingVpnFailed;
    } finally {
      setImporting(false);
    }
  };

  const manualCount = useMemo(
    () => config?.vpnProfiles.filter((p) => !p.subscriptionId).length ?? 0,
    [config?.vpnProfiles]
  );

  const visibleProfiles = useMemo(() => {
    if (!config) return [];
    const filtered =
      activeSubId === "__manual__"
        ? config.vpnProfiles.filter((p) => !p.subscriptionId)
        : activeSubId
        ? config.vpnProfiles.filter((p) => p.subscriptionId === activeSubId)
        : config.vpnProfiles;

    if (!sortByPing) return filtered;
    return [...filtered].sort((a, b) => {
      if (a.latencyMs === null && b.latencyMs === null) return 0;
      if (a.latencyMs === null) return 1;
      if (b.latencyMs === null) return -1;
      return a.latencyMs - b.latencyMs;
    });
  }, [config, activeSubId, sortByPing]);

  const handlePingVisible = async () => {
    if (!config || visibleProfiles.length === 0) return;
    setPinging(true);
    try {
      await api.pingAllVpnProfiles(visibleProfiles.map((p) => p.id));
      setConfig(await api.getConfig());
      setStatus(await api.getStatus());
    } catch (e) {
      notifyError(e);
    } finally {
      setPinging(false);
    }
  };

  const handleDownloadSingBox = async (): Promise<string | null> => {
    setDownloadingSb(true);
    try {
      const tag = await api.downloadSingBox();
      setStatus(await api.getStatus());
      return tag;
    } catch (e) {
      notifyError(e);
      return null;
    } finally {
      setDownloadingSb(false);
    }
  };

  const handleFinishOnboarding = async (launchZapret: boolean) => {
    try {
      const updated = await api.updateSettings({ onboardingCompleted: true });
      setConfig(updated);
      if (launchZapret) {
        setBusy(true);
        setSwitchingTarget("zapret");
        try {
          setStatus(await api.switchMode("zapret"));
        } catch (e) {
          notifyError(e);
          setStatus(await api.getStatus());
        } finally {
          setBusy(false);
          setSwitchingTarget(null);
        }
      } else {
        setStatus(await api.getStatus());
      }
    } catch (e) {
      notifyError(e);
    }
    setSheet(null);
  };

  const handleSelectProfile = async (id: string, connect = false) => {
    if (busy || status?.mode === "switching" || status?.vpnPaused) return;
    if (!connect && (status?.mode === "vpn" ? status.activeVpnId : config?.selectedVpnId) === id) return;
    const connecting = connect || status?.mode === "vpn";
    if (connecting) {
      setBusy(true);
      setSwitchingTarget("vpn");
    }
    try {
      const current = await api.selectVpnProfile(id, true, connect);
      setConfig(await api.getConfig());
      setStatus(current);
    } catch (e) {
      notifyError(e);
      setConfig(await api.getConfig());
      setStatus(await api.getStatus());
    } finally {
      if (connecting) {
        setBusy(false);
        setSwitchingTarget(null);
      }
    }
  };

  const handleConnectProfile = (id: string) => handleSelectProfile(id, true);

  const handleRefreshSub = async (id: string) => {
    setRefreshingSubId(id);
    try {
      setConfig(await api.refreshVpnSubscription(id));
    } catch (e) {
      notifyError(e);
    } finally {
      setRefreshingSubId(null);
    }
  };

  const handleDeleteSub = async (id: string) => {
    try {
      setConfig(await api.deleteVpnSubscription(id));
      setStatus(await api.getStatus());
    } catch (e) {
      notifyError(e);
    }
  };

  const handleToggleTgProxy = useCallback(async () => {
    if (!tgProxy || togglingTg) return;
    setTogglingTg(true);
    try {
      setTgProxy(await api.setTgProxyEnabled(!tgProxy.running));
    } catch (e) {
      notifyError(e);
    } finally {
      setTogglingTg(false);
    }
  }, [tgProxy, togglingTg, notifyError]);

  const handleConnectTgProxy = useCallback(() => {
    api.openTgProxyLink().catch((e) => notifyError(e));
  }, [notifyError]);

  const handleSystemDnsChange = useCallback(
    async (enabled: boolean, preset: DnsPreset, customDns: string) => {
      if (updatingDns) return;
      setUpdatingDns(true);
      try {
        const next = await api.setSystemDns(enabled, preset, customDns);
        setSystemDns(next);
        setConfig(await api.getConfig());
      } catch (e) {
        notifyError(e);
      } finally {
        setUpdatingDns(false);
      }
    },
    [updatingDns, notifyError]
  );

  const handleKillExternal = async (proc: string) => {
    try {
      setStatus(await api.killExternalProcess(proc));
    } catch (e) {
      notifyError(e);
    }
  };

  if (!status || !config) {
    return (
      <div className="h-screen w-screen flex items-center justify-center bg-[#0b0b0d] text-white/40 text-sm tracking-wide">
        GEEZA...
      </div>
    );
  }

  if (!config.onboardingCompleted || sheet === "onboarding") {
    return (
      <OnboardingWizard
        t={t}
        onLangChange={setLangPersist}
        status={status}
        config={config}
        testProgress={testProgress}
        allowClose={sheet === "onboarding"}
        onClose={() => setSheet(null)}
        onRefresh={refreshAll}
        onRefreshStatus={async () => setStatus(await api.getStatus())}
        onApplyStrategy={(fileName) => handleSelectStrategy(fileName, false)}
        onImport={handleSmartImport}
        onDownloadSingBox={handleDownloadSingBox}
        onFinish={handleFinishOnboarding}
      />
    );
  }

  const isSwitching = busy || status.mode === "switching" || status.vpnPaused;

  return (
    <div className="relative h-screen w-screen flex flex-col bg-[#0e0e10] text-[#f5f5f7] overflow-hidden border border-white/[0.07]">

      <div
        aria-hidden="true"
        className={`pointer-events-none absolute inset-0 transition-opacity duration-[1400ms] ease-[cubic-bezier(0.16,1,0.3,1)] ${
          stableMode === "off" ? "opacity-100" : "opacity-0"
        }`}
        style={{
          backgroundImage:
            "radial-gradient(640px circle at 50% -12%, rgba(255,255,255,0.045), transparent 62%)",
        }}
      />
      <div
        aria-hidden="true"
        className={`pointer-events-none absolute inset-0 transition-opacity duration-[1400ms] ease-[cubic-bezier(0.16,1,0.3,1)] ${
          stableMode === "zapret" ? "opacity-100" : "opacity-0"
        }`}
        style={{
          backgroundImage:
            "radial-gradient(680px circle at 50% -12%, rgba(255,138,0,0.17), transparent 64%)",
        }}
      />
      <div
        aria-hidden="true"
        className={`pointer-events-none absolute inset-0 transition-opacity duration-[1400ms] ease-[cubic-bezier(0.16,1,0.3,1)] ${
          stableMode === "vpn" ? "opacity-100" : "opacity-0"
        }`}
        style={{
          backgroundImage:
            "radial-gradient(680px circle at 50% -12%, rgba(10,132,255,0.18), transparent 64%)",
        }}
      />

      <div
        className={`relative z-10 flex-1 flex flex-col min-h-0 motion-fade-soft ${
          sheetVisible
            ? "opacity-0 blur-[4px] pointer-events-none"
            : "opacity-100 blur-0"
        }`}
      >
      <Header
        t={t}
        mode={status.mode}
        connectedSince={status.mode === "switching" || status.vpnPaused ? null : status.connectedSince}
        isAdmin={status.isAdmin}
        hasUpdate={Boolean(appUpdate?.updateAvailable)}
        onRelaunchAdmin={() => api.relaunchAsAdmin().catch((e) => notifyError(e))}
        onOpenSettings={() => setSheet("settings")}
      />

      <main className="flex-1 flex flex-col gap-3.5 px-5 pb-5 min-h-0 overflow-hidden">
        {appUpdate?.updateAvailable && !updateDismissed && (
          <UpdateBanner
            t={t}
            update={appUpdate}
            progress={updateProgress}
            installing={installingUpdate}
            error={updateError}
            accentClassName={modeTheme(stableMode).primary}
            onInstall={() => void handleInstallUpdate()}
            onOpenDetails={() => setSheet("settings")}
            onDismiss={() => setUpdateDismissed(true)}
          />
        )}
        <ModeSwitcher
          t={t}
          status={status}
          traffic={traffic}
          lang={lang}
          stableMode={stableMode}
          config={config}
          isSwitching={isSwitching}
          switchingTarget={switchingTarget}
          onSwitchMode={handleSwitchMode}
          onKillExternal={handleKillExternal}
        />

        <ZapretCard
          t={t}
          mode={stableMode}
          binaryName={status.zapretBinaryName}
          selectedStrategy={config.selectedStrategy}
          strategies={strategies}
          disabled={isSwitching}
          onSelectStrategy={(file) => handleSelectStrategy(file, status.mode === "zapret")}
          onOpenTester={() => setSheet("tester")}
          onOpenOptions={() => setSheet("zapret-options")}
        />

        {tgProxy && (
          <TgProxyCard
            t={t}
            status={tgProxy}
            busy={togglingTg}
            onToggle={() => void handleToggleTgProxy()}
            onConnect={handleConnectTgProxy}
          />
        )}

        {systemDns && (
          <DnsCard
            t={t}
            status={systemDns}
            busy={updatingDns}
            onChange={(enabled, preset, customDns) =>
              void handleSystemDnsChange(enabled, preset, customDns)
            }
          />
        )}

        <VpnCard
          t={t}
          mode={stableMode}
          config={config}
          singBoxInstalled={status.singBoxInstalled}
          activeVpnId={status.activeVpnId}
          disabled={isSwitching || pinging || importing || downloadingSb || refreshingSubId !== null || status.testRunning}
          activeSubId={activeSubId}
          visibleProfiles={visibleProfiles}
          manualCount={manualCount}
          hideHosts={hideHosts}
          pinging={pinging}
          importing={importing}
          downloadingSb={downloadingSb}
          refreshingSubId={refreshingSubId}
          onVpnMode={handleVpnMode}
          onDownloadSingBox={handleDownloadSingBox}
          onToggleHideHosts={toggleHideHosts}
          onPingVisible={handlePingVisible}
          onImport={handleSmartImport}
          onSelectSubTab={setActiveSubId}
          onRefreshSub={handleRefreshSub}
          onDeleteSub={handleDeleteSub}
          onSelectProfile={handleSelectProfile}
          onConnectProfile={handleConnectProfile}
        />
      </main>
      </div>

      {mountedSheet && (
        <div
          className={`absolute inset-0 z-30 motion-fade-soft ${
            sheetVisible
              ? "opacity-100 blur-0"
              : "opacity-0 blur-[4px] pointer-events-none"
          }`}
        >
          {mountedSheet === "settings" && (
            <SettingsView
              t={t}
              lang={lang}
              onLangChange={setLangPersist}
              theme={theme}
              onThemeChange={setThemePersist}
              status={status}
              mode={stableMode}
              config={config}
              sortByPing={sortByPing}
              onSortByPingChange={setSortByPingPersist}
              onConfigChange={setConfig}
              onStatusChange={setStatus}
              onError={notifyError}
              appUpdate={appUpdate}
              updateProgress={updateProgress}
              installingUpdate={installingUpdate}
              updateError={updateError}
              onInstallUpdate={() => void handleInstallUpdate()}
              onUpdateFound={(info) => {
                setAppUpdate(info);
                setUpdateDismissed(false);
              }}
              onOpenOnboarding={() => setSheet("onboarding")}
              onClose={() => setSheet(null)}
            />
          )}
          {mountedSheet === "tester" && (
            <TesterSheet
              t={t}
              mode={stableMode}
              status={status}
              strategies={strategies}
              testProgress={testProgress}
              onApplyStrategy={(file) => handleSelectStrategy(file, false)}
              onError={notifyError}
              onClose={() => setSheet(null)}
            />
          )}
          {mountedSheet === "zapret-options" && (
            <ZapretOptionsSheet t={t} mode={stableMode} onError={notifyError} onClose={() => setSheet(null)} />
          )}
        </div>
      )}

    </div>
  );
}
