import React from "react";
import type { Dict } from "../i18n";
import { useEscapeKey } from "../hooks/useEscapeKey";
import { AppHeader } from "./AppHeader";

interface FullPageFrameProps {
  t: Dict;
  title: string;
  subtitle?: string;
  glowColor?: string;
  onClose: () => void;
  children: React.ReactNode;
}

export const FullPageFrame: React.FC<FullPageFrameProps> = ({
  t,
  title,
  subtitle,
  glowColor = "rgba(255,138,0,0.13)",
  onClose,
  children,
}) => {
  useEscapeKey(onClose);

  return (
    <div
      className="h-screen w-screen flex flex-col bg-[#0e0e10] text-[#f5f5f7] overflow-hidden border border-white/[0.07]"
      style={{
        backgroundImage:
          `radial-gradient(640px circle at 50% -12%, ${glowColor}, transparent 62%)`,
      }}
    >
      <AppHeader
        t={t}
        title={title}
        subtitle={subtitle}
        onBack={onClose}
      />
      <div className="flex-1 min-h-0 overflow-y-auto px-5 py-4">{children}</div>
    </div>
  );
};
