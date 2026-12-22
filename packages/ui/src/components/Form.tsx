import { Check, ChevronDown, type LucideIcon } from "lucide-react";
import type {
  CSSProperties,
  InputHTMLAttributes,
  KeyboardEvent,
  ReactNode,
  Ref,
  TextareaHTMLAttributes,
} from "react";
import { useEffect, useId, useRef, useState } from "react";
import { cx } from "../cx";

/** Matches the list's `max-h-72` and `mt-1`, to decide whether it fits below. */
const LIST_MAX_HEIGHT_PX = 288;
const LIST_GAP_PX = 4;

// No width here: inputs fill their container, selects size to their options.
const FIELD_CLASSES =
  "h-10 rounded-md border border-border bg-surface px-3 text-sm text-fg placeholder:text-fg-subtle hover:border-border-strong disabled:opacity-50";

type InputProps = InputHTMLAttributes<HTMLInputElement> & { ref?: Ref<HTMLInputElement> };

export function Input({ className, ...rest }: InputProps) {
  return <input className={cx(FIELD_CLASSES, "w-full", className)} {...rest} />;
}

type TextareaProps = TextareaHTMLAttributes<HTMLTextAreaElement> & {
  ref?: Ref<HTMLTextAreaElement>;
};

/** Several lines of text: posts, comments, reviews. */
export function Textarea({ className, rows = 3, ...rest }: TextareaProps) {
  return (
    <textarea
      rows={rows}
      className={cx(FIELD_CLASSES, "h-auto w-full resize-y py-2 leading-normal", className)}
      {...rest}
    />
  );
}

export type SelectOption = { value: string; label: string; icon?: ReactNode };

type SelectProps = {
  options: SelectOption[];
  value: string;
  onChange: (value: string) => void;
  id?: string;
  "aria-label"?: string;
  /** Focus it when its dialog opens. */
  "data-autofocus"?: boolean;
  disabled?: boolean;
  className?: string;
};

/**
 * A select built from a button and a listbox, not the native element: native
 * popups take the keyboard away from the page and a controller cannot drive them.
 * Enter, Space or the controller's A button opens it; arrows move; Escape closes.
 */
export function Select({
  options,
  value,
  onChange,
  id,
  disabled,
  className,
  ...aria
}: SelectProps) {
  const [isOpen, setIsOpen] = useState(false);
  const [activeIndex, setActiveIndex] = useState(0);
  // Placed against the window, so a dialog's scrolling body never clips it.
  const [placement, setPlacement] = useState<CSSProperties>({});
  const buttonRef = useRef<HTMLButtonElement>(null);
  const listRef = useRef<HTMLDivElement>(null);
  const listId = useId();
  const selectedIndex = Math.max(
    0,
    options.findIndex((option) => option.value === value),
  );
  const selected = options[selectedIndex];

  useEffect(() => {
    if (!isOpen) return;
    listRef.current?.querySelector<HTMLElement>(`[data-index="${activeIndex}"]`)?.focus();
  }, [isOpen, activeIndex]);

  const place = () => {
    const button = buttonRef.current?.getBoundingClientRect();
    if (!button) return;
    const roomBelow = window.innerHeight - button.bottom - LIST_GAP_PX;
    const isAbove = roomBelow < LIST_MAX_HEIGHT_PX && button.top > roomBelow;
    setPlacement({
      position: "fixed",
      left: button.left,
      minWidth: button.width,
      ...(isAbove
        ? { bottom: window.innerHeight - button.top + LIST_GAP_PX }
        : { top: button.bottom + LIST_GAP_PX }),
    });
  };
  // The page or dialog may scroll under an open list: follow the button.
  // biome-ignore lint/correctness/useExhaustiveDependencies: place reads only refs and the window
  useEffect(() => {
    if (!isOpen) return;
    const follow = () => place();
    window.addEventListener("scroll", follow, true);
    window.addEventListener("resize", follow);
    return () => {
      window.removeEventListener("scroll", follow, true);
      window.removeEventListener("resize", follow);
    };
  }, [isOpen]);

  const open = () => {
    setActiveIndex(selectedIndex);
    place();
    setIsOpen(true);
  };
  const close = () => {
    setIsOpen(false);
    buttonRef.current?.focus();
  };
  const choose = (option: SelectOption) => {
    if (option.value !== value) onChange(option.value);
    close();
  };

  const onListKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    const last = options.length - 1;
    const moves: Record<string, number> = {
      ArrowDown: Math.min(activeIndex + 1, last),
      ArrowUp: Math.max(activeIndex - 1, 0),
      Home: 0,
      End: last,
    };
    const next = moves[event.key];
    if (next !== undefined) {
      event.preventDefault();
      setActiveIndex(next);
    } else if (event.key === "Escape" || event.key === "Tab") {
      event.preventDefault();
      close();
    }
  };

  return (
    <span className={cx("relative inline-flex", className)}>
      <button
        ref={buttonRef}
        id={id}
        type="button"
        disabled={disabled}
        aria-haspopup="listbox"
        aria-expanded={isOpen}
        aria-controls={isOpen ? listId : undefined}
        onClick={() => (isOpen ? close() : open())}
        onKeyDown={(event) => {
          if (event.key === "ArrowDown" && event.altKey) {
            event.preventDefault();
            open();
          }
        }}
        className={cx(
          FIELD_CLASSES,
          "inline-flex w-full items-center justify-between gap-3 text-left",
        )}
        {...aria}
      >
        <span className="inline-flex min-w-0 items-center gap-2">
          {selected?.icon}
          <span className="truncate">{selected?.label}</span>
        </span>
        <ChevronDown aria-hidden size={16} className="shrink-0 text-fg-subtle" />
      </button>
      {isOpen && (
        <div
          ref={listRef}
          id={listId}
          role="listbox"
          aria-label={aria["aria-label"]}
          onKeyDown={onListKeyDown}
          onBlur={(event) => {
            if (!event.currentTarget.contains(event.relatedTarget)) setIsOpen(false);
          }}
          style={placement}
          className="z-30 max-h-72 overflow-y-auto rounded-md border border-border bg-surface-raised py-1 shadow-overlay"
        >
          {options.map((option, index) => (
            <div
              key={option.value}
              role="option"
              tabIndex={-1}
              data-index={index}
              aria-selected={option.value === value}
              onClick={() => choose(option)}
              onKeyDown={(event) => {
                if (event.key === "Enter" || event.key === " ") {
                  event.preventDefault();
                  choose(option);
                }
              }}
              onMouseEnter={() => setActiveIndex(index)}
              className={cx(
                "flex h-9 cursor-pointer items-center gap-2 whitespace-nowrap px-3 text-sm outline-none",
                index === activeIndex ? "bg-surface-hover text-fg" : "text-fg-muted",
              )}
            >
              <Check
                aria-hidden
                size={14}
                className={option.value === value ? "text-accent" : "invisible"}
              />
              {option.icon}
              {option.label}
            </div>
          ))}
        </div>
      )}
    </span>
  );
}

type FieldProps = {
  label: string;
  description?: string;
  children: (id: string) => ReactNode;
  className?: string;
  /** Shown before the label, in the subtle text colour. */
  icon?: LucideIcon;
};

/** A labelled form row. The render prop receives the id to put on the control. */
export function Field({ label, description, children, className, icon: Icon }: FieldProps) {
  const id = useId();
  return (
    <div className={cx("flex flex-col gap-2", className)}>
      <label htmlFor={id} className="flex items-center gap-2 font-semibold">
        {Icon && <Icon aria-hidden size={16} className="shrink-0 text-fg-subtle" />}
        {label}
      </label>
      {description && <p className="text-fg-muted">{description}</p>}
      {children(id)}
    </div>
  );
}

type SwitchProps = {
  label: string;
  description?: string;
  checked: boolean;
  disabled?: boolean;
  onChange: (checked: boolean) => void;
  /** Shown before the label, in the subtle text colour. */
  icon?: LucideIcon;
};

export function Switch({
  label,
  description,
  checked,
  disabled,
  onChange,
  icon: Icon,
}: SwitchProps) {
  const id = useId();
  return (
    <div className="flex items-start justify-between gap-6">
      <div className="flex flex-col gap-1">
        <label htmlFor={id} className="flex items-center gap-2 font-semibold">
          {Icon && <Icon aria-hidden size={16} className="shrink-0 text-fg-subtle" />}
          {label}
        </label>
        {description && <p className="text-fg-muted">{description}</p>}
      </div>
      <button
        id={id}
        type="button"
        role="switch"
        aria-checked={checked}
        disabled={disabled}
        onClick={() => onChange(!checked)}
        className={cx(
          "relative h-6 w-10 shrink-0 rounded-lg transition-colors duration-(--duration-fast) ease-standard disabled:opacity-50",
          checked ? "bg-accent" : "bg-surface-hover",
        )}
      >
        <span
          aria-hidden
          className={cx(
            "absolute top-1 left-1 size-4 rounded-lg bg-fg transition-transform duration-(--duration-fast) ease-standard",
            checked && "translate-x-4",
          )}
        />
      </button>
    </div>
  );
}

type CheckboxProps = {
  label: ReactNode;
  description?: ReactNode;
  checked: boolean;
  disabled?: boolean;
  onChange: (checked: boolean) => void;
};

/** A native checkbox: Space toggles it, and a controller's A button clicks it. */
export function Checkbox({ label, description, checked, disabled, onChange }: CheckboxProps) {
  const id = useId();
  return (
    <div className="flex items-start gap-3">
      <input
        id={id}
        type="checkbox"
        checked={checked}
        disabled={disabled}
        onChange={(event) => onChange(event.target.checked)}
        className="mt-0.5 size-4 shrink-0 rounded-sm accent-accent outline-none focus-visible:ring-2 focus-visible:ring-focus focus-visible:ring-offset-2 focus-visible:ring-offset-surface-raised"
      />
      <label htmlFor={id} className="min-w-0 flex-1">
        <span className="block text-fg">{label}</span>
        {description && <span className="block text-fg-subtle text-sm">{description}</span>}
      </label>
    </div>
  );
}
