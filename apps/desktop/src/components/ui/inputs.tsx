import type { InputHTMLAttributes, SelectHTMLAttributes } from "react";
import { useId } from "react";
import { classNames } from "../../lib/format";
import { SearchIcon } from "../icons";

export function SearchInput({
  value,
  onChange,
  placeholder,
  className,
  ...props
}: Omit<InputHTMLAttributes<HTMLInputElement>, "onChange" | "value"> & {
  value: string;
  onChange: (value: string) => void;
}) {
  const id = useId();
  return (
    <div className={classNames("relative", className)}>
      <label htmlFor={id} className="sr-only">
        {placeholder}
      </label>
      <SearchIcon
        size={15}
        className="pointer-events-none absolute start-3 top-1/2 -translate-y-1/2 text-muted"
      />
      <input
        id={id}
        type="search"
        value={value}
        onChange={(event) => onChange(event.target.value)}
        placeholder={placeholder}
        className="h-9.5 w-full rounded-lg border border-line bg-raised ps-9 pe-3 text-sm text-ink placeholder:text-muted/70 focus:border-accent/50 focus:outline-none focus:ring-2 focus:ring-accent/20"
        {...props}
      />
    </div>
  );
}

export function SelectField({
  label,
  value,
  onChange,
  options,
  className,
  ...props
}: Omit<SelectHTMLAttributes<HTMLSelectElement>, "onChange" | "value"> & {
  label: string;
  value: string;
  onChange: (value: string) => void;
  options: Array<{ value: string; label: string }>;
}) {
  const id = useId();
  return (
    <div className={classNames("relative", className)}>
      <label htmlFor={id} className="sr-only">
        {label}
      </label>
      <select
        id={id}
        value={value}
        onChange={(event) => onChange(event.target.value)}
        className="h-9.5 min-w-36 appearance-none rounded-lg border border-line bg-raised px-3 pe-8 text-sm text-ink focus:border-accent/50 focus:outline-none focus:ring-2 focus:ring-accent/20"
        {...props}
      >
        {options.map((option) => (
          <option key={option.value} value={option.value}>
            {option.label}
          </option>
        ))}
      </select>
      <span className="pointer-events-none absolute end-3 top-1/2 -translate-y-1/2 text-[0.6rem] text-muted">
        ▾
      </span>
    </div>
  );
}

export function Switch({
  checked,
  disabled,
  label,
  onChange,
}: {
  checked: boolean;
  disabled?: boolean;
  label: string;
  onChange: (value: boolean) => void;
}) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      disabled={disabled}
      onClick={() => onChange(!checked)}
      className={classNames(
        "relative inline-flex h-5 w-9 shrink-0 items-center rounded-full border transition-colors focus:outline-none focus:ring-2 focus:ring-accent/30 disabled:cursor-not-allowed disabled:opacity-50",
        checked ? "border-accent bg-accent" : "border-line bg-line-strong",
      )}
    >
      <span
        className={classNames(
          "block size-4 rounded-full bg-white shadow-sm transition-transform duration-150",
          checked ? "translate-x-4 rtl:-translate-x-4" : "translate-x-0.5 rtl:-translate-x-0.5",
        )}
      />
    </button>
  );
}

/** A small custom tooltip rendered in a portal so scrolling panels cannot clip it. */
