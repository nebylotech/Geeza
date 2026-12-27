import React from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Minus, X } from "lucide-react";
import { api } from "../api";
import type { Dict } from "../i18n";

export const WindowControls: React.FC<{ t: Dict }> = React.memo(({ t }) => {
  const win = getCurrentWindow();

  return (
    <div className="flex items-center gap-0.5">
      <button
        onClick={() => win.minimize().catch(() => {})}
        className="w-8 h-8 rounded-lg hover:bg-white/[0.08] flex items-center justify-center text-white/55 hover:text-white transition cursor-pointer"
      >
        <Minus className="w-3.5 h-3.5" />
      </button>
      <button
        onClick={() => api.exitApp().catch(() => {})}
        title={t.trayQuit}
        aria-label={t.trayQuit}
        className="w-8 h-8 rounded-lg hover:bg-[#FF453A]/85 flex items-center justify-center text-white/55 hover:text-white transition cursor-pointer"
      >
        <X className="w-3.5 h-3.5" />
      </button>
    </div>
  );
});
