import React, { useState } from "react";
import { ChevronDown, Loader2, Plus, RotateCcw, Trash2, X } from "lucide-react";
import { api } from "../../api";
import { translateError, type Dict } from "../../i18n";
import type {
  AppConfig,
  RoutingAction,
  RoutingPreset,
  RoutingSettings,
  RuntimeStatus,
} from "../../types";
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

const CATEGORY_ITEMS: Array<{ id: string; labelKey: keyof Dict }> = [
  { id: "geosite-category-ru", labelKey: "routingCatRu" },
  { id: "legiz-ru-bundle", labelKey: "routingCatGeoblockRu" },
  { id: "geosite-youtube", labelKey: "routingCatYoutube" },
  { id: "geosite-telegram", labelKey: "routingCatTelegram" },
  { id: "geosite-github", labelKey: "routingCatGithub" },
  { id: "geosite-google-deepmind", labelKey: "routingCatGoogleAi" },
  { id: "geosite-google-play", labelKey: "routingCatGooglePlay" },
  { id: "geosite-twitch", labelKey: "routingCatTwitch" },
  { id: "geosite-steam", labelKey: "routingCatSteam" },
  { id: "geosite-epicgames", labelKey: "routingCatEpic" },
  { id: "geosite-riot", labelKey: "routingCatRiot" },
  { id: "geosite-category-games", labelKey: "routingCatGames" },
  { id: "geosite-apple", labelKey: "routingCatApple" },
  { id: "geosite-microsoft", labelKey: "routingCatMicrosoft" },
  { id: "geosite-pinterest", labelKey: "routingCatPinterest" },
  { id: "geosite-category-ads-all", labelKey: "routingCatAds" },
  { id: "legiz-torrent-clients", labelKey: "routingCatTorrent" },
];

type BypassKind = "app" | "ip" | "domain";

function classifyBypassEntry(raw: string): { kind: BypassKind; value: string } | null {
  const cleaned = raw.trim().replace(/^["']+|["']+$/g, "").trim();
  if (!cleaned) return null;

  const isUrl = /^https?:\/\//i.test(cleaned);
  if (!isUrl && (cleaned.includes("\\") || /^[a-zA-Z]:/.test(cleaned) || /\.exe$/i.test(cleaned))) {
    return { kind: "app", value: cleaned };
  }

  const ipv4Cidr = /^(\d{1,3}\.){3}\d{1,3}(\/\d{1,2})?$/;
  const ipv6Cidr = /^[0-9a-fA-F:]+(\/\d{1,3})?$/;
  if (ipv4Cidr.test(cleaned) || (cleaned.includes(":") && !isUrl && ipv6Cidr.test(cleaned))) {
    return { kind: "ip", value: cleaned };
  }

  return { kind: "domain", value: cleaned };
}

function dedupAppend(list: string[], items: string[]): string[] {
  const out = [...list];
  for (const item of items) {
    if (!out.some((existing) => existing.toLowerCase() === item.toLowerCase())) {
      out.push(item);
    }
  }
  return out;
}

export const RoutingPanel: React.FC<RoutingPanelProps> = ({
  t,
  settings,
  status,
  thumbClassName,
  activeItemClassName,
  onConfigChange,
  onStatusChange,
}) => {
  const [pending, setPending] = useState(false);
  const [showCategories, setShowCategories] = useState(true);
  const [bypassInput, setBypassInput] = useState("");
  const [error, setError] = useState<unknown>(null);

  const bypassDomains = settings.bypassDomains ?? [];
  const bypassIps = settings.bypassIps ?? [];
  const bypassApps = settings.bypassApps ?? [];
  const totalBypass = bypassApps.length + bypassDomains.length + bypassIps.length;

  const selected: RoutingPreset = settings.enabled ? "recommended" : "allVpn";
  const disabled = pending || status.mode === "switching" || status.vpnPaused || status.testRunning;

  const commitPreset = async (preset: RoutingPreset) => {
    if (disabled) return;
    setPending(true);
    setError(null);
    try {
      onConfigChange(await api.applyRoutingPreset(preset));
      onStatusChange(await api.getStatus());
    } catch (e) {
      setError(e);
      try {
        onConfigChange(await api.getConfig());
        onStatusChange(await api.getStatus());
      } catch {}
    } finally {
      setPending(false);
    }
  };

  const commitSettings = async (next: RoutingSettings) => {
    if (disabled) return;
    setPending(true);
    setError(null);
    try {
      onConfigChange(await api.updateRoutingSettings(next));
      onStatusChange(await api.getStatus());
    } catch (e) {
      setError(e);
      try {
        onConfigChange(await api.getConfig());
        onStatusChange(await api.getStatus());
      } catch {}
    } finally {
      setPending(false);
    }
  };

  const setCategoryAction = (id: string, action: RoutingAction) => {
    const nextActions = { ...settings.actions, [id]: action };
    void commitSettings({
      ...settings,
      enabled: true,
      fallback: "proxy",
      actions: nextActions,
      bypassDomains,
      bypassIps,
      bypassApps,
    });
  };

  const handleAddBypass = async () => {
    if (disabled || !bypassInput.trim()) return;
    const tokens = bypassInput
      .split(/[\r\n,;]+/)
      .map((s) => s.trim())
      .filter(Boolean);
    const nextApps: string[] = [];
    const nextIps: string[] = [];
    const nextDomains: string[] = [];

    for (const token of tokens) {
      const classified = classifyBypassEntry(token);
      if (!classified) continue;
      if (classified.kind === "app") nextApps.push(classified.value);
      else if (classified.kind === "ip") nextIps.push(classified.value);
      else nextDomains.push(classified.value);
    }

    if (nextApps.length === 0 && nextIps.length === 0 && nextDomains.length === 0) return;

    await commitSettings({
      ...settings,
      bypassApps: dedupAppend(bypassApps, nextApps),
      bypassIps: dedupAppend(bypassIps, nextIps),
      bypassDomains: dedupAppend(bypassDomains, nextDomains),
    });
    setBypassInput("");
  };

  const handleRemoveBypass = (kind: BypassKind, value: string) => {
    void commitSettings({
      ...settings,
      bypassApps: kind === "app" ? bypassApps.filter((x) => x !== value) : bypassApps,
      bypassIps: kind === "ip" ? bypassIps.filter((x) => x !== value) : bypassIps,
      bypassDomains: kind === "domain" ? bypassDomains.filter((x) => x !== value) : bypassDomains,
    });
  };

  const handleClearBypass = () => {
    void commitSettings({
      ...settings,
      bypassApps: [],
      bypassIps: [],
      bypassDomains: [],
    });
  };

  const bypassItems: Array<{ kind: BypassKind; value: string }> = [
    ...bypassApps.map((value) => ({ kind: "app" as const, value })),
    ...bypassDomains.map((value) => ({ kind: "domain" as const, value })),
    ...bypassIps.map((value) => ({ kind: "ip" as const, value })),
  ];

  return (
    <section className="space-y-2">
      <div className="px-1 text-[11px] font-semibold uppercase tracking-[0.08em] text-white/35">
        {t.routingTitle}
      </div>
      <div className="rounded-[20px] bg-white/[0.03] border border-white/[0.07] p-3.5 space-y-3">
        <SegmentedControl<RoutingPreset>
          value={selected}
          onChange={(preset) => {
            if (preset !== selected) void commitPreset(preset);
          }}
          ariaLabel={t.routingTitle}
          disabled={disabled}
          containerClassName="rounded-full bg-[#151518] border border-white/[0.06]"
          paddingClassName="p-1"
          thumbClassName={thumbClassName}
          activeItemClassName={activeItemClassName}
          options={[
            { value: "recommended", label: t.routingRecommended },
            { value: "allVpn", label: t.routingReset },
          ]}
          itemClassName="flex items-center justify-center gap-1.5 py-2.5 px-3 rounded-full text-[13px] font-semibold"
        />

        <p className="px-0.5 text-[12px] text-white/45 leading-snug">
          {selected === "recommended" ? t.routingRecommendedDesc : t.routingAllDesc}
        </p>

        {selected === "recommended" && (
          <div className="space-y-2.5 pt-0.5">
            <div className="flex items-center justify-between gap-2 pt-2 border-t border-white/[0.06]">
              <button
                type="button"
                onClick={() => setShowCategories((prev) => !prev)}
                className="flex items-center gap-1.5 text-[12.5px] font-medium text-white/85 hover:text-white transition cursor-pointer"
              >
                <ChevronDown
                  className={`w-3.5 h-3.5 text-white/45 motion-twist ${
                    showCategories ? "rotate-180" : "rotate-0"
                  }`}
                />
                <span>{t.routingCategories}</span>
              </button>
              <button
                type="button"
                disabled={disabled}
                onClick={() => void commitPreset("recommended")}
                className="flex items-center gap-1 text-[11px] text-white/45 hover:text-white/80 transition cursor-pointer disabled:opacity-50"
              >
                <RotateCcw className="w-3 h-3" />
                <span>{t.routingResetDefaults}</span>
              </button>
            </div>

            <div
              className={`grid motion-collapse ${
                showCategories ? "grid-rows-[1fr] opacity-100" : "grid-rows-[0fr] opacity-0"
              }`}
            >
              <div className="overflow-hidden">
                <div className="space-y-1.5 pt-1 max-h-64 overflow-y-auto pr-0.5">
                  {CATEGORY_ITEMS.map((cat) => {
                    const current = settings.actions[cat.id] ?? "off";
                    return (
                      <div
                        key={cat.id}
                        className="flex items-center justify-between gap-2 rounded-[12px] bg-white/[0.025] border border-white/[0.05] px-2.5 py-1.5"
                      >
                        <span className="text-[12px] text-white/85 truncate min-w-0">
                          {t[cat.labelKey]}
                        </span>
                        <div className="flex items-center gap-0.5 rounded-full bg-black/40 p-0.5 shrink-0">
                          {(
                            [
                              { value: "direct", label: t.routingActionDirect },
                              { value: "proxy", label: t.routingActionProxy },
                              { value: "block", label: t.routingActionBlock },
                            ] as const
                          ).map((opt) => {
                            const active = current === opt.value;
                            return (
                              <button
                                key={opt.value}
                                type="button"
                                disabled={disabled}
                                onClick={() => setCategoryAction(cat.id, opt.value)}
                                className={`px-2 py-0.5 rounded-full text-[10.5px] font-semibold transition cursor-pointer disabled:opacity-50 ${
                                  active
                                    ? opt.value === "proxy"
                                      ? "bg-[#0A84FF] text-white"
                                      : opt.value === "block"
                                        ? "bg-[#FF453A] text-white"
                                        : "bg-[#30D158] text-black"
                                    : "text-white/45 hover:text-white/80"
                                }`}
                              >
                                {opt.label}
                              </button>
                            );
                          })}
                        </div>
                      </div>
                    );
                  })}
                </div>
              </div>
            </div>
          </div>
        )}
      </div>

      <div className="rounded-[20px] bg-white/[0.03] border border-white/[0.07] p-3.5 space-y-2.5">
        <div className="flex items-start justify-between gap-2">
          <div className="min-w-0">
            <div className="text-[12.5px] font-semibold text-white/90">{t.routingBypassTitle}</div>
            <p className="text-[11.5px] text-white/45 leading-snug mt-0.5">
              {t.routingBypassDesc}
            </p>
          </div>
          {totalBypass > 0 && (
            <button
              type="button"
              disabled={disabled}
              onClick={handleClearBypass}
              className="flex items-center gap-1 text-[11px] text-white/40 hover:text-[#ff867e] transition cursor-pointer shrink-0 disabled:opacity-50"
            >
              <Trash2 className="w-3 h-3" />
              <span>{t.routingBypassClear}</span>
            </button>
          )}
        </div>

        <form
          onSubmit={(e) => {
            e.preventDefault();
            void handleAddBypass();
          }}
          className="flex items-center gap-2"
        >
          <input
            type="text"
            value={bypassInput}
            onChange={(e) => setBypassInput(e.target.value)}
            disabled={disabled}
            placeholder={t.routingBypassPlaceholder}
            className="flex-1 min-w-0 rounded-[12px] bg-[#151518] border border-white/[0.08] px-3 py-2 text-[12px] text-white placeholder:text-white/30 outline-none focus:border-white/25 transition disabled:opacity-50"
          />
          <button
            type="submit"
            disabled={disabled || !bypassInput.trim()}
            title={t.routingBypassAdd}
            className="w-9 h-9 rounded-[12px] bg-white/[0.08] hover:bg-white/[0.14] border border-white/[0.08] flex items-center justify-center text-white/85 hover:text-white transition cursor-pointer shrink-0 disabled:opacity-40"
          >
            <Plus className="w-4 h-4" />
          </button>
        </form>

        {bypassItems.length === 0 ? (
          <p className="px-0.5 text-[11.5px] text-white/30">{t.routingBypassEmpty}</p>
        ) : (
          <div className="space-y-1 max-h-48 overflow-y-auto pr-0.5">
            {bypassItems.map((item) => (
              <div
                key={`${item.kind}:${item.value}`}
                className="flex items-center justify-between gap-2 rounded-[10px] bg-white/[0.025] border border-white/[0.05] px-2.5 py-1.5"
              >
                <div className="flex items-center gap-2 min-w-0">
                  <span
                    className={`px-1.5 py-0.5 rounded-md text-[10px] font-semibold uppercase tracking-wide shrink-0 ${
                      item.kind === "app"
                        ? "bg-[#FF9F0A]/15 text-[#FFB340]"
                        : item.kind === "ip"
                          ? "bg-[#0A84FF]/15 text-[#4EA8FF]"
                          : "bg-[#30D158]/15 text-[#4CD964]"
                    }`}
                  >
                    {item.kind === "app"
                      ? t.routingBypassTypeApp
                      : item.kind === "ip"
                        ? t.routingBypassTypeIp
                        : t.routingBypassTypeDomain}
                  </span>
                  <span
                    className="text-[12px] font-mono text-white/85 truncate"
                    title={item.value}
                  >
                    {item.value}
                  </span>
                </div>
                <button
                  type="button"
                  disabled={disabled}
                  onClick={() => handleRemoveBypass(item.kind, item.value)}
                  title={t.routingBypassRemove}
                  className="w-6 h-6 rounded-md hover:bg-[#FF453A]/20 flex items-center justify-center text-white/35 hover:text-[#ff867e] transition cursor-pointer shrink-0 disabled:opacity-50"
                >
                  <X className="w-3.5 h-3.5" />
                </button>
              </div>
            ))}
          </div>
        )}
      </div>

      {pending && (
        <div role="status" className="px-1 flex items-center gap-1.5 text-[12px] text-white/40">
          <Loader2 className="w-3.5 h-3.5 animate-spin" />
          {t.routingSaving}
        </div>
      )}
      {error !== null && (
        <p role="alert" className="px-1 text-[12px] text-[#ff867e]">
          {translateError(t, error)}
        </p>
      )}
    </section>
  );
};
