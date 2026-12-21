import React, { useEffect, useLayoutEffect, useRef, useState } from "react";

interface SmoothTextProps {
  text: string;
  className?: string;
  align?: "left" | "right";
  animateWidth?: boolean;
}

export const SmoothText: React.FC<SmoothTextProps> = React.memo(
  ({ text, className = "", align = "left", animateWidth = false }) => {
    const [curr, setCurr] = useState(text);
    const [prev, setPrev] = useState<string | null>(null);
    const [gen, setGen] = useState(0);
    const [width, setWidth] = useState<number | undefined>(undefined);
    const measureRef = useRef<HTMLSpanElement | null>(null);

    useEffect(() => {
      if (text === curr) return;
      setPrev(curr);
      setCurr(text);
      setGen((g) => g + 1);
    }, [text, curr]);

    useEffect(() => {
      if (prev === null) return;
      const timer = window.setTimeout(() => setPrev(null), 420);
      return () => window.clearTimeout(timer);
    }, [gen, prev]);

    useLayoutEffect(() => {
      if (!animateWidth || !measureRef.current) return;
      const element = measureRef.current;
      const measure = () => {
        const measured = Math.ceil(element.getBoundingClientRect().width);
        if (measured > 0) setWidth(measured);
      };
      measure();
      const observer = new ResizeObserver(measure);
      observer.observe(element);
      return () => observer.disconnect();
    }, [curr, animateWidth]);

    const alignClass =
      align === "right" ? "justify-items-end text-right" : "justify-items-start";

    return (
      <span
        style={animateWidth && width !== undefined ? { width } : undefined}
        className={`relative inline-grid items-center overflow-hidden whitespace-nowrap ${
          animateWidth
            ? "shrink-0 transition-[width] duration-[550ms] ease-swift"
            : ""
        } ${alignClass} ${className}`}
      >
        {animateWidth && (
          <span
            ref={measureRef}
            aria-hidden="true"
            className="invisible pointer-events-none absolute top-0 left-0 w-max whitespace-nowrap"
          >
            {curr}
          </span>
        )}
        {prev !== null && (
          <span
            key={`out-${gen}`}
            aria-hidden="true"
            className="col-start-1 row-start-1 truncate max-w-full pointer-events-none animate-text-out"
          >
            {prev}
          </span>
        )}
        <span
          key={`in-${gen}`}
          className={`col-start-1 row-start-1 truncate max-w-full ${
            gen > 0 ? "animate-text-in" : ""
          }`}
        >
          {curr}
        </span>
      </span>
    );
  }
);
