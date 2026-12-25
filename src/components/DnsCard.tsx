import React, { useEffect, useState } from "react";
import { Check, Globe } from "lucide-react";
import type { Dict } from "../i18n";
import type { DnsPreset, SystemDnsStatus } from "../types";
import { CustomSelect } from "./CustomSelect";

interface DnsCardProps {
  t: Dict;
  status: SystemDnsStatus;
  busy: boolean;
  onChange: (enabled: boolean, preset: DnsPreset, customDns: string) => void;
}

export const DnsCard: React.FC<DnsCardProps> = React.memo(({ t, status, busy, onChange }) => {
  const [selectedPreset, setSelectedPreset] = useState<DnsPreset>(status.preset || "cloudflare");
  const [customInput, setCustomInput] = useState(status.customDns ?? "");

  useEffect(() => {
    setSelectedPreset(status.preset || "cloudflare");
    setCustomInput(status.customDns ?? "");
  }, [status.preset, status.customDns]);

  const dnsOptions = [
    { value: "cloudflare", label: t.routingDnsCloudflare, badge: "1.1.1.1" },
    { value: "google", label: t.routingDnsGoogle, badge: "dns.google" },
    { value: "dns-ai", label: t.routingDnsAi, badge: "dns-ai.ru" },
    { value: "malw", label: t.routingDnsMalw, badge: "malw.link" },
    { value: "comss", label: t.routingDnsComss, badge: "comss.one" },
    { value: "custom", label: t.routingDnsCustom },
  ];

  const handlePresetChange = (value: string) => {
    const next = value as DnsPreset;
    setSelectedPreset(next);
    if (next === "custom") {
      return;
    }
    onChange(status.enabled, next, customInput.trim());
  };

  const handleToggle = () => {
    const nextEnabled = !status.enabled;
    if (nextEnabled && selectedPreset === "custom" && !customInput.trim()) {
      return;
    }
    onChange(nextEnabled, selectedPreset, customInput.trim());
  };

  const handleSaveCustom = () => {
    const trimmed = customInput.trim();
    if (!trimmed || busy) return;
    onChange(status.enabled, "custom", trimmed);
  };

  return (
    <section className="rounded-[22px] bg-[#141417] border border-white/[0.06] px-4 py-2.5 flex flex-col gap-2 shrink-0">
      <div className="flex items-center justify-between gap-2.5">
        <div className="flex items-center gap-2.5 min-w-0">
          <div
            className={`w-7 h-7 rounded-full flex items-center justify-center shrink-0 transition-colors duration-300 ${
              status.enabled ? "bg-[#30D158]/20 text-[#30D158]" : "bg-white/[0.05] text-white/45"
            }`}
          >
            <Globe className="w-3.5 h-3.5" />
          </div>
          <span className="text-[14px] font-semibold text-white/95 shrink-0">
            {t.dnsCardTitle}
          </span>
        </div>

        <div className="flex items-center gap-2 min-w-0 flex-1 justify-end">
          <div className="min-w-0 max-w-[190px] flex-1">
            <CustomSelect
              value={selectedPreset}
              options={dnsOptions}
              disabled={busy}
              onChange={handlePresetChange}
              accentIconClassName="text-[#30D158]"
              className="w-full px-3 py-1 text-[12px] bg-white/[0.04] border-white/[0.07] text-white/85 hover:border-white/[0.15]"
            />
          </div>

          <button
            type="button"
            role="switch"
            aria-checked={status.enabled}
            aria-label={t.dnsCardTitle}
            disabled={busy}
            onClick={handleToggle}
            className={`relative w-10 h-6 rounded-full transition-colors duration-250 cursor-pointer disabled:opacity-50 shrink-0 ${
              status.enabled ? "bg-[#30D158]" : "bg-white/[0.12] hover:bg-white/[0.18]"
            }`}
          >
            <span
              className={`block w-4.5 h-4.5 rounded-full bg-white shadow-sm transition-transform duration-250 ease-out ${
                status.enabled ? "translate-x-[19px]" : "translate-x-[3px]"
              }`}
            />
          </button>
        </div>
      </div>

      {selectedPreset === "custom" && (
        <form
          onSubmit={(e) => {
            e.preventDefault();
            handleSaveCustom();
          }}
          className="flex items-center gap-2"
        >
          <input
            type="text"
            value={customInput}
            onChange={(e) => setCustomInput(e.target.value)}
            disabled={busy}
            placeholder={t.routingDnsCustomPlaceholder}
            className="flex-1 min-w-0 rounded-[12px] bg-[#0e0e10] border border-white/[0.08] px-3 py-1.5 text-[12px] font-mono text-white placeholder:text-white/30 outline-none focus:border-white/25 transition disabled:opacity-50"
          />
          <button
            type="submit"
            disabled={busy || !customInput.trim()}
            title={t.routingDnsSave}
            className="w-8 h-8 rounded-[10px] bg-white/[0.08] hover:bg-white/[0.14] border border-white/[0.08] flex items-center justify-center text-white/85 hover:text-white transition cursor-pointer shrink-0 disabled:opacity-40"
          >
            <Check className="w-3.5 h-3.5" />
          </button>
        </form>
      )}
    </section>
  );
});
