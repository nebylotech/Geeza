import React, { useMemo } from "react";

interface PixelHostProps {
  host: string;
  hidden: boolean;
  hiddenLabel: string;
}

export const PixelHost: React.FC<PixelHostProps> = React.memo(
  ({ host, hidden, hiddenLabel }) => {
    const { patId, cells } = useMemo(() => {
      const id = `px-${host.replace(/[^a-zA-Z0-9]/g, "")}`;
      const opacities = [0.07, 0.14, 0.22, 0.34, 0.46];
      let h = 2166136261;
      for (let i = 0; i < host.length; i++) {
        h ^= host.charCodeAt(i);
        h = Math.imul(h, 16777619);
      }
      const list: Array<{ x: number; y: number; op: number }> = [];
      for (let r = 0; r < 4; r++) {
        for (let c = 0; c < 12; c++) {
          h ^= r * 37 + c * 19 + 11;
          h = Math.imul(h, 16777619);
          list.push({ x: c * 3, y: r * 3, op: opacities[(h >>> 0) % opacities.length] });
        }
      }
      return { patId: id, cells: list };
    }, [host]);

    return (
      <span className="relative inline-block max-w-full truncate text-[12px] font-mono leading-[16px] text-white/35 align-middle">
        <span
          className={`transition-opacity duration-[550ms] ease-out ${
            hidden ? "opacity-0 select-none" : "opacity-100"
          }`}
        >
          {hidden ? "0".repeat(host.length) : host}
        </span>
        <svg
          className={`absolute inset-y-[2px] inset-x-0 w-full h-[12px] rounded-[2px] overflow-hidden pointer-events-none transition-opacity duration-[550ms] ease-out ${
            hidden ? "pixel-mask opacity-100" : "opacity-0"
          }`}
          shapeRendering="crispEdges"
          aria-label={hidden ? hiddenLabel : undefined}
          aria-hidden={!hidden}
        >
          <defs>
            <pattern id={patId} width="36" height="12" patternUnits="userSpaceOnUse">
              {cells.map((p, i) => (
                <rect
                  key={i}
                  x={p.x}
                  y={p.y}
                  width="3"
                  height="3"
                  fill="#ffffff"
                  fillOpacity={p.op}
                />
              ))}
            </pattern>
          </defs>
          <rect width="100%" height="100%" fill={`url(#${patId})`} />
        </svg>
      </span>
    );
  }
);
