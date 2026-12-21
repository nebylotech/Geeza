import React, { useEffect, useRef } from "react";
import geezaSvgUrl from "../assets/branding/geeza.svg";
import type { AppMode } from "../types";

const SAMPLES = 8;
const TRANSITION_MS = 850;

const MODE_RGB: Record<Exclude<AppMode, "switching">, [number, number, number]> = {
  off: [242, 242, 245],
  zapret: [255, 138, 0],
  vpn: [10, 132, 255],
};

function getModeRgb(mode: Exclude<AppMode, "switching">): [number, number, number] {
  if (mode === "off" && typeof document !== "undefined" && document.documentElement.classList.contains("light")) {
    return [20, 20, 23];
  }
  return MODE_RGB[mode];
}

interface GeezaLogoProps {
  mode: AppMode;
  height?: number;
}

export const GeezaLogo: React.FC<GeezaLogoProps> = React.memo(({ mode, height = 15 }) => {
  const imageRef = useRef<HTMLImageElement>(null);
  const canvasRef = useRef<HTMLCanvasElement>(null);

  const maskRef = useRef<{ width: number; height: number; alpha: Uint8ClampedArray } | null>(null);

  const initialRgb: [number, number, number] =
    mode === "switching" ? getModeRgb("off") : getModeRgb(mode);
  const currentRgbRef = useRef<[number, number, number]>([...initialRgb]);
  const targetRgbRef = useRef<[number, number, number]>([...initialRgb]);
  const rafRef = useRef<number | null>(null);

  const paintWithRgb = (rgb: [number, number, number]) => {
    const canvas = canvasRef.current;
    const mask = maskRef.current;
    if (!canvas || !mask) return;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;

    const { width, height: h, alpha } = mask;
    if (canvas.width !== width || canvas.height !== h) {
      canvas.width = width;
      canvas.height = h;
    }

    const out = ctx.createImageData(width, h);
    const data = out.data;
    const [r, g, b] = rgb;
    for (let i = 0, p = 0; i < alpha.length; i++, p += 4) {
      data[p] = r;
      data[p + 1] = g;
      data[p + 2] = b;
      data[p + 3] = alpha[i];
    }
    ctx.putImageData(out, 0, 0);
    canvas.hidden = false;
  };

  useEffect(() => {
    const svg = imageRef.current;
    if (!svg) return;

    function buildMask(width: number, heightPx: number) {
      if (!svg || !svg.naturalWidth || !width || !heightPx) return;
      const buffer = document.createElement("canvas");
      buffer.width = width * SAMPLES;
      buffer.height = heightPx * SAMPLES;
      const painter = buffer.getContext("2d");
      if (!painter) return;

      painter.drawImage(svg, 0, 0, buffer.width, buffer.height);
      const source = painter.getImageData(0, 0, buffer.width, buffer.height).data;
      const alpha = new Uint8ClampedArray(width * heightPx);

      for (let y = 0; y < heightPx; y++) {
        for (let x = 0; x < width; x++) {
          let coverage = 0;
          for (let row = 0; row < SAMPLES; row++) {
            const start = ((y * SAMPLES + row) * buffer.width + x * SAMPLES) * 4 + 3;
            for (let col = 0; col < SAMPLES; col++) {
              coverage += source[start + col * 4];
            }
          }
          alpha[y * width + x] = Math.round(coverage / (SAMPLES * SAMPLES));
        }
      }

      maskRef.current = { width, height: heightPx, alpha };
      paintWithRgb(currentRgbRef.current);
    }

    function drawLoaded() {
      if (!svg) return;
      const bounds = svg.getBoundingClientRect();
      buildMask(
        Math.round(bounds.width * window.devicePixelRatio),
        Math.round(bounds.height * window.devicePixelRatio)
      );
    }

    const observer = new ResizeObserver(([entry]) => {
      const size = entry.devicePixelContentBoxSize?.[0];
      if (size) buildMask(size.inlineSize, size.blockSize);
      else drawLoaded();
    });

    try {
      observer.observe(svg, { box: "device-pixel-content-box" });
    } catch {
      observer.observe(svg);
    }

    svg.addEventListener("load", drawLoaded);
    if (svg.complete && svg.naturalWidth > 0) {
      drawLoaded();
    }

    return () => {
      observer.disconnect();
      svg.removeEventListener("load", drawLoaded);
    };
  }, []);

  useEffect(() => {
    const animateTo = (nextTarget: [number, number, number]) => {
      const [tr, tg, tb] = targetRgbRef.current;
      if (tr === nextTarget[0] && tg === nextTarget[1] && tb === nextTarget[2]) {
        return;
      }

      targetRgbRef.current = [...nextTarget];
      const fromRgb: [number, number, number] = [...currentRgbRef.current];
      const started = performance.now();

      if (rafRef.current !== null) {
        cancelAnimationFrame(rafRef.current);
      }

      const step = (now: number) => {
        const rawT = Math.min(1, (now - started) / TRANSITION_MS);

        const t = 1 - Math.pow(1 - rawT, 4);
        const interpolated: [number, number, number] = [
          Math.round(fromRgb[0] + (nextTarget[0] - fromRgb[0]) * t),
          Math.round(fromRgb[1] + (nextTarget[1] - fromRgb[1]) * t),
          Math.round(fromRgb[2] + (nextTarget[2] - fromRgb[2]) * t),
        ];
        currentRgbRef.current = interpolated;
        paintWithRgb(interpolated);

        if (rawT < 1) {
          rafRef.current = requestAnimationFrame(step);
        } else {
          rafRef.current = null;
        }
      };

      rafRef.current = requestAnimationFrame(step);
    };

    const effectiveMode = mode === "switching" ? "off" : mode;
    if (mode !== "switching") {
      animateTo(getModeRgb(mode));
    }

    const themeObserver = new MutationObserver(() => {
      const next = getModeRgb(effectiveMode);
      targetRgbRef.current = [...next];
      currentRgbRef.current = [...next];
      paintWithRgb(next);
    });
    themeObserver.observe(document.documentElement, { attributes: true, attributeFilter: ["class"] });

    return () => {
      themeObserver.disconnect();
      if (rafRef.current !== null) {
        cancelAnimationFrame(rafRef.current);
        rafRef.current = null;
      }
    };
  }, [mode]);

  const width = Math.round((208 / 99) * height);

  return (
    <span
      data-tauri-drag-region
      style={{ width, height }}
      className="relative inline-flex items-center shrink-0 pointer-events-none select-none"
    >
      <img
        ref={imageRef}
        src={geezaSvgUrl}
        alt="Geeza"
        draggable={false}
        style={{ width, height }}
        className="block opacity-0"
      />
      <canvas
        ref={canvasRef}
        aria-hidden="true"
        hidden
        className="absolute inset-0 w-full h-full block"
      />
    </span>
  );
});
