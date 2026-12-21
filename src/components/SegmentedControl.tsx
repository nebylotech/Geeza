import React from "react";

export interface SegmentedOption<T extends string> {
  value: T;
  label: React.ReactNode;
  icon?: React.ReactNode;

  iconKey?: string;
  disabled?: boolean;
}

interface SegmentedControlProps<T extends string> {
  value: T;
  options: SegmentedOption<T>[];
  onChange: (value: T) => void;
  disabled?: boolean;

  containerClassName?: string;

  paddingClassName?: string;

  thumbClassName?: string;

  itemClassName?: string;
  activeItemClassName?: string;
  inactiveItemClassName?: string;
  ariaLabel?: string;
}

export function SegmentedControl<T extends string>({
  value,
  options,
  onChange,
  disabled = false,
  containerClassName = "",
  paddingClassName = "p-1",
  thumbClassName = "",
  itemClassName = "",
  activeItemClassName = "text-white",
  inactiveItemClassName = "text-white/50 hover:text-white/85",
  ariaLabel,
}: SegmentedControlProps<T>) {
  const activeIndex = Math.max(
    0,
    options.findIndex((o) => o.value === value)
  );

  return (
    <div
      role="group"
      aria-label={ariaLabel}
      className={`relative ${paddingClassName} ${containerClassName}`}
    >
      <div
        className="relative grid"
        style={{ gridTemplateColumns: `repeat(${options.length}, minmax(0, 1fr))` }}
      >
        <div
          aria-hidden="true"
          className={`motion-segmented motion-thumb pointer-events-none absolute inset-y-0 left-0 rounded-full ${thumbClassName}`}
          style={{
            width: `${100 / options.length}%`,
            transform: `translateX(${activeIndex * 100}%)`,
          }}
        />

        {options.map((opt) => {
          const active = opt.value === value;
          const optDisabled = disabled || opt.disabled;
          return (
            <button
              key={opt.value}
              type="button"
              aria-pressed={active}
              disabled={optDisabled}
              onClick={() => onChange(opt.value)}
              className={`relative z-10 transition-colors ${
                active ? activeItemClassName : inactiveItemClassName
              } ${optDisabled ? "disabled:cursor-default" : "cursor-pointer disabled:opacity-45"} ${itemClassName}`}
            >
              {opt.icon && (
                <span
                  key={opt.iconKey ?? "icon"}
                  className="animate-icon-pop inline-flex shrink-0"
                >
                  {opt.icon}
                </span>
              )}
              {opt.label}
            </button>
          );
        })}
      </div>
    </div>
  );
}
