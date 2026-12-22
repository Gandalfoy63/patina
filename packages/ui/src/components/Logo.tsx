import { type CSSProperties, useId, useState } from "react";
import {
  CARTRIDGE,
  FULL_VIEWBOX,
  LETTER_P,
  LETTERS,
  MARK_VIEWBOX,
  STREAK_HEIGHT,
  STREAKS,
  WORD_CLIP,
  WORD_TRANSFORM,
} from "../brand/geometry";
import { cx } from "../cx";
import "../brand/logo.css";

const PRODUCT_NAME = "Patina";
/** Far enough for the P's flight path and streaks, which start off the mark. */
const MASK_BOUNDS = { x: -640, y: -320, width: 1280, height: 896 };

type LogoProps = {
  /** `full` is the cartridge P followed by "atina"; `mark` is the cartridge alone. */
  variant?: "full" | "mark";
  /** Height of the cartridge in pixels; the name scales with it. */
  size?: number;
  /** Plays the intro when it appears and again on click. Reduced motion shows the last frame. */
  isAnimated?: boolean;
  /** Sinks "atina" into the baseline, leaving the mark alone; false raises it again. */
  isWordHidden?: boolean;
  className?: string;
};

/**
 * The Patina logo, drawn inline so it takes the theme's colours. Every
 * screen uses this component, so changing `brand/geometry.ts` changes the
 * logo everywhere.
 */
export function Logo({
  variant = "full",
  size = 24,
  isAnimated = true,
  isWordHidden = false,
  className,
}: LogoProps) {
  // React's ids hold characters that break url(#…) references in some engines.
  const id = `patina-logo-${useId().replace(/[^\w-]/g, "")}`;
  // A new key remounts the drawing, which starts the intro over.
  const [playCount, setPlayCount] = useState(0);
  const isFull = variant === "full";
  const width = isFull ? (size * FULL_VIEWBOX.width) / FULL_VIEWBOX.height : size;
  const viewBox = isFull
    ? `${FULL_VIEWBOX.x} ${FULL_VIEWBOX.y} ${FULL_VIEWBOX.width} ${FULL_VIEWBOX.height}`
    : MARK_VIEWBOX;
  return (
    // biome-ignore lint/a11y/useKeyWithClickEvents: replaying the intro is a pointer-only flourish; the logo is not a control
    <svg
      key={playCount}
      onClick={isAnimated ? () => setPlayCount(playCount + 1) : undefined}
      role="img"
      aria-label={PRODUCT_NAME}
      viewBox={viewBox}
      width={width}
      height={size}
      overflow="visible"
      className={cx("shrink-0", isAnimated && "patina-logo-intro cursor-pointer", className)}
    >
      {isAnimated ? <AnimatedMark id={id} /> : <StillMark />}
      {isFull && <Word id={id} isHidden={isWordHidden} />}
    </svg>
  );
}

export function StillMark() {
  return <path className="fill-brand" fillRule="evenodd" d={`${CARTRIDGE} ${LETTER_P}`} />;
}

/**
 * The P flies in from the left. One flying P is drawn twice: as a hole in
 * the cartridge where it is inside, and solid, with its streaks, where it
 * is still outside. Only the cartridge takes the knock, so it tips around
 * its own bottom edge.
 */
export function AnimatedMark({ id }: { id: string }) {
  const holeId = `${id}-hole`;
  const outsideId = `${id}-outside`;
  return (
    <>
      <defs>
        <mask id={holeId} maskUnits="userSpaceOnUse" {...MASK_BOUNDS}>
          <rect {...MASK_BOUNDS} fill="white" />
          <path className="patina-logo-fly" fillRule="evenodd" d={LETTER_P} fill="black" />
        </mask>
        <mask id={outsideId} maskUnits="userSpaceOnUse" {...MASK_BOUNDS}>
          <rect {...MASK_BOUNDS} fill="white" />
          <path d={CARTRIDGE} fill="black" />
        </mask>
      </defs>
      <g className="patina-logo-knock">
        <path className="patina-logo-shell fill-brand" d={CARTRIDGE} mask={`url(#${holeId})`} />
      </g>
      <g mask={`url(#${outsideId})`}>
        <g className="patina-logo-fly fill-brand">
          <g className="patina-logo-streaks">
            {STREAKS.map((streak) => (
              <rect
                key={streak.y}
                x={streak.x}
                y={streak.y}
                width={streak.width}
                height={STREAK_HEIGHT}
                rx={STREAK_HEIGHT / 2}
                opacity={streak.opacity}
              />
            ))}
          </g>
          <path fillRule="evenodd" d={LETTER_P} />
        </g>
      </g>
    </>
  );
}

/**
 * "atina", each letter rising out of the baseline in turn. The group around
 * each letter does the hiding, apart from the intro on the letter itself, so
 * either can happen at any time without a jump.
 */
function Word({ id, isHidden }: { id: string; isHidden: boolean }) {
  const clipId = `${id}-word`;
  return (
    <g clipPath={`url(#${clipId})`}>
      <defs>
        <clipPath id={clipId}>
          <rect {...WORD_CLIP} />
        </clipPath>
      </defs>
      <g transform={WORD_TRANSFORM} className="fill-fg" data-hidden={isHidden}>
        {LETTERS.map((letter, index) => (
          <g
            // biome-ignore lint/suspicious/noArrayIndexKey: the letters are fixed and "a" appears twice
            key={index}
            className="patina-logo-slot"
            style={
              {
                "--patina-letter": index,
                "--patina-letter-from-end": LETTERS.length - 1 - index,
              } as CSSProperties
            }
          >
            <path className="patina-logo-letter" fillRule="evenodd" d={letter} />
          </g>
        ))}
      </g>
    </g>
  );
}
