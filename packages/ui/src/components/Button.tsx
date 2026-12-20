import { LoaderCircle, type LucideIcon } from "lucide-react";
import type { ButtonHTMLAttributes, ReactNode, Ref } from "react";
import { cx } from "../cx";

export type ButtonVariant = "primary" | "secondary" | "ghost" | "danger";
export type ButtonSize = "sm" | "md" | "lg";

type ButtonProps = ButtonHTMLAttributes<HTMLButtonElement> & {
  variant?: ButtonVariant;
  size?: ButtonSize;
  icon?: LucideIcon;
  isLoading?: boolean;
  /** `square` is for icon-only buttons; use `IconButton`. */
  shape?: ButtonShape;
  ref?: Ref<HTMLButtonElement>;
  children?: ReactNode;
};

const VARIANT_CLASSES: Record<ButtonVariant, string> = {
  /** Play, Install and Download only. */
  primary: "bg-play text-on-play hover:bg-play-hover active:bg-play-pressed",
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

type ButtonShape = "default" | "square";

const ICON_SIZE: Record<ButtonSize, number> = { sm: 16, md: 16, lg: 20 };

export const buttonClasses = (
  variant: ButtonVariant = "secondary",
  size: ButtonSize = "md",
  shape: ButtonShape = "default",
) =>
  cx(
    "inline-flex select-none items-center justify-center rounded-md font-semibold whitespace-nowrap",
    "transition-colors duration-(--duration-fast) ease-standard",
    "disabled:pointer-events-none disabled:opacity-50 aria-disabled:opacity-50",
    VARIANT_CLASSES[variant],
    SIZE_CLASSES[size],
    shape === "square" ? SQUARE_CLASSES[size] : PADDING_CLASSES[size],
  );

/**
 * A button. While `isLoading` it ignores clicks, so a double click never runs
 * an action twice, but it keeps focus: a disabled element would drop it, and
 * keyboard and controller users would lose their place.
 */
export function Button({
  variant = "secondary",
  size = "md",
  icon: Icon,
  isLoading = false,
  shape = "default",
  disabled,
  className,
  children,
  type = "button",
  onClick,
  ...rest
}: ButtonProps) {
  const iconSize = ICON_SIZE[size];
  return (
    <button
      type={type}
      disabled={disabled}
      aria-disabled={isLoading || undefined}
      aria-busy={isLoading || undefined}
      className={cx(buttonClasses(variant, size, shape), className)}
      onClick={(event) => {
        if (isLoading) {
          // Also stops a submit button from submitting its form again.
          event.preventDefault();
          return;
        }
        onClick?.(event);
      }}
      {...rest}
    >
      {isLoading ? (
        <LoaderCircle size={iconSize} className="animate-spin" aria-hidden />
      ) : (
        Icon && <Icon size={iconSize} aria-hidden />
      )}
      {children}
    </button>
  );
}

type IconButtonProps = Omit<ButtonProps, "children" | "icon"> & {
  icon: LucideIcon;
  /** Required: an icon button has no visible text. */
  label: string;
};

export function IconButton({
  icon: Icon,
  label,
  variant = "ghost",
  size = "md",
  className,
  ...rest
}: IconButtonProps) {
  return (
    <Button
      variant={variant}
      size={size}
      aria-label={label}
      title={label}
      shape="square"
      className={className}
      {...rest}
    >
      <Icon size={ICON_SIZE[size]} aria-hidden />
    </Button>
  );
}
