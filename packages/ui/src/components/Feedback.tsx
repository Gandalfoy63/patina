import { CircleAlert, type LucideIcon } from "lucide-react";
import type { CSSProperties, ReactNode } from "react";
import { cx } from "../cx";

/** A fixed-size placeholder shown while content loads, so nothing jumps. */
export function Skeleton({ className, style }: { className?: string; style?: CSSProperties }) {
  return (
    <div
      aria-hidden
      style={style}
      className={cx(
        "animate-pulse rounded-md bg-surface-raised",
        // Dialogs and hover cards have that very colour, which would hide it.
        "in-[[role=tooltip]]:bg-surface-hover in-[dialog]:bg-surface-hover",
        className,
      )}
    />
  );
}

type EmptyStateProps = {
  icon: LucideIcon;
  title: string;
  description?: string;
  action?: ReactNode;
  className?: string;
};

export function EmptyState({ icon: Icon, title, description, action, className }: EmptyStateProps) {
  return (
    <div
      className={cx(
        "fade-in flex flex-col items-center justify-center gap-3 px-6 py-16 text-center",
        className,
      )}
    >
      <Icon size={32} className="text-fg-subtle" aria-hidden />
      <h2 className="text-lg font-semibold">{title}</h2>
      {description && <p className="max-w-md text-fg-muted">{description}</p>}
      {action && <div className="mt-2">{action}</div>}
    </div>
  );
}

type ErrorStateProps = {
  title: string;
  message: string;
  action?: ReactNode;
  className?: string;
};

export function ErrorState({ title, message, action, className }: ErrorStateProps) {
  return (
    <div
      role="alert"
      className={cx(
        "fade-in flex flex-col items-center justify-center gap-3 px-6 py-16 text-center",
        className,
      )}
    >
      <CircleAlert size={32} className="text-danger" aria-hidden />
      <h2 className="text-lg font-semibold">{title}</h2>
      <p className="max-w-md text-fg-muted">{message}</p>
      {action && <div className="mt-2">{action}</div>}
    </div>
  );
}

export type BadgeTone = "neutral" | "accent" | "success" | "warning" | "danger" | "info";

const BADGE_TONES: Record<BadgeTone, string> = {
  neutral: "text-fg-muted border-border-strong",
  accent: "text-accent border-accent",
  success: "text-success border-success",
  warning: "text-warning border-warning",
  danger: "text-danger border-danger",
  info: "text-info border-info",
};

type BadgeProps = {
  tone?: BadgeTone;
  icon?: LucideIcon;
  /** Any 12 px mark in place of `icon`, such as a brand logo. */
  leading?: ReactNode;
  children: ReactNode;
  className?: string;
};

export function Badge({ tone = "neutral", icon: Icon, leading, children, className }: BadgeProps) {
  return (
    <span
      className={cx(
        "inline-flex h-6 items-center gap-1 rounded-sm border px-2 text-xs font-semibold",
        "transition-colors duration-(--duration-base) ease-standard",
        BADGE_TONES[tone],
        className,
      )}
    >
      {leading ?? (Icon && <Icon size={12} aria-hidden />)}
      {children}
    </span>
  );
}

type ProgressProps = {
  /** From 0 to 1. Leave undefined for an indeterminate bar. */
  value?: number;
  label: string;
  className?: string;
};

export function Progress({ value, label, className }: ProgressProps) {
  const percent =
    value === undefined ? undefined : Math.round(Math.min(1, Math.max(0, value)) * 100);
  return (
    <div
      role="progressbar"
      aria-label={label}
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={percent}
      className={cx("h-1.5 w-full overflow-hidden rounded-sm bg-surface-hover", className)}
    >
      {/* Two elements, so a bar that learns its value grows from 0 instead of from the travelling piece. */}
      {percent === undefined ? (
        <div
          key="travel"
          className="progress-travel h-full w-1/3 bg-accent"
          // At rest with reduced motion: in the middle, where it reads as no value.
          style={{ transform: "translateX(100%)" }}
        />
      ) : (
        <div
          key="value"
          className="progress-grow h-full origin-left bg-accent transition-transform duration-(--duration-slow) ease-standard"
          style={{ transform: `scaleX(${percent / 100})` }}
        />
      )}
    </div>
  );
}

export function Kbd({ children }: { children: ReactNode }) {
  return (
    <kbd className="inline-flex h-5 min-w-5 items-center justify-center rounded-sm border border-border-strong px-1 font-sans text-xs text-fg-subtle">
      {children}
    </kbd>
  );
}
