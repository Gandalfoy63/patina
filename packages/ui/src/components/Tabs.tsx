import { type KeyboardEvent, useRef } from "react";
import { cx } from "../cx";

type Tab<T extends string> = { id: T; label: string };

type TabsProps<T extends string> = {
  tabs: Tab<T>[];
  selected: T;
  onSelect: (id: T) => void;
  label: string;
  className?: string;
};

/** Tab list with arrow-key navigation, as in the WAI-ARIA tabs pattern. */
export function Tabs<T extends string>({
  tabs,
  selected,
  onSelect,
  label,
  className,
}: TabsProps<T>) {
  const listRef = useRef<HTMLDivElement>(null);

  const moveFocus = (event: KeyboardEvent<HTMLDivElement>) => {
    const step = event.key === "ArrowRight" ? 1 : event.key === "ArrowLeft" ? -1 : 0;
    if (step === 0) return;
    event.preventDefault();
    const index = tabs.findIndex((tab) => tab.id === selected);
    const next = tabs[(index + step + tabs.length) % tabs.length];
    if (!next) return;
    onSelect(next.id);
    listRef.current?.querySelector<HTMLButtonElement>(`[data-tab="${next.id}"]`)?.focus();
  };

  return (
    <div
      ref={listRef}
      role="tablist"
      aria-label={label}
      onKeyDown={moveFocus}
      className={cx("flex gap-1 border-b border-border", className)}
    >
      {tabs.map((tab) => {
        const isSelected = tab.id === selected;
        return (
          <button
            key={tab.id}
            type="button"
            role="tab"
            data-tab={tab.id}
            aria-selected={isSelected}
            tabIndex={isSelected ? 0 : -1}
            onClick={() => onSelect(tab.id)}
            className={cx(
              // The underline grows from its middle: a pseudo-element, since borders cannot be scaled.
              "relative -mb-px h-10 px-4 font-semibold transition-colors duration-(--duration-fast) ease-standard",
              "after:absolute after:inset-x-0 after:bottom-0 after:h-0.5 after:bg-accent after:transition-transform after:duration-(--duration-slow) after:ease-standard",
              isSelected
                ? "text-fg after:scale-x-100"
                : "text-fg-subtle after:scale-x-0 hover:text-fg",
            )}
          >
            {tab.label}
          </button>
        );
      })}
    </div>
  );
}
