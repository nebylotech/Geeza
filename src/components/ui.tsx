import React from "react";

export const ToggleSwitch: React.FC<{ checked: boolean; accentClassName?: string }> = ({ checked, accentClassName = "bg-[#0A84FF]" }) => (
  <span
    className={`relative inline-flex h-6 w-11 shrink-0 items-center rounded-full transition-colors duration-[550ms] ${
      checked ? accentClassName : "bg-white/[0.14]"
    }`}
  >
    <span
      className={`inline-block h-4.5 w-4.5 rounded-full bg-white shadow-sm transition-transform duration-[550ms] ease-swift ${
        checked ? "translate-x-[22px]" : "translate-x-[3px]"
      }`}
    />
  </span>
);

interface ToggleRowProps {
  title: string;
  description: string;
  checked: boolean;
  accentClassName?: string;
  disabled?: boolean;
  onChange: (val: boolean) => void;
}

export const ToggleRow: React.FC<ToggleRowProps> = ({
  title,
  description,
  checked,
  accentClassName,
  disabled = false,
  onChange,
}) => (
  <button
    type="button"
    role="switch"
    disabled={disabled}
    aria-checked={checked}
    onClick={() => onChange(!checked)}
    className="w-full flex items-center justify-between gap-4 px-4 py-3.5 text-left hover:bg-white/[0.025] transition cursor-pointer disabled:cursor-default disabled:opacity-70"
  >
    <div className="min-w-0">
      <div className="text-[14px] font-medium text-white/90 leading-snug">{title}</div>
      <div className="text-[12px] text-white/40 mt-0.5 leading-snug">{description}</div>
    </div>
    <ToggleSwitch checked={checked} accentClassName={accentClassName} />
  </button>
);
