import type { InputHTMLAttributes, ReactNode, Ref, SelectHTMLAttributes } from "react";
import { useId } from "react";
import { cx } from "../cx";

const FIELD_CLASSES =
  "h-10 w-full rounded-md border border-border bg-surface px-3 text-sm text-fg placeholder:text-fg-subtle hover:border-border-strong disabled:opacity-50";

type InputProps = InputHTMLAttributes<HTMLInputElement> & { ref?: Ref<HTMLInputElement> };

export function Input({ className, ...rest }: InputProps) {
  return <input className={cx(FIELD_CLASSES, className)} {...rest} />;
}

type SelectOption = { value: string; label: string };

type SelectProps = Omit<SelectHTMLAttributes<HTMLSelectElement>, "children"> & {
  options: SelectOption[];
};

export function Select({ options, className, ...rest }: SelectProps) {
  return (
    <select className={cx(FIELD_CLASSES, "pr-8", className)} {...rest}>
      {options.map((option) => (
        <option key={option.value} value={option.value}>
          {option.label}
        </option>
      ))}
    </select>
  );
}

type FieldProps = {
  label: string;
  description?: string;
  children: (id: string) => ReactNode;
};

/** A labelled form row. The render prop receives the id to put on the control. */
export function Field({ label, description, children }: FieldProps) {
  const id = useId();
  return (
    <div className="flex flex-col gap-2">
      <label htmlFor={id} className="font-semibold">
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
};

export function Switch({ label, description, checked, disabled, onChange }: SwitchProps) {
  const id = useId();
  return (
    <div className="flex items-start justify-between gap-6">
      <div className="flex flex-col gap-1">
        <label htmlFor={id} className="font-semibold">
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
