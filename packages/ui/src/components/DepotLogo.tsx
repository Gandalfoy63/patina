import { useId, useState } from "react";
import { MARK_VIEWBOX } from "../brand/geometry";
import { layoutText } from "../brand/glyphs";
import { cx } from "../cx";
import { BrandLetters } from "./BrandText";
import { MarkLayers } from "./CartridgeMark";
import { AnimatedMark, StillMark } from "./Logo";
import "../brand/logo.css";
import "../brand/mark.css";

const PRODUCT_NAME = "Patina Depot";
/** The front cartridge is the first letter, as in the Patina logo. */
const WORD = layoutText(PRODUCT_NAME.slice(1));

/** One cartridge's height, which `size` sets in the full logo as in <Logo />. */
const CARTRIDGE_HEIGHT = 208;
/** The stack's ink on the 256 grid. */
const STACK = { x: 34, y: 2, width: 188, height: 252 };
/** The words take the front P's cap height and baseline, one letter gap after it. */
const WORD_SCALE = 1.12;
const WORD_X = 248;
const WORD_Y = 0.88;
const FULL_WIDTH = WORD_X - STACK.x + WORD.width * WORD_SCALE;

/** When the words start to rise, and the time between letters, as in the logo's intro. */
const WORD_DELAY_MS = 1120;
const WORD_STAGGER_MS = 35;

type DepotLogoProps = {
  /** `full` is the stack followed by "atina depot"; `mark` is the stack alone. */
  variant?: "full" | "mark";
  /** As in <Logo />: the front cartridge's height for `full`, the square grid for `mark`. */
  size?: number;
  /** Plays the intro when it appears and again on click. Reduced motion shows the last frame. */
  isAnimated?: boolean;
  className?: string;
};

/** The Depot's logo: Patina's cartridge at the front of a stack of them. */
export function DepotLogo({
  variant = "full",
  size = 24,
  isAnimated = true,
  className,
}: DepotLogoProps) {
  const id = `patina-depot-${useId().replace(/[^\w-]/g, "")}`;
  // A new key remounts the drawing, which starts the intro over.
  const [playCount, setPlayCount] = useState(0);
  const isFull = variant === "full";
  const scale = size / CARTRIDGE_HEIGHT;
  return (
    // biome-ignore lint/a11y/useKeyWithClickEvents: replaying the intro is a pointer-only flourish; the logo is not a control
    <svg
      key={playCount}
      onClick={isAnimated ? () => setPlayCount(playCount + 1) : undefined}
      role="img"
      aria-label={PRODUCT_NAME}
      viewBox={isFull ? `${STACK.x} ${STACK.y} ${FULL_WIDTH} ${STACK.height}` : MARK_VIEWBOX}
      width={isFull ? FULL_WIDTH * scale : size}
      height={isFull ? STACK.height * scale : size}
      overflow="visible"
      className={cx(
        "shrink-0",
        isAnimated && "patina-logo-intro patina-depot-intro cursor-pointer",
        className,
      )}
    >
      <MarkLayers id={id} form="depot">
        {isAnimated ? <AnimatedMark /> : <StillMark />}
      </MarkLayers>
      {isFull && (
        <g transform={`translate(${WORD_X} ${WORD_Y}) scale(${WORD_SCALE})`} className="fill-fg">
          <BrandLetters
            glyphs={WORD.glyphs}
            width={WORD.width}
            state={isAnimated ? "in" : "static"}
            delayMs={WORD_DELAY_MS}
            stagger={WORD_STAGGER_MS}
          />
        </g>
      )}
    </svg>
  );
}
