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
  ref?: Ref<HTMLButtonElement>;
  children?: ReactNode;
};

const VARIANT_CLASSES: Record<ButtonVariant, string> = {
  primary: "bg-accent text-on-accent hover:bg-accent-hover active:bg-accent-pressed",
  secondary: "bg-surface-raised text-fg hover:bg-surface-hover border border-border",
  ghost: "text-fg-muted hover:bg-surface-hover hover:text-fg",
  danger: "bg-surface-raised text-danger hover:bg-surface-hover border border-border",
};

const SIZE_CLASSES: Record<ButtonSize, string> = {
  sm: "h-8 gap-2 px-3 text-sm",
  md: "h-10 gap-2 px-4 text-sm",
  lg: "h-12 gap-3 px-6 text-base",
};

const ICON_SIZE: Record<ButtonSize, number> = { sm: 16, md: 16, lg: 20 };

export const buttonClasses = (variant: ButtonVariant = "secondary", size: ButtonSize = "md") =>
  cx(
    "inline-flex select-none items-center justify-center rounded-md font-semibold whitespace-nowrap",
    "transition-colors duration-(--duration-fast) ease-standard",
    "disabled:pointer-events-none disabled:opacity-50",
    VARIANT_CLASSES[variant],
    SIZE_CLASSES[size],
  );

/**
 * A button. While `isLoading`, it is disabled, so a double click never runs
 * an action twice.
 */
export function Button({
  variant = "secondary",
  size = "md",
  icon: Icon,
  isLoading = false,
  disabled,
  className,
  children,
  type = "button",
  ...rest
}: ButtonProps) {
  const iconSize = ICON_SIZE[size];
  return (
    <button
      type={type}
      disabled={disabled || isLoading}
      aria-busy={isLoading || undefined}
      className={cx(buttonClasses(variant, size), className)}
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
  const square: Record<ButtonSize, string> = { sm: "w-8 px-0", md: "w-10 px-0", lg: "w-12 px-0" };
  return (
    <Button
      variant={variant}
      size={size}
      aria-label={label}
      title={label}
      className={cx(square[size], className)}
      {...rest}
    >
      <Icon size={ICON_SIZE[size]} aria-hidden />
    </Button>
  );
}
