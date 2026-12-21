import React from "react";
import { ArrowLeft } from "lucide-react";
import type { Dict } from "../i18n";
import { GeezaLogo } from "./GeezaLogo";
import { WindowControls } from "./WindowControls";

interface AppHeaderProps {
  t: Dict;
  title: string;
  subtitle?: string;

  onBack?: () => void;

  logoMode?: "off" | "switching" | "zapret" | "vpn";

  meta?: React.ReactNode;

  actions?: React.ReactNode;
}

export const AppHeader: React.FC<AppHeaderProps> = ({
  t,
  title,
  subtitle,
  onBack,
  logoMode,
  meta,
  actions,
}) => {
  const left = onBack ? (
    <button
      type="button"
      onClick={onBack}
      title={t.back}
      className="w-8 h-8 rounded-full bg-white/[0.05] hover:bg-white/[0.11] flex items-center justify-center text-white/75 hover:text-white transition-colors cursor-pointer shrink-0"
    >
      <ArrowLeft className="w-4 h-4" />
    </button>
  ) : logoMode ? (
    <GeezaLogo mode={logoMode} height={15} />
  ) : null;

  return (
    <header
      data-tauri-drag-region
      className="h-[60px] px-4 flex items-center justify-between gap-3 shrink-0 select-none"
    >
      <div data-tauri-drag-region className="flex items-center gap-2.5 min-w-0">
        {left}
        {subtitle ? (
          <div data-tauri-drag-region className="min-w-0">
            <h1
              key={title}
              data-tauri-drag-region
              className="animate-text-swap text-[16px] font-semibold text-white tracking-[-0.015em] leading-tight truncate"
            >
              {title}
            </h1>
            <p
              key={subtitle}
              data-tauri-drag-region
              className="animate-text-swap text-[12px] text-white/40 mt-0.5 truncate"
            >
              {subtitle}
            </p>
          </div>
        ) : (
          <div data-tauri-drag-region className="flex items-baseline gap-2.5 min-w-0">
            <span
              data-tauri-drag-region
              className="text-[16px] font-semibold tracking-[-0.015em] leading-none text-white/95"
            >
              {title}
            </span>
            {meta}
          </div>
        )}
      </div>

      <div className="flex items-center gap-1 shrink-0">
        {actions}
        <WindowControls t={t} />
      </div>
    </header>
  );
};
