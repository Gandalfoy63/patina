import { cx } from "./cx";

export type ButtonVariant = "primary" | "accent" | "secondary" | "ghost" | "danger";
export type ButtonSize = "sm" | "md" | "lg";

const VARIANT_CLASSES: Record<ButtonVariant, string> = {
  /** Play, Install and Download only. */
  primary: "bg-play text-on-play hover:bg-play-hover active:bg-play-pressed",
  /** Moving forward through onboarding and other guided flows. */
  accent: "bg-accent text-on-accent hover:bg-accent-hover active:bg-accent-pressed",
  secondary: "bg-surface-raised text-fg hover:bg-surface-hover border border-border",
  ghost: "text-fg-muted hover:bg-surface-hover hover:text-fg",
  danger: "bg-surface-raised text-danger hover:bg-surface-hover border border-border",
};

const SIZE_CLASSES: Record<ButtonSize, string> = {
  sm: "h-8 gap-2 text-sm",
  md: "h-10 gap-2 text-sm",
  lg: "h-12 gap-3 text-base",
};

// Padding and square width are separate so the two shapes never set conflicting classes.
const PADDING_CLASSES: Record<ButtonSize, string> = { sm: "px-3", md: "px-4", lg: "px-6" };
const SQUARE_CLASSES: Record<ButtonSize, string> = { sm: "w-8", md: "w-10", lg: "w-12" };

export type ButtonShape = "default" | "square";

export const buttonClasses = (
  variant: ButtonVariant = "secondary",
  size: ButtonSize = "md",
  shape: ButtonShape = "default",
) =>
  cx(
    "inline-flex select-none items-center justify-center rounded-md font-semibold whitespace-nowrap",
    "transition-[color,background-color,border-color,opacity,scale] duration-(--duration-fast) ease-standard",
    "active:scale-[0.97]",
    "disabled:pointer-events-none disabled:opacity-50 aria-disabled:opacity-50",
    VARIANT_CLASSES[variant],
    SIZE_CLASSES[size],
    shape === "square" ? SQUARE_CLASSES[size] : PADDING_CLASSES[size],
  );
