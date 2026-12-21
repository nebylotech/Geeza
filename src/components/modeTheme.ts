import type { AppMode } from "../types";

export type StableMode = Exclude<AppMode, "switching">;

const themes = {
  off: {
    base: "bg-white/35",
    thumb: "bg-white/[0.14]",
    text: "text-white",
    glow: "rgba(255,255,255,0.045)",
    icon: "text-white/50",
    selected: "bg-white/[0.08] border-white/[0.16] text-white",
    chip: "bg-white/[0.12] border-white/[0.14] text-white/80",
    primary: "bg-[#34343a] hover:bg-[#404047] text-white",
    focus: "focus:border-white/35",
    hover: "hover:bg-white/[0.14] hover:text-white",
  },
  zapret: {
    base: "bg-[#FF8A00]",
    thumb: "bg-[#FF8A00] shadow-[0_3px_15px_rgba(255,138,0,0.4)]",
    text: "text-black",
    glow: "rgba(255,138,0,0.13)",
    icon: "text-[#FF8A00]",
    selected: "bg-[#FF8A00]/14 border-[#FF8A00]/45 text-white",
    chip: "bg-[#FF8A00]/14 border-[#FF8A00]/45 text-[#FF8A00]",
    primary: "bg-[#FF8A00] hover:bg-[#ff9b24] text-black",
    focus: "focus:border-[#FF8A00]/55",
    hover: "hover:bg-[#FF8A00] hover:text-black",
  },
  vpn: {
    base: "bg-[#0A84FF]",
    thumb: "bg-[#0A84FF] shadow-[0_3px_15px_rgba(10,132,255,0.4)]",
    text: "text-white",
    glow: "rgba(10,132,255,0.13)",
    icon: "text-[#0A84FF]",
    selected: "bg-[#0A84FF]/14 border-[#0A84FF]/40 text-white",
    chip: "bg-[#0A84FF]/14 border-[#0A84FF]/40 text-[#69b4ff]",
    primary: "bg-[#0A84FF] hover:bg-[#2192ff] text-white",
    focus: "focus:border-[#0A84FF]/55",
    hover: "hover:bg-[#0A84FF] hover:text-white",
  },
} as const;

export const modeTheme = (mode: StableMode) => themes[mode];
