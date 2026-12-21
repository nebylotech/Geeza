import React from "react";
import { FlaskConical, Sliders } from "lucide-react";
import type { Dict } from "../i18n";
import type { ZapretStrategyInfo } from "../types";
import { modeTheme, type StableMode } from "./modeTheme";
import { SmoothText } from "./SmoothText";

interface ZapretCardProps {
  t: Dict;
  mode: StableMode;
  binaryName: string | null;
  selectedStrategy: string | null;
  strategies: ZapretStrategyInfo[];
  disabled: boolean;
  onSelectStrategy: (fileName: string) => void;
  onOpenTester: () => void;
  onOpenOptions: () => void;
}

export const ZapretCard: React.FC<ZapretCardProps> = React.memo(
  ({
    t,
    mode,
    binaryName,
    selectedStrategy,
    strategies,
    disabled,
    onSelectStrategy,
    onOpenTester,
    onOpenOptions,
  }) => (
    <section className="rounded-[22px] bg-[#141417] border border-white/[0.06] p-4 space-y-3 shrink-0">
      <div className="flex items-center justify-between">
        <div className="flex items-center gap-2.5">
          <span className="text-[15px] font-semibold text-white/95">Zapret</span>
          <span className="text-[11px] px-2.5 py-0.5 rounded-full bg-white/[0.05] text-white/45 font-mono">
            {binaryName ?? t.notFound}
          </span>
        </div>

        <div className="flex items-center gap-1.5">
          <button
            onClick={onOpenTester}
            className="flex items-center gap-1.5 px-3 py-1.5 rounded-full bg-white/[0.05] hover:bg-white/[0.1] border border-white/[0.05] text-[13px] font-medium text-white/85 transition cursor-pointer"
          >
            <FlaskConical className={`w-3.5 h-3.5 ${modeTheme(mode).icon} shrink-0`} />
            <SmoothText text={t.tester} animateWidth />
          </button>
          <button
            onClick={onOpenOptions}
            className="flex items-center gap-1.5 px-3 py-1.5 rounded-full bg-white/[0.05] hover:bg-white/[0.1] border border-white/[0.05] text-[13px] font-medium text-white/85 transition cursor-pointer"
          >
            <Sliders className="w-3.5 h-3.5 text-white/60 shrink-0" />
            <SmoothText text={t.options} animateWidth />
          </button>
        </div>
      </div>

      <div className="flex items-center">
        <select
          value={selectedStrategy ?? ""}
          disabled={disabled || strategies.length === 0}
          onChange={(e) => onSelectStrategy(e.target.value)}
          className={`flex-1 rounded-full bg-[#1b1b1f] border border-white/[0.06] px-4 py-2.5 text-[14px] text-white/95 focus:outline-none ${modeTheme(mode).focus} transition cursor-pointer`}
        >
          {strategies.length === 0 ? (
            <option value="">{t.zapretDirMissing}</option>
          ) : (
            strategies.map((s) => (
              <option key={s.fileName} value={s.fileName}>
                {s.displayName}
                {s.isInstalledService ? ` ${t.serviceTag}` : ""}
              </option>
            ))
          )}
        </select>
      </div>
    </section>
  )
);
