import React, { useEffect, useState } from "react";
import {
  CheckCircle2,
  ChevronDown,
  Gauge,
  Loader2,
  Play,
  ShieldCheck,
  Square,
  Trophy,
} from "lucide-react";
import { api } from "../../api";
import { fmt, translateMessage, type Dict } from "../../i18n";
import type {
  RuntimeStatus,
  StrategyTestProgress,
  StrategyTestType,
  ZapretStrategyInfo,
} from "../../types";
import { modeTheme, type StableMode } from "../modeTheme";
import { FullPageFrame } from "../FullPageFrame";

export const TesterSheet: React.FC<{
  t: Dict;
  mode: StableMode;
  status: RuntimeStatus;
  strategies: ZapretStrategyInfo[];
  testProgress: StrategyTestProgress | null;
  onApplyStrategy: (fileName: string) => void;
  onError: (error: unknown) => void;
  onClose: () => void;
}> = ({ t, mode, status, strategies, testProgress, onApplyStrategy, onError, onClose }) => {
  const accent = modeTheme(mode);
  const [testType, setTestType] = useState<StrategyTestType>("standard");
  const [checked, setChecked] = useState<string[]>([]);
  const [showSubset, setShowSubset] = useState(false);
  const [cancelling, setCancelling] = useState(false);

  useEffect(() => {
    if (!status.testRunning) {
      setCancelling(false);
    }
  }, [status.testRunning]);

  const toggle = (f: string) =>
    setChecked((prev) => (prev.includes(f) ? prev.filter((x) => x !== f) : [...prev, f]));

  const sorted = testProgress
    ? [...testProgress.scores].sort((a, b) => b.okCount - a.okCount || b.pingOk - a.pingOk)
    : [];

  const percent =
    testProgress && testProgress.totalCount > 0
      ? Math.round((testProgress.currentIndex / testProgress.totalCount) * 100)
      : 0;

  return (
    <FullPageFrame
      t={t}
      title={t.testerTitle}
      glowColor={accent.glow}
      subtitle={t.testerSubtitle}
      onClose={onClose}
    >
      <div className="space-y-4">

        <div className="grid grid-cols-2 gap-2.5">
          <button
            disabled={status.testRunning}
            onClick={() => setTestType("standard")}
            className={`p-3.5 rounded-[18px] border text-left transition-colors duration-300 cursor-pointer disabled:opacity-50 ${
              testType === "standard"
                ? accent.selected
                : "bg-white/[0.03] border-white/[0.07] text-white/65 hover:text-white hover:bg-white/[0.05]"
            }`}
          >
            <div className="flex items-center gap-2">
              <Gauge
                className={`w-4 h-4 ${
                  testType === "standard" ? accent.icon : "text-white/45"
                }`}
              />
              <span className="text-[13px] font-semibold">{t.testerStandard}</span>
            </div>
            <p className="text-[11px] text-white/45 mt-1.5 leading-snug">
              {t.testerStandardDesc}
            </p>
          </button>

          <button
            disabled={status.testRunning}
            onClick={() => setTestType("dpi")}
            className={`p-3.5 rounded-[18px] border text-left transition-colors duration-300 cursor-pointer disabled:opacity-50 ${
              testType === "dpi"
                ? accent.selected
                : "bg-white/[0.03] border-white/[0.07] text-white/65 hover:text-white hover:bg-white/[0.05]"
            }`}
          >
            <div className="flex items-center gap-2">
              <ShieldCheck
                className={`w-4 h-4 ${testType === "dpi" ? accent.icon : "text-white/45"}`}
              />
              <span className="text-[13px] font-semibold">{t.testerDpi}</span>
            </div>
            <p className="text-[11px] text-white/45 mt-1.5 leading-snug">
              {t.testerDpiDesc}
            </p>
          </button>
        </div>

        {!status.testRunning && strategies.length > 0 && (
          <div className="rounded-[18px] bg-white/[0.03] border border-white/[0.07] overflow-hidden">
            <button
              type="button"
              onClick={() => setShowSubset((v) => !v)}
              className="w-full px-3.5 py-2.5 flex items-center justify-between text-[13px] text-white/75 hover:bg-white/[0.025] transition cursor-pointer"
            >
              <span>
                {checked.length > 0
                  ? fmt(t.testerSelectedCount, { count: checked.length })
                  : fmt(t.testerCheckAll, { count: strategies.length })}
              </span>
              <div className="flex items-center gap-2">
                {checked.length > 0 && (
                  <span
                    onClick={(e) => {
                      e.stopPropagation();
                      setChecked([]);
                    }}
                    className={`text-[12px] ${accent.icon} hover:underline`}
                  >
                    {t.reset}
                  </span>
                )}
                <ChevronDown
                  className={`w-4 h-4 text-white/45 motion-twist ${
                    showSubset ? "rotate-180" : "rotate-0"
                  }`}
                />
              </div>
            </button>

            <div
              className={`grid motion-collapse ${
                showSubset ? "grid-rows-[1fr] opacity-100" : "grid-rows-[0fr] opacity-0"
              }`}
            >
              <div className="overflow-hidden">
                <div className="px-3 pb-3 pt-1 flex flex-wrap gap-1.5 max-h-28 overflow-y-auto">
                  {strategies.map((s) => {
                    const on = checked.includes(s.fileName);
                    return (
                      <button
                        key={s.fileName}
                        onClick={() => toggle(s.fileName)}
                        className={`px-2.5 py-1 rounded-full text-[12px] transition cursor-pointer ${
                          on
                            ? `border ${accent.chip}`
                            : "bg-white/[0.05] text-white/55 hover:text-white border border-transparent"
                        }`}
                      >
                        {s.displayName}
                      </button>
                    );
                  })}
                </div>
              </div>
            </div>
          </div>
        )}

        <div className="flex items-center">
          {!status.testRunning ? (
            <button
              onClick={() =>
                api
                  .startStrategyTest(testType, checked)
                  .catch((e) => onError(e))
              }
              className={`w-full flex items-center justify-center gap-2 py-2.5 rounded-full ${accent.primary} font-semibold text-[14px] transition cursor-pointer`}
            >
              <Play className="w-4 h-4 fill-current" />
              {checked.length > 0
                ? fmt(t.testerStartSelected, { count: checked.length })
                : fmt(t.testerStartAll, { count: strategies.length })}
            </button>
          ) : (
            <button
              disabled={cancelling}
              onClick={() => {
                setCancelling(true);
                api.cancelStrategyTest().catch((e) => {
                  setCancelling(false);
                  onError(e);
                });
              }}
              className="w-full flex items-center justify-center gap-2 py-2.5 rounded-full bg-[#FF453A] hover:bg-[#ff5c52] text-white font-semibold text-[14px] transition cursor-pointer disabled:opacity-65"
            >
              {cancelling ? (
                <Loader2 className="w-4 h-4 animate-spin" />
              ) : (
                <Square className="w-4 h-4 fill-current" />
              )}
              {cancelling ? t.testerStopping : t.testerStop}
            </button>
          )}
        </div>

        <div className="space-y-3 pt-1">
          <div className="rounded-[18px] bg-white/[0.03] border border-white/[0.07] p-3.5 space-y-2">
            <div className="flex items-center justify-between text-[12px]">
              <span className="text-white/85 truncate pr-2">
                {testProgress ? translateMessage(t, testProgress.stage) : t.testerReady}
              </span>
              <span className="font-mono text-white/50 shrink-0">
                {testProgress
                  ? `${testProgress.currentIndex}/${testProgress.totalCount} (${percent}%)`
                  : `0/${checked.length > 0 ? checked.length : strategies.length}`}
              </span>
            </div>
            <div className="h-2 rounded-full bg-white/[0.08] overflow-hidden">
              <div
                className={`h-full rounded-full ${accent.base} transition-all duration-500 ease-out`}
                style={{ width: `${percent}%` }}
              />
            </div>
          </div>

          <div
            className={`p-3 rounded-[18px] border flex items-center justify-between gap-3 h-[60px] transition-colors duration-300 ${
              testProgress?.bestStrategy
                ? accent.selected
                : "bg-white/[0.02] border-white/[0.06]"
            }`}
          >
            <div className="flex items-center gap-2.5 min-w-0">
              <div
                className={`w-8 h-8 rounded-full flex items-center justify-center shrink-0 ${
                  testProgress?.bestStrategy
                    ? accent.chip
                    : "bg-white/[0.05] text-white/25"
                }`}
              >
                <Trophy className="w-4 h-4" />
              </div>
              <div className="min-w-0">
                <div
                  className={`text-[13px] font-semibold truncate ${
                    testProgress?.bestStrategy ? accent.icon : "text-white/35"
                  }`}
                >
                  {testProgress?.bestStrategy ?? t.testerBestStrategy}
                </div>
                <div className="text-[11px] text-white/45">
                  {testProgress?.bestStrategy
                    ? t.testerBestResult
                    : t.testerBestPending}
                </div>
              </div>
            </div>
            {testProgress?.bestStrategy && !testProgress.running && (
              <button
                onClick={() => {
                  onApplyStrategy(testProgress.bestStrategy!);
                  onClose();
                }}
                className={`flex items-center gap-1.5 px-3.5 py-1.5 rounded-full ${accent.primary} font-semibold text-[12px] shrink-0 transition cursor-pointer`}
              >
                <CheckCircle2 className="w-3.5 h-3.5" />
                {t.apply}
              </button>
            )}
          </div>

          <div className="rounded-[18px] bg-white/[0.025] border border-white/[0.07] p-1.5">
            <div className="min-h-[88px] max-h-[38vh] overflow-y-auto pr-1 space-y-1">
              {sorted.length === 0 ? (
                <div className="h-full flex items-center justify-center text-[12px] text-white/30">
                  {t.testerRankingEmpty}
                </div>
              ) : (
                sorted.map((s, idx) => (
                  <div
                    key={s.fileName}
                    className="h-[40px] flex items-center justify-between gap-2 px-3 rounded-xl hover:bg-white/[0.04] transition"
                  >
                    <div className="flex items-center gap-2 min-w-0">
                      <span className="text-[11px] font-mono text-white/30 w-4 shrink-0">
                        {idx + 1}.
                      </span>
                      <span className="text-[13px] text-white/90 truncate">{s.displayName}</span>
                    </div>

                    <div className="flex items-center gap-1.5 shrink-0">
                      <span
                        className={`text-[11px] font-mono px-2 py-0.5 rounded-full ${accent.chip}`}
                        title={t.testerOkChecks}
                      >
                        ✓ {s.okCount}
                      </span>
                      {s.errCount > 0 && (
                        <span
                          className="text-[11px] font-mono px-2 py-0.5 rounded-full bg-[#FF453A]/14 text-[#FF453A]"
                          title={t.testerErrors}
                        >
                          ✕ {s.errCount}
                        </span>
                      )}
                      <button
                        disabled={testProgress?.running}
                        onClick={() => {
                          onApplyStrategy(s.fileName);
                          onClose();
                        }}
                        className={`px-2.5 py-1 rounded-full bg-white/[0.06] text-white/80 ${accent.hover} text-[12px] font-medium transition cursor-pointer disabled:opacity-30`}
                      >
                        {t.select}
                      </button>
                    </div>
                  </div>
                ))
              )}
            </div>
          </div>
        </div>
      </div>
    </FullPageFrame>
  );
};
