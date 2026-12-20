import markUrl from "../brand/mark.svg";
import { cx } from "../cx";

const PRODUCT_NAME = "Patina";

type LogoProps = {
  /** `full` shows the mark and the product name, `mark` only the symbol. */
  variant?: "full" | "mark";
  /** Height of the mark in pixels. The name scales with it. */
  size?: number;
  className?: string;
};

/**
 * The Patina logo. Every screen uses this component, so replacing
 * `packages/ui/src/brand/mark.svg` changes the logo everywhere.
 */
export function Logo({ variant = "full", size = 24, className }: LogoProps) {
  const mark = (
    <img
      src={markUrl}
      width={size}
      height={size}
      alt={variant === "mark" ? PRODUCT_NAME : ""}
      draggable={false}
    />
  );

  if (variant === "mark") {
    return <span className={cx("inline-flex shrink-0", className)}>{mark}</span>;
  }

  return (
    <span className={cx("inline-flex shrink-0 items-center gap-2", className)}>
      {mark}
      <span className="font-semibold text-fg" style={{ fontSize: size * 0.75 }}>
        {PRODUCT_NAME}
      </span>
    </span>
  );
}
