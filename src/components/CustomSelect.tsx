import React, { useEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { Check, ChevronDown } from "lucide-react";

export interface CustomSelectOption {
  value: string;
  label: string;
  badge?: string;
}

interface CustomSelectProps {
  value: string;
  options: CustomSelectOption[];
  placeholder?: string;
  disabled?: boolean;
  className?: string;
  accentIconClassName?: string;
  focusClassName?: string;
  onChange: (value: string) => void;
}

export const CustomSelect: React.FC<CustomSelectProps> = ({
  value,
  options,
  placeholder = "",
  disabled = false,
  className = "",
  accentIconClassName = "text-[#0A84FF]",
  focusClassName = "focus:border-white/35",
  onChange,
}) => {
  const [open, setOpen] = useState(false);
  const [rect, setRect] = useState<{ top: number; left: number; width: number; openUp: boolean } | null>(null);
  const triggerRef = useRef<HTMLButtonElement>(null);
  const menuRef = useRef<HTMLDivElement>(null);

  const selected = options.find((o) => o.value === value);

  const updatePosition = () => {
    const el = triggerRef.current;
    if (!el) return;
    const r = el.getBoundingClientRect();
    const spaceBelow = window.innerHeight - r.bottom;
    const openUp = spaceBelow < 220 && r.top > spaceBelow;
    setRect({
      top: openUp ? r.top - 6 : r.bottom + 6,
      left: r.left,
      width: r.width,
      openUp,
    });
  };

  useEffect(() => {
    if (!open) return;
    updatePosition();

    const onMouseDown = (e: MouseEvent) => {
      const target = e.target as Node;
      if (triggerRef.current?.contains(target) || menuRef.current?.contains(target)) {
        return;
      }
      setOpen(false);
    };
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.stopPropagation();
        setOpen(false);
      }
    };
    const onResize = () => updatePosition();

    window.addEventListener("mousedown", onMouseDown);
    window.addEventListener("keydown", onKeyDown, true);
    window.addEventListener("resize", onResize);
    window.addEventListener("scroll", onResize, true);
    return () => {
      window.removeEventListener("mousedown", onMouseDown);
      window.removeEventListener("keydown", onKeyDown, true);
      window.removeEventListener("resize", onResize);
      window.removeEventListener("scroll", onResize, true);
    };
  }, [open]);

  return (
    <>
      <button
        ref={triggerRef}
        type="button"
        disabled={disabled}
        onClick={() => {
          if (disabled) return;
          setOpen((prev) => !prev);
        }}
        className={`relative flex items-center justify-between gap-2 text-left rounded-full border transition cursor-pointer disabled:opacity-50 disabled:cursor-not-allowed focus:outline-none ${focusClassName} ${className}`}
      >
        <span className="truncate flex items-center gap-1.5 min-w-0">
          <span className="truncate">{selected ? selected.label : placeholder}</span>
          {selected?.badge && (
            <span className="text-[11px] text-white/45 shrink-0">{selected.badge}</span>
          )}
        </span>
        <ChevronDown
          className={`w-4 h-4 text-white/45 shrink-0 motion-twist ${
            open ? "rotate-180" : "rotate-0"
          }`}
        />
      </button>

      {open &&
        rect &&
        createPortal(
          <div
            ref={menuRef}
            style={{
              position: "fixed",
              left: rect.left,
              width: rect.width,
              ...(rect.openUp
                ? { bottom: window.innerHeight - rect.top }
                : { top: rect.top }),
              zIndex: 9999,
            }}
            className="rounded-[18px] bg-[#1b1b1f] border border-white/[0.09] shadow-[0_12px_36px_rgba(0,0,0,0.22)] p-1.5 max-h-60 overflow-y-auto animate-list-fade"
          >
            {options.map((opt) => {
              const active = opt.value === value;
              return (
                <button
                  key={opt.value}
                  type="button"
                  onClick={() => {
                    onChange(opt.value);
                    setOpen(false);
                  }}
                  className={`w-full flex items-center justify-between gap-2 px-3 py-2 rounded-[12px] text-[13px] text-left transition cursor-pointer ${
                    active
                      ? "bg-white/[0.08] text-white font-medium"
                      : "text-white/80 hover:bg-white/[0.05] hover:text-white"
                  }`}
                >
                  <span className="truncate flex items-center gap-1.5 min-w-0">
                    <span className="truncate">{opt.label}</span>
                    {opt.badge && (
                      <span className="text-[11px] text-white/45 shrink-0">{opt.badge}</span>
                    )}
                  </span>
                  {active && <Check className={`w-3.5 h-3.5 shrink-0 ${accentIconClassName}`} />}
                </button>
              );
            })}
          </div>,
          document.body
        )}
    </>
  );
};
