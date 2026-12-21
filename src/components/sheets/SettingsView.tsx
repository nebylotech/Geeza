import React, { useState } from "react";
import {
  ChevronRight,
  Languages,
  Loader2,
  RotateCcw,
  ShieldAlert,
  Sparkles,
  SunMoon,
  Trash2,
} from "lucide-react";
import { api } from "../../api";
import { type Dict, type Lang } from "../../i18n";
import type { AppConfig, AppMode, AppUpdateInfo, RuntimeStatus } from "../../types";
import type { ThemePreference } from "../../utils/storage";
import { FullPageFrame } from "../FullPageFrame";
import { SegmentedControl } from "../SegmentedControl";
import { ToggleRow } from "../ui";
import { modeTheme } from "../modeTheme";
import { RoutingPanel } from "./RoutingPanel";

export const SettingsView: React.FC<{
  t: Dict;
  lang: Lang;
  onLangChange: (lang: Lang) => void;
  theme: ThemePreference;
  onThemeChange: (theme: ThemePreference) => void;
  status: RuntimeStatus;
  mode: Exclude<AppMode, "switching">;
  config: AppConfig;
  sortByPing: boolean;
  onSortByPingChange: (val: boolean) => void;
  onConfigChange: (c: AppConfig) => void;
  onStatusChange: (s: RuntimeStatus) => void;
  onError: (error: unknown) => void;
  onUpdateFound?: (info: AppUpdateInfo) => void;
  onOpenOnboarding: () => void;
  onClose: () => void;
}> = ({
  t,
  lang,
  onLangChange,
  theme,
  onThemeChange,
  status,
  mode,
  config,
  sortByPing,
  onSortByPingChange,
  onConfigChange,
  onStatusChange,
  onError,
  onUpdateFound,
  onOpenOnboarding,
  onClose,
}) => {
  const [autostartSvc, setAutostartSvc] = useState(config.zapretServiceAutostart);
  const [minTray, setMinTray] = useState(config.minimizeToTray);
  const [resetting, setResetting] = useState<null | "stop" | "delete">(null);
  const [savingBehavior, setSavingBehavior] = useState(false);
  const [checkingUpdate, setCheckingUpdate] = useState(false);
  const [updateCheckNote, setUpdateCheckNote] = useState<string | null>(null);

  const handleCheckUpdate = async () => {
    if (checkingUpdate) return;
    setCheckingUpdate(true);
    setUpdateCheckNote(null);
    try {
      const info = await api.checkAppUpdate();
      if (info.updateAvailable) {
        onUpdateFound?.(info);
        onClose();
      } else {
        setUpdateCheckNote(t.updateUpToDate);
      }
    } catch (e) {
      onError(e);
    } finally {
      setCheckingUpdate(false);
    }
  };

  const updateBehavior = async (patch: { zapretServiceAutostart?: boolean; minimizeToTray?: boolean }) => {
    if (savingBehavior) return;
    if (patch.zapretServiceAutostart !== undefined) setAutostartSvc(patch.zapretServiceAutostart);
    if (patch.minimizeToTray !== undefined) setMinTray(patch.minimizeToTray);
    setSavingBehavior(true);
    try {
      const updated = await api.updateSettings(patch);
      onConfigChange(updated);
      setAutostartSvc(updated.zapretServiceAutostart);
      setMinTray(updated.minimizeToTray);
      onStatusChange(await api.getStatus());
    } catch (e) {
      setAutostartSvc(config.zapretServiceAutostart);
      setMinTray(config.minimizeToTray);
      onError(e);
    } finally {
      setSavingBehavior(false);
    }
  };

  const handleSortByPing = (val: boolean) => {
    onSortByPingChange(val);
  };

  const handleLangChange = (next: Lang) => {
    if (next === lang) return;
    onLangChange(next);
  };

  const reset = async (removeSvc: boolean) => {
    setResetting(removeSvc ? "delete" : "stop");
    try {
      onStatusChange(await api.emergencyReset(removeSvc));
    } catch (e) {
      onError(e);
    } finally {
      setResetting(null);
    }
  };

  const accent = modeTheme(mode);

  return (
    <FullPageFrame
      t={t}
      title={t.settings}
      glowColor={accent.glow}
      onClose={onClose}
    >
      <div className="space-y-5">
        <div className="space-y-2">
          <div className="px-1 text-[11px] font-semibold uppercase tracking-[0.08em] text-white/35">
            {t.sectionBehavior}
          </div>
          <div className="rounded-[20px] bg-white/[0.03] border border-white/[0.07] overflow-hidden">

            <div className="px-4 py-3.5 flex items-center justify-between gap-3">
              <div className="flex items-center gap-2.5 min-w-0">
                <Languages className="w-4 h-4 text-white/45 shrink-0" />
                <div className="min-w-0">
                  <div className="text-[14px] font-medium text-white/90 leading-snug">
                    {t.language}
                  </div>
                  <div className="text-[12px] text-white/40 mt-0.5 leading-snug">
                    {t.languageDesc}
                  </div>
                </div>
              </div>
              <SegmentedControl<Lang>
                value={lang}
                onChange={handleLangChange}
                ariaLabel={t.language}
                containerClassName="rounded-full bg-black/45 border border-white/[0.07] text-[12px] shrink-0"
                paddingClassName="p-0.5"
                thumbClassName={accent.thumb}
                options={[
                  { value: "ru", label: "RU" },
                  { value: "en", label: "EN" },
                ]}
                itemClassName="px-3 py-1 rounded-full font-semibold duration-200"
                activeItemClassName={accent.text}
                inactiveItemClassName="text-white/45 hover:text-white/80"
              />
            </div>

            <div className="px-4 py-3.5 flex items-center justify-between gap-3 border-t border-white/[0.06]">
              <div className="flex items-center gap-2.5 min-w-0">
                <SunMoon className="w-4 h-4 text-white/45 shrink-0" />
                <div className="min-w-0">
                  <div className="text-[14px] font-medium text-white/90 leading-snug">
                    {t.theme}
                  </div>
                  <div className="text-[12px] text-white/40 mt-0.5 leading-snug">
                    {t.themeDesc}
                  </div>
                </div>
              </div>
              <SegmentedControl<ThemePreference>
                value={theme}
                onChange={onThemeChange}
                ariaLabel={t.theme}
                containerClassName="rounded-full bg-black/45 border border-white/[0.07] text-[11px] shrink-0"
                paddingClassName="p-0.5"
                thumbClassName={accent.thumb}
                options={[
                  { value: "system", label: t.themeSystem },
                  { value: "dark", label: t.themeDark },
                  { value: "light", label: t.themeLight },
                ]}
                itemClassName="px-2.5 py-1 rounded-full font-semibold duration-200 whitespace-nowrap"
                activeItemClassName={accent.text}
                inactiveItemClassName="text-white/45 hover:text-white/80"
              />
            </div>

            <ToggleRow
              accentClassName={accent.base}
              title={t.sortByPing}
              description={t.sortByPingDesc}
              checked={sortByPing}
              onChange={handleSortByPing}
            />
            <ToggleRow
              accentClassName={accent.base}
              title={t.autostartZapret}
              description={t.autostartZapretDesc}
              checked={autostartSvc}
              disabled={savingBehavior}
              onChange={(value) => void updateBehavior({ zapretServiceAutostart: value })}
            />
            <ToggleRow
              accentClassName={accent.base}
              title={t.minimizeToTray}
              description={t.minimizeToTrayDesc}
              checked={minTray}
              disabled={savingBehavior}
              onChange={(value) => void updateBehavior({ minimizeToTray: value })}
            />
            <button
              type="button"
              onClick={onOpenOnboarding}
              className="w-full flex items-center justify-between gap-4 px-4 py-3.5 text-left hover:bg-white/[0.025] transition cursor-pointer"
            >
              <div className="flex items-center gap-2.5 min-w-0">
                <Sparkles className={`w-4 h-4 shrink-0 ${accent.icon}`} />
                <div className="min-w-0">
                  <div className="text-[14px] font-medium text-white/90 leading-snug">
                    {t.onboardingRerun}
                  </div>
                  <div className="text-[12px] text-white/40 mt-0.5 leading-snug">
                    {t.onboardingRerunDesc}
                  </div>
                </div>
              </div>
              <ChevronRight className="w-4 h-4 text-white/30 shrink-0" />
            </button>
          </div>
        </div>

        <RoutingPanel
          t={t}
          settings={config.routing}
          thumbClassName={accent.thumb}
          activeItemClassName={accent.text}
          status={status}
          onConfigChange={onConfigChange}
          onStatusChange={onStatusChange}
        />

        <div className="rounded-[20px] bg-[#FF453A]/[0.06] border border-[#FF453A]/20 p-4 space-y-3">
          <div className="flex items-start gap-2.5">
            <ShieldAlert className="w-4 h-4 text-[#FF453A] shrink-0 mt-0.5" />
            <div>
              <div className="text-[13px] font-semibold text-[#ff867e]">{t.emergencyReset}</div>
              <div className="text-[12px] text-white/45 mt-0.5 leading-snug">
                {t.emergencyResetDesc}
              </div>
            </div>
          </div>
          <div className="grid grid-cols-2 gap-2">
            <button
              onClick={() => reset(false)}
              disabled={resetting !== null}
              className="flex items-center justify-center gap-1.5 py-2.5 rounded-xl bg-[#FF453A]/15 hover:bg-[#FF453A]/25 text-[#ff867e] text-[13px] font-medium transition cursor-pointer disabled:opacity-50"
            >
              {resetting === "stop" ? (
                <Loader2 className="w-3.5 h-3.5 animate-spin" />
              ) : (
                <RotateCcw className="w-3.5 h-3.5" />
              )}
              {t.stopAll}
            </button>
            <button
              onClick={() => reset(true)}
              disabled={resetting !== null}
              className="flex items-center justify-center gap-1.5 py-2.5 rounded-xl bg-[#FF453A] hover:bg-[#ff5c52] text-white text-[13px] font-medium transition cursor-pointer disabled:opacity-50"
            >
              {resetting === "delete" ? (
                <Loader2 className="w-3.5 h-3.5 animate-spin" />
              ) : (
                <Trash2 className="w-3.5 h-3.5" />
              )}
              {t.removeService}
            </button>
          </div>
        </div>

        <div className="flex items-center justify-between gap-2 px-1 pb-2 text-[12px] text-white/30">
          <div className="flex items-center gap-2.5 min-w-0">
            <span className="font-mono">GEEZA v0.1.1-alpha</span>
            <button
              type="button"
              onClick={() => void handleCheckUpdate()}
              disabled={checkingUpdate}
              className="text-white/50 hover:text-white underline-offset-2 hover:underline transition cursor-pointer disabled:opacity-50 whitespace-nowrap"
            >
              {checkingUpdate ? t.updateChecking : updateCheckNote ?? t.updateCheck}
            </button>
          </div>
          <span className="shrink-0">{status.isAdmin ? t.adminMode : t.standardMode}</span>
        </div>
      </div>
    </FullPageFrame>
  );
};
