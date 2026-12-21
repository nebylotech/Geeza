import React, { useState } from "react";
import {
  Activity,
  Download,
  Eye,
  EyeOff,
  Globe,
  Plus,
  RefreshCw,
  X,
} from "lucide-react";
import type { Dict } from "../i18n";
import type { AppConfig, AppMode, VpnMode, VpnProfile } from "../types";
import { CountryFlag, parseCountryFromName } from "./CountryFlag";
import { PixelHost } from "./PixelHost";
import { SegmentedControl } from "./SegmentedControl";
import { SmoothText } from "./SmoothText";

interface VpnCardProps {
  t: Dict;
  mode: AppMode;
  config: AppConfig;
  singBoxInstalled: boolean;
  activeVpnId: string | null;
  disabled: boolean;
  activeSubId: string | null;
  visibleProfiles: VpnProfile[];
  manualCount: number;
  hideHosts: boolean;
  pinging: boolean;
  importing: boolean;
  downloadingSb: boolean;
  refreshingSubId: string | null;
  onVpnMode: (mode: VpnMode) => void;
  onDownloadSingBox: () => void;
  onToggleHideHosts: () => void;
  onPingVisible: () => void;
  onImport: (text: string) => Promise<string | null>;
  onSelectSubTab: (subId: string) => void;
  onRefreshSub: (subId: string) => void;
  onDeleteSub: (subId: string) => void;
  onSelectProfile: (id: string) => void;
  onConnectProfile: (id: string) => void;
}

export const VpnCard: React.FC<VpnCardProps> = ({
  t,
  mode,
  config,
  singBoxInstalled,
  activeVpnId,
  disabled,
  activeSubId,
  visibleProfiles,
  manualCount,
  hideHosts,
  pinging,
  importing,
  downloadingSb,
  refreshingSubId,
  onVpnMode,
  onDownloadSingBox,
  onToggleHideHosts,
  onPingVisible,
  onImport,
  onSelectSubTab,
  onRefreshSub,
  onDeleteSub,
  onSelectProfile,
  onConnectProfile,
}) => {
  const [showAddVpn, setShowAddVpn] = useState(false);
  const [importInput, setImportInput] = useState("");
  const [importError, setImportError] = useState<string | null>(null);

  const isZapretAccent = mode === "zapret";
  const isVpnAccent = mode === "vpn";
  const accentThumbClass = isZapretAccent
    ? "bg-[#FF8A00] shadow-[0_2px_12px_rgba(255,138,0,0.38)]"
    : isVpnAccent
    ? "bg-[#0A84FF] shadow-[0_2px_12px_rgba(10,132,255,0.38)]"
    : "bg-white/[0.14] shadow-none";
  const accentBarColor = isZapretAccent
    ? "bg-[#FF8A00]"
    : isVpnAccent
    ? "bg-[#0A84FF]"
    : "bg-white/55";
  const accentPrimaryBtnClass = isZapretAccent
    ? "bg-[#FF8A00] hover:bg-[#ff9b24] border-[#FF8A00] text-black"
    : isVpnAccent
    ? "bg-[#0A84FF] hover:bg-[#2192ff] border-[#0A84FF] text-white"
    : "bg-white/[0.14] hover:bg-white/[0.2] border-white/[0.14] text-white";
  const accentFocusBorder = isZapretAccent
    ? "focus:border-[#FF8A00]/65"
    : isVpnAccent
    ? "focus:border-[#0A84FF]/65"
    : "focus:border-white/35";
  const accentDotBg = isZapretAccent
    ? "bg-[#FF8A00]"
    : isVpnAccent
    ? "bg-[#0A84FF]"
    : "bg-white/80";
  const accentPingActiveClass = isZapretAccent
    ? "bg-[#FF8A00]/20 text-[#FF8A00] border-[#FF8A00]/45"
    : isVpnAccent
    ? "bg-[#0A84FF]/20 text-[#0A84FF] border-[#0A84FF]/45"
    : "bg-white/[0.14] text-white border-white/30";
  const accentRippleBorder = isZapretAccent
    ? "border-[#FF8A00]/70"
    : isVpnAccent
    ? "border-[#0A84FF]/70"
    : "border-white/60";

  const handleImportSubmit = async () => {
    if (!importInput.trim() || importing || disabled) return;
    setImportError(null);
    const err = await onImport(importInput);
    if (err === null) {
      setImportInput("");
      setShowAddVpn(false);
    } else {
      setImportError(err);
    }
  };

  return (
    <section className="flex-1 min-h-0 flex flex-col rounded-[22px] bg-[#141417] border border-white/[0.06] overflow-hidden">

      <div className="px-4 py-3.5 flex items-center justify-between gap-2 shrink-0">
        <div className="flex items-center gap-2.5">
          <span className="text-[15px] font-semibold text-white/95">VPN</span>
          <SegmentedControl<VpnMode>
            value={config.vpnMode}
            onChange={onVpnMode}
            disabled={disabled}
            ariaLabel={t.vpnModeAria}
            containerClassName="rounded-full bg-[#1c1c20] border border-white/[0.05] text-[12px]"
            paddingClassName="p-0.5"
            thumbClassName={accentThumbClass}
            options={[
              { value: "tun", label: "TUN" },
              { value: "proxy", label: "Proxy" },
            ]}
            itemClassName="px-3 py-1 rounded-full font-semibold duration-[800ms]"
            activeItemClassName={isZapretAccent ? "text-black" : "text-white"}
            inactiveItemClassName="text-white/45 hover:text-white/80"
          />
        </div>

        <div className="flex items-center gap-1.5">
          {!singBoxInstalled && (
            <button
              onClick={onDownloadSingBox}
              disabled={disabled || downloadingSb}
              className="flex items-center gap-1.5 px-3 py-1.5 rounded-full bg-[#0A84FF] hover:bg-[#2192ff] text-white text-[12px] font-medium cursor-pointer disabled:opacity-50"
            >
              <Download className="w-3.5 h-3.5" />
              {downloadingSb ? "..." : "sing-box"}
            </button>
          )}

          <button
            onClick={onToggleHideHosts}
            className={`w-8.5 h-8.5 rounded-full flex items-center justify-center border transition cursor-pointer ${
              hideHosts
                ? "bg-white/[0.12] border-white/[0.12] text-white"
                : "bg-white/[0.045] hover:bg-white/[0.1] border-white/[0.05] text-white/65 hover:text-white"
            }`}
            title={hideHosts ? t.showHosts : t.hideHosts}
          >
            <span key={hideHosts ? "off" : "on"} className="animate-icon-pop inline-flex">
              {hideHosts ? <EyeOff className="w-4 h-4" /> : <Eye className="w-4 h-4" />}
            </span>
          </button>

          <button
            onClick={onPingVisible}
            disabled={disabled || pinging || visibleProfiles.length === 0}
            className={`relative w-8.5 h-8.5 rounded-full flex items-center justify-center border transition-colors duration-[500ms] cursor-pointer disabled:cursor-default ${
              pinging
                ? accentPingActiveClass
                : "bg-white/[0.045] hover:bg-white/[0.1] border-white/[0.05] text-white/65 hover:text-white disabled:opacity-30"
            }`}
            title={t.pingSub}
          >
            {pinging && (
              <span
                className={`absolute inset-0 rounded-full border animate-ping-ripple pointer-events-none ${accentRippleBorder}`}
              />
            )}
            <Activity className={`w-4 h-4 ${pinging ? "animate-ping-activity" : ""}`} />
          </button>

          <button
            onClick={() => setShowAddVpn((v) => !v)}
            className={`flex items-center gap-1.5 px-3.5 py-1.5 rounded-full border text-[13px] font-medium transition-colors duration-[500ms] cursor-pointer ${
              showAddVpn
                ? accentPrimaryBtnClass
                : "bg-white/[0.06] hover:bg-white/[0.12] border-white/[0.07] text-white"
            }`}
          >
            <Plus
              className={`w-3.5 h-3.5 shrink-0 motion-twist ${
                showAddVpn ? "rotate-45" : "rotate-0"
              }`}
            />
            <SmoothText text={t.add} animateWidth />
          </button>
        </div>
      </div>

      <div
        className={`grid motion-collapse shrink-0 ${
          showAddVpn ? "grid-rows-[1fr] opacity-100" : "grid-rows-[0fr] opacity-0 pointer-events-none"
        }`}
      >
        <div className="overflow-hidden">
          <div className="px-4 pb-3.5 space-y-2.5">
            <textarea
              value={importInput}
              onChange={(e) => {
                setImportInput(e.target.value);
                if (importError) setImportError(null);
              }}
              onKeyDown={(e) => {
                if (e.key === "Enter" && !e.shiftKey) {
                  e.preventDefault();
                  handleImportSubmit();
                }
              }}
              rows={1}
              placeholder={t.importPlaceholder}
              className={`w-full resize-none rounded-xl bg-[#0e0e11] border border-white/[0.09] px-3.5 py-2 text-[13px] font-mono leading-snug text-white placeholder:text-white/30 focus:outline-none transition-colors duration-300 ${accentFocusBorder}`}
            />
            {importError && (
              <p className="text-[12px] text-[#ff867e] leading-snug animate-text-in">
                {importError}
              </p>
            )}
            <div className="flex justify-end gap-2">
              <button
                onClick={() => setShowAddVpn(false)}
                className="px-3 py-1.5 rounded-full text-[13px] text-white/50 hover:text-white transition cursor-pointer"
              >
                {t.cancel}
              </button>
              <button
                onClick={handleImportSubmit}
                disabled={disabled || importing}
                className={`px-4 py-1.5 rounded-full border text-[13px] font-semibold transition-colors duration-[500ms] cursor-pointer disabled:opacity-50 ${accentPrimaryBtnClass}`}
              >
                {importing ? t.loading : t.import}
              </button>
            </div>
          </div>
        </div>
      </div>

      {(config.subscriptions.length > 0 || manualCount > 0) && (
        <div className="px-4 pb-2.5 flex items-center gap-2 overflow-x-auto shrink-0">
          {config.subscriptions.map((sub) => {
            const isActiveTab = activeSubId === sub.id;
            return (
              <div
                key={sub.id}
                onClick={() => onSelectSubTab(sub.id)}
                className={`inline-flex items-center gap-2 px-3 py-1.5 rounded-full border text-[13px] transition shrink-0 cursor-pointer ${
                  isActiveTab
                    ? "bg-white/[0.09] border-white/[0.14] text-white"
                    : "bg-white/[0.03] hover:bg-white/[0.07] border-white/[0.05] text-white/55 hover:text-white/85"
                }`}
              >
                <span className="max-w-[150px] truncate font-medium">{sub.name}</span>
                <span className="text-[12px] font-mono text-white/40">{sub.profileCount}</span>
                <button
                  onClick={(e) => {
                    e.stopPropagation();
                    onRefreshSub(sub.id);
                  }}
                  disabled={disabled || refreshingSubId === sub.id}
                  className="text-white/45 hover:text-white transition cursor-pointer"
                  title={t.refreshSub}
                >
                  <RefreshCw
                    className={`w-3.5 h-3.5 ${
                      refreshingSubId === sub.id ? "animate-spin text-[#0A84FF]" : ""
                    }`}
                  />
                </button>
                <button
                  disabled={disabled}
                  onClick={(e) => {
                    e.stopPropagation();
                    onDeleteSub(sub.id);
                  }}
                  className="text-white/35 hover:text-[#FF453A] transition cursor-pointer"
                  title={t.deleteSub}
                >
                  <X className="w-3.5 h-3.5" />
                </button>
              </div>
            );
          })}

          {manualCount > 0 && config.subscriptions.length > 0 && (
            <button
              onClick={() => onSelectSubTab("__manual__")}
              className={`inline-flex items-center gap-2 px-3 py-1.5 rounded-full border text-[13px] transition shrink-0 cursor-pointer ${
                activeSubId === "__manual__"
                  ? "bg-white/[0.09] border-white/[0.14] text-white"
                  : "bg-white/[0.03] hover:bg-white/[0.07] border-white/[0.05] text-white/55 hover:text-white/85"
              }`}
            >
              <span className="font-medium">{t.manual}</span>
              <span className="text-[12px] font-mono text-white/40">{manualCount}</span>
            </button>
          )}
        </div>
      )}

      <div
        key={activeSubId ?? "all"}
        className="animate-list-fade flex-1 overflow-y-auto px-3 pb-3 space-y-1"
      >
        {visibleProfiles.length === 0 ? (
          <div className="h-full flex flex-col items-center justify-center text-center p-6">
            <Globe className="w-8 h-8 text-white/15 mb-2.5" />
            <div className="text-[15px] font-medium text-white/65">{t.noServers}</div>
            <div className="text-[13px] text-white/40 mt-1">{t.noServersHint}</div>
          </div>
        ) : (
          visibleProfiles.map((p) => {
            const selected = (mode === "vpn" ? activeVpnId : config.selectedVpnId) === p.id;
            const { code, cleanName } = parseCountryFromName(p.name);
            return (
              <div
                key={p.id}
                onClick={() => { if (!disabled) onSelectProfile(p.id); }}
                onDoubleClick={() => { if (!disabled) onConnectProfile(p.id); }}
                className={`group relative flex items-center justify-between px-3.5 py-2.5 rounded-[16px] transition cursor-pointer ${
                  selected
                    ? "bg-white/[0.065] border border-white/[0.07]"
                    : "border border-transparent hover:bg-white/[0.035]"
                }`}
              >

                {selected && (
                  <span
                    className={`absolute left-0 top-1/2 -translate-y-1/2 w-[3px] h-7 rounded-r-full transition-colors duration-[1000ms] ${accentBarColor}`}
                  />
                )}

                <div className="flex items-center gap-3 min-w-0">
                  <CountryFlag code={code} size={32} />
                  <div className="min-w-0">
                    <div
                      className={`text-[14px] font-medium truncate ${
                        selected ? "text-white" : "text-white/90"
                      }`}
                    >
                      {cleanName}
                    </div>
                    <div className="flex items-center gap-2 mt-0.5 min-w-0">
                      <span className="text-[11px] uppercase font-semibold tracking-wider text-white/40 shrink-0">
                        {p.protocol}
                      </span>
                      <span className="text-white/20 text-[11px] shrink-0">•</span>
                      <PixelHost
                        host={p.server}
                        hidden={hideHosts}
                        hiddenLabel={t.hidden}
                      />
                    </div>
                  </div>
                </div>

                <div className="flex items-center shrink-0 ml-3">
                  {pinging ? (
                    <div
                      key="pinging"
                      className="animate-icon-pop flex items-center gap-1 px-2.5 py-1 rounded-full bg-white/[0.06]"
                      title={t.pingChecking}
                    >
                      <span className={`w-1.5 h-1.5 rounded-full ping-dot ${accentDotBg}`} />
                      <span
                        className={`w-1.5 h-1.5 rounded-full ping-dot ping-dot-2 ${accentDotBg}`}
                      />
                      <span
                        className={`w-1.5 h-1.5 rounded-full ping-dot ping-dot-3 ${accentDotBg}`}
                      />
                    </div>
                  ) : p.latencyMs !== null ? (
                    <span
                      key={p.latencyMs}
                      className={`animate-text-swap text-[12px] font-mono font-medium px-2.5 py-0.5 rounded-full ${
                        p.latencyMs < 120
                          ? "bg-[#30D158]/14 text-[#30D158]"
                          : p.latencyMs < 280
                          ? "bg-[#FF8A00]/14 text-[#FF9F0A]"
                          : "bg-[#FF453A]/14 text-[#FF453A]"
                      }`}
                    >
                      {p.latencyMs} ms
                    </span>
                  ) : null}
                </div>
              </div>
            );
          })
        )}
      </div>
    </section>
  );
};
