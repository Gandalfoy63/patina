import { LoaderCircle, type LucideIcon } from "lucide-react";
import type { ButtonHTMLAttributes, ReactNode, Ref } from "react";
import {
  type ButtonShape,
  type ButtonSize,
  type ButtonVariant,
  buttonClasses,
} from "../buttonClasses";
import { cx } from "../cx";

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

/** In rem: in Big Picture icons grow with the text beside them. */
const ICON_SIZE: Record<ButtonSize, string> = { sm: "1rem", md: "1rem", lg: "1.25rem" };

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
  // Without an icon to replace, the spinner takes the place of the text, which
  // stays for its width and for screen readers: the button must not grow.
  const isTextHidden = isLoading && !Icon;
  return (
    <button
      type={type}
      disabled={disabled}
      aria-disabled={isLoading || undefined}
      aria-busy={isLoading || undefined}
      className={cx(
        buttonClasses(variant, size, shape),
        isTextHidden && "relative [-webkit-text-fill-color:transparent]",
        className,
      )}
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
        // No insets when absolute: the button's own centring places it.
        <span className={cx("fade-in inline-flex shrink-0", isTextHidden && "absolute")}>
          <LoaderCircle size={iconSize} className="animate-spin" aria-hidden />
        </span>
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
    />
  );
}
