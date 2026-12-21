import React, { useEffect, useState } from "react";
import { Settings, ShieldAlert } from "lucide-react";
import type { Dict } from "../i18n";
import type { AppMode } from "../types";
import { AppHeader } from "./AppHeader";

function formatUptime(since: number | null): string {
  if (!since) return "";
  const diff = Math.max(0, Math.floor(Date.now() / 1000) - since);
  const h = String(Math.floor(diff / 3600)).padStart(2, "0");
  const m = String(Math.floor((diff % 3600) / 60)).padStart(2, "0");
  const s = String(diff % 60).padStart(2, "0");
  return `${h}:${m}:${s}`;
}

interface HeaderProps {
  t: Dict;
  mode: AppMode;
  connectedSince: number | null;
  isAdmin: boolean;
  hasUpdate?: boolean;
  onRelaunchAdmin: () => void;
  onOpenSettings: () => void;
}

export const Header: React.FC<HeaderProps> = React.memo(
  ({
    t,
    mode,
    connectedSince,
    isAdmin,
    hasUpdate = false,
    onRelaunchAdmin,
    onOpenSettings,
  }) => {
    const [uptime, setUptime] = useState("");

    useEffect(() => {
      if (!connectedSince) {
        setUptime("");
        return;
      }
      setUptime(formatUptime(connectedSince));
      const id = window.setInterval(() => setUptime(formatUptime(connectedSince)), 1000);
      return () => window.clearInterval(id);
    }, [connectedSince]);

    const actions = (
      <>
        {!isAdmin && (
          <button
            onClick={onRelaunchAdmin}
            className="flex items-center gap-1 px-2.5 py-1 rounded-full bg-[#FF9500]/15 hover:bg-[#FF9500]/25 border border-[#FF9500]/35 text-[#FF9500] text-[11px] font-medium transition-colors cursor-pointer"
            title={t.relaunchAdmin}
          >
            <ShieldAlert className="w-3.5 h-3.5" />
            {t.uacLabel}
          </button>
        )}
        <button
          onClick={onOpenSettings}
          className="relative w-8 h-8 rounded-full hover:bg-white/[0.08] flex items-center justify-center text-white/50 hover:text-white transition-colors cursor-pointer"
          title={t.settings}
        >
          <Settings className="w-3.5 h-3.5" />
          {hasUpdate && (
            <span className="absolute top-1.5 right-1.5 w-2 h-2 rounded-full bg-[#0A84FF] ring-2 ring-[#0e0e10]" />
          )}
        </button>
      </>
    );

    return (
      <AppHeader
        t={t}
        title="Geeza"
        logoMode={mode}
        meta={
          uptime ? (
            <span
              data-tauri-drag-region
              className="animate-text-swap text-[12px] font-mono leading-none text-white/40 tracking-tight pt-[2px]"
            >
              {uptime}
            </span>
          ) : null
        }
        actions={actions}
      />
    );
  }
);
