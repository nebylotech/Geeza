import React, { useState } from "react";
import { Loader2 } from "lucide-react";
import { api } from "../../api";
import { translateError, type Dict } from "../../i18n";
import type { AppConfig, RoutingPreset, RoutingSettings, RuntimeStatus } from "../../types";
import { SegmentedControl } from "../SegmentedControl";

interface RoutingPanelProps {
  t: Dict;
  settings: RoutingSettings;
  status: RuntimeStatus;
  thumbClassName: string;
  activeItemClassName: string;
  onConfigChange: (config: AppConfig) => void;
  onStatusChange: (status: RuntimeStatus) => void;
}

export const RoutingPanel: React.FC<RoutingPanelProps> = ({
  t, settings, status, thumbClassName, activeItemClassName, onConfigChange, onStatusChange,
}) => {
  const [pending, setPending] = useState<RoutingPreset | null>(null);
  const [error, setError] = useState<unknown>(null);
  const selected: RoutingPreset = settings.enabled ? "recommended" : "allVpn";
  const disabled = pending !== null || status.mode === "switching" || status.vpnPaused || status.testRunning;

  const selectPreset = async (preset: RoutingPreset) => {
    if (disabled || preset === selected) return;
    setPending(preset);
    setError(null);
    try {
      onConfigChange(await api.applyRoutingPreset(preset));
      onStatusChange(await api.getStatus());
    } catch (e) {
      setError(e);
      try {
        onConfigChange(await api.getConfig());
        onStatusChange(await api.getStatus());
      } catch {

      }
    } finally {
      setPending(null);
    }
  };

  return (
    <section className="space-y-2">
      <div className="px-1 text-[11px] font-semibold uppercase tracking-[0.08em] text-white/35">
        {t.routingTitle}
      </div>
      <SegmentedControl<RoutingPreset>
        value={pending ?? selected}
        onChange={(preset) => void selectPreset(preset)}
        ariaLabel={t.routingTitle}
        disabled={disabled}
        containerClassName="rounded-full bg-[#151518] border border-white/[0.06]"
        paddingClassName="p-1.5"
        thumbClassName={thumbClassName}
        activeItemClassName={activeItemClassName}
        options={[
          { value: "recommended", label: t.routingRecommended },
          { value: "allVpn", label: t.routingReset },
        ]}
        itemClassName="flex items-center justify-center gap-1.5 py-3 px-2 rounded-full text-[13px] font-semibold"
      />
      {pending !== null && (
        <div role="status" className="px-1 flex items-center gap-1.5 text-[12px] text-white/40">
          <Loader2 className="w-3.5 h-3.5 animate-spin" />
          {t.routingSaving}
        </div>
      )}
      {error !== null && <p role="alert" className="px-1 text-[12px] text-[#ff867e]">{translateError(t, error)}</p>}
    </section>
  );
};
