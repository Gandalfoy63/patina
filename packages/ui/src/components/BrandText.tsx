import { type CSSProperties, useId, useLayoutEffect, useRef, useState } from "react";
import {
  ASCENDER,
  BASELINE,
  DESCENDER,
  layoutText,
  type PlacedGlyph,
  X_HEIGHT,
} from "../brand/glyphs";
import { cx } from "../cx";
import "../brand/text.css";

/** `in` raises the letters, `out` sinks them, `static` shows them without motion. */
export type BrandTextState = "in" | "out" | "static";

type BrandTextProps = {
  /** Drawn in lowercase. Accents are dropped in the drawing, kept in the label. */
  text: string;
  /** Height in pixels of a letter without ascender, like "a". The drawing is 16/9 of that tall. */
  size: number;
  state?: BrandTextState;
  /** Wait before the first letter rises. */
  delayMs?: number;
  /** Milliseconds between two letters. */
  stagger?: number;
  className?: string;
  ariaLabel?: string;
};

/** A line of text in the logo's own letters. */
export function BrandText({
  text,
  size,
  state = "in",
  delayMs = 0,
  stagger = 45,
  className,
  ariaLabel,
}: BrandTextProps) {
  const { glyphs, width } = layoutText(text);
  const height = DESCENDER - ASCENDER;
  const scale = size / X_HEIGHT;
  return (
    <svg
      role="img"
      aria-label={ariaLabel ?? text}
      viewBox={`0 ${ASCENDER} ${width} ${height}`}
      width={width * scale}
      height={height * scale}
      className={cx("inline-block shrink-0 fill-fg", className)}
    >
      <BrandLetters
        glyphs={glyphs}
        width={width}
        state={state}
        delayMs={delayMs}
        stagger={stagger}
      />
    </svg>
  );
}

type BrandLettersProps = {
  glyphs: PlacedGlyph[];
  width: number;
  state: BrandTextState;
  delayMs: number;
  stagger: number;
};

/** The letters alone, in glyph units, for drawings that hold more than text. */
export function BrandLetters({ glyphs, width, state, delayMs, stagger }: BrandLettersProps) {
  // React's ids hold characters that break url(#…) references in some engines.
  const id = `patina-text-${useId().replace(/[^\w-]/g, "")}`;
  const groupRef = useRef<SVGGElement>(null);
  const [hasRisen, setHasRisen] = useState(state !== "in");
  useLayoutEffect(() => {
    // Measuring makes the browser commit the sunk letters as the starting
    // point; without it the transition would have nothing to start from.
    groupRef.current?.getBoundingClientRect();
    setHasRisen(true);
  }, []);
  const isShown = state !== "out" && hasRisen;
  return (
    <g ref={groupRef} className="patina-text" data-shown={isShown}>
      <defs>
        <clipPath id={`${id}-baseline`}>
          <rect x={0} y={0} width={width} height={BASELINE} />
        </clipPath>
        <clipPath id={`${id}-descender`}>
          <rect x={0} y={0} width={width} height={DESCENDER} />
        </clipPath>
      </defs>
      {glyphs.map((glyph, index) => {
        const delay = index * stagger + (state === "in" ? delayMs : 0);
        return (
          <g
            key={glyph.x}
            clipPath={`url(#${id}-${glyph.isDescending ? "descender" : "baseline"})`}
          >
            <g transform={`translate(${glyph.x} 0)`}>
              <path
                className={state === "static" ? undefined : "patina-text-letter"}
                data-descending={glyph.isDescending || undefined}
                style={{ "--patina-text-delay": `${delay}ms` } as CSSProperties}
                fillRule="evenodd"
                d={glyph.d}
              />
            </g>
          </g>
        );
      })}
    </g>
  );
}
