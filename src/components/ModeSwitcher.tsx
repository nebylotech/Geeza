import React from "react";
import { AlertTriangle, ArrowDown, ArrowUp, Globe, Loader2, Power, X, Zap } from "lucide-react";
import { translateMessage, type Dict, type Lang } from "../i18n";
import type { AppConfig, AppMode, RuntimeStatus, VpnTraffic } from "../types";
import { CountryFlag, parseCountryFromName } from "./CountryFlag";
import { SegmentedControl } from "./SegmentedControl";
import { SmoothText } from "./SmoothText";

type StableMode = Exclude<AppMode, "switching">;

function formatBytes(bytes: number | undefined, t: Dict, lang: Lang): string {
  if (bytes === undefined) return t.trafficUnavailable;
  const units = [t.trafficBytes, t.trafficKiB, t.trafficMiB, t.trafficGiB, t.trafficTiB];
  const index = Math.min(units.length - 1, bytes > 0 ? Math.floor(Math.log(bytes) / Math.log(1024)) : 0);
  const amount = new Intl.NumberFormat(lang, { maximumFractionDigits: index === 0 ? 0 : 1 })
    .format(bytes / 1024 ** index);
  return `${amount} ${units[index]}`;
}

interface ModeSwitcherProps {
  t: Dict;
  status: RuntimeStatus;
  traffic: VpnTraffic | null;
  lang: Lang;
  stableMode: StableMode;
  config: AppConfig;
  isSwitching: boolean;
  switchingTarget: AppMode | null;
  onSwitchMode: (mode: AppMode) => void;
  onKillExternal: (proc: string) => void;
}

export const ModeSwitcher: React.FC<ModeSwitcherProps> = ({
  t,
  status,
  traffic,
  lang,
  stableMode,
  config,
  isSwitching,
  switchingTarget,
  onSwitchMode,
  onKillExternal,
}) => {
  const transitioning = status.mode === "switching" || switchingTarget !== null || status.vpnPaused;
  const hasConflicts =
    status.conflicts.externalProcesses.length > 0 ||
    status.conflicts.conflictingServices.length > 0;

  const activeVpnParsed = status.activeVpnName
    ? parseCountryFromName(status.activeVpnName)
    : null;

  const visualMode: StableMode =
    isSwitching && switchingTarget && switchingTarget !== "switching"
      ? switchingTarget
      : stableMode;

  const modeOptions: Array<{
    value: StableMode;
    label: string;
    icon: React.ReactNode;
  }> = [
    { value: "off", label: t.modeDisabled, icon: <Power className="w-4 h-4" /> },
    { value: "zapret", label: t.trayModeZapret, icon: <Zap className="w-4 h-4" /> },
    { value: "vpn", label: t.trayModeVpn, icon: <Globe className="w-4 h-4" /> },
  ];

  const segmentedOptions = modeOptions.map((m) => {
    const isTargetLoading = isSwitching && switchingTarget === m.value;
    return {
      value: m.value,
      label: m.label,
      iconKey: isTargetLoading ? "spin" : "icon",
      icon: isTargetLoading ? <Loader2 className="w-4 h-4 animate-spin" /> : m.icon,
    };
  });

  const sliderThemeClass =
    visualMode === "vpn"
      ? "bg-[#0A84FF] shadow-[0_4px_20px_rgba(10,132,255,0.45)]"
      : visualMode === "zapret"
      ? "bg-[#FF8A00] shadow-[0_4px_20px_rgba(255,138,0,0.42)]"
      : "bg-white/[0.12] shadow-none";

  return (
    <section className="space-y-3 shrink-0">

      <SegmentedControl<StableMode>
        value={visualMode}
        onChange={(m) => {
          if (isSwitching && m !== "off") return;
          onSwitchMode(m);
        }}
        disabled={status.testRunning}
        containerClassName="rounded-full bg-[#151518] border border-white/[0.06]"
        paddingClassName="p-1.5"
        thumbClassName={sliderThemeClass}
        ariaLabel={t.workModeAria}
        options={segmentedOptions}
        itemClassName="flex items-center justify-center gap-2 py-2.5 rounded-full text-[14px] font-semibold duration-[800ms]"
        activeItemClassName={visualMode === "zapret" ? "text-black" : "text-white"}
        inactiveItemClassName="text-white/50 hover:text-white/85"
      />

      <div className="px-1.5 h-5 flex items-center justify-between text-[13px] text-white/55">
        {(() => {
          const statusText =
            transitioning
              ? status.vpnPaused ? t.vpnPaused : switchingTarget === "vpn" ? t.vpnConnecting : t.modeSwitching
              : stableMode === "zapret"
              ? `Zapret • ${status.activeStrategy ?? config.selectedStrategy ?? t.active}`
              : stableMode === "vpn"
              ? `${status.vpnMode === "tun" ? "TUN" : "Proxy"} • ${
                  activeVpnParsed?.cleanName ?? t.connected
                }`
              : t.allStopped;
          const showFlag = !transitioning && stableMode === "vpn" && !!activeVpnParsed;
          return (
            <div className="flex items-center gap-2 min-w-0 flex-1">
              <span
                className={`relative inline-flex items-center justify-center h-[18px] shrink-0 transition-[width] duration-[550ms] ease-swift ${
                  showFlag ? "w-[18px]" : "w-2"
                }`}
              >
                <span
                  className={`absolute w-2 h-2 rounded-full motion-fade-soft ${
                    showFlag ? "opacity-0 blur-[2px]" : "opacity-100 blur-0"
                  } ${
                    transitioning ? "bg-white/35" : stableMode === "zapret"
                      ? "bg-[#FF8A00]"
                      : stableMode === "vpn"
                      ? "bg-[#0A84FF]"
                      : "bg-white/30"
                  }`}
                />
                <span
                  key={activeVpnParsed?.code ?? "none"}
                  className={`absolute inset-0 inline-flex items-center justify-center motion-fade-soft ${
                    showFlag
                      ? "opacity-100 blur-0 animate-text-in"
                      : "opacity-0 blur-[3px] pointer-events-none"
                  }`}
                >
                  {activeVpnParsed && <CountryFlag code={activeVpnParsed.code} size={18} />}
                </span>
              </span>
              <SmoothText text={statusText} className="min-w-0 flex-1" />
            </div>
          );
        })()}
        {(() => {
          if (transitioning) {
            return <Loader2 className="w-4 h-4 shrink-0 ml-3 animate-spin text-white/50" />;
          }
          const wdActive =
            stableMode === "zapret" ||
            (!isSwitching &&
              (status.conflicts.windivertService.state === "RUNNING" ||
                status.conflicts.windivertService.state === "START_PENDING" ||
                status.conflicts.winwsRunning));
          const vpnActive = stableMode === "vpn";
          const dotColor = wdActive
            ? "bg-[#FF8A00]"
            : vpnActive
            ? "bg-[#0A84FF]"
            : "bg-white/30";
          const label = wdActive
            ? "WinDivert"
            : vpnActive
            ? status.vpnMode === "tun"
              ? "TUN"
              : "Proxy"
            : t.statusClean;
          return (
            <span className="shrink-0 ml-3 flex items-center gap-1.5 text-[12px] text-white/50">
              <span
                className={`w-2 h-2 rounded-full transition-colors duration-[800ms] ${dotColor}`}
              />
              <SmoothText text={label} align="right" animateWidth />
            </span>
          );
        })()}
      </div>

      {status.mode === "vpn" && !transitioning && (
        <div className="mx-auto grid w-max grid-cols-2 gap-6 text-[11px] text-white/45 tabular-nums">
          <div className="grid grid-cols-[12px_68px_78px] items-center gap-1.5">
            <ArrowDown className="w-3 h-3 text-white/35" />
            <span className="truncate">{t.trafficDownloaded}</span>
            <span className="font-mono font-medium text-[12px] text-left text-white/85 whitespace-nowrap">
              {formatBytes(traffic?.downloadedBytes, t, lang)}
            </span>
          </div>
          <div className="grid grid-cols-[12px_68px_78px] items-center gap-1.5">
            <ArrowUp className="w-3 h-3 text-white/35" />
            <span className="truncate">{t.trafficUploaded}</span>
            <span className="font-mono font-medium text-[12px] text-left text-white/85 whitespace-nowrap">
              {formatBytes(traffic?.uploadedBytes, t, lang)}
            </span>
          </div>
        </div>
      )}

      {status.lastError && (
        <div className="px-3.5 py-2.5 rounded-2xl bg-[#FF453A]/12 border border-[#FF453A]/30 text-[13px] text-[#ff867e] flex items-start gap-2.5">
          <AlertTriangle className="w-4 h-4 shrink-0 mt-0.5 text-[#FF453A]" />
          <span className="break-words leading-snug">
            {translateMessage(t, status.lastError)}
          </span>
        </div>
      )}

      {hasConflicts && (
        <div className="px-1 flex flex-wrap items-center gap-1.5">
          <span className="text-[12px] text-[#FF8A00]/90 mr-0.5">{t.conflict}</span>
          {status.conflicts.externalProcesses.map((proc) => (
            <button
              key={proc}
              onClick={() => onKillExternal(proc)}
              className="inline-flex items-center gap-1 px-2.5 py-1 rounded-full bg-[#FF8A00]/15 hover:bg-[#FF453A]/25 border border-[#FF8A00]/30 text-[12px] text-[#FF8A00] hover:text-[#ff867e] transition cursor-pointer"
              title={`${t.killProcess} ${proc}`}
            >
              <code>{proc}</code>
              <X className="w-3.5 h-3.5" />
            </button>
          ))}
          {status.conflicts.conflictingServices.map((svc) => (
            <span
              key={svc}
              className="px-2.5 py-1 rounded-full bg-[#FF453A]/15 border border-[#FF453A]/30 text-[12px] text-[#ff867e]"
            >
              {svc}
            </span>
          ))}
        </div>
      )}
    </section>
  );
};
