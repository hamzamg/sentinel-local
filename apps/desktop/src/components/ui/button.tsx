import type { ButtonHTMLAttributes, ReactNode } from "react";
import { classNames } from "../../lib/format";

type ButtonVariant = "primary" | "secondary" | "ghost" | "danger" | "quiet";
type ButtonSize = "sm" | "md";

const buttonVariants: Record<ButtonVariant, string> = {
  primary: "bg-accent text-on-accent border border-transparent hover:bg-accent-strong shadow-sm",
  secondary: "bg-raised text-ink border border-line hover:border-line-strong hover:bg-canvas",
  ghost:
    "bg-transparent text-muted border border-transparent hover:bg-accent-soft hover:text-accent",
  danger: "bg-danger text-on-danger border border-transparent hover:opacity-90",
  quiet: "bg-accent-soft text-accent border border-accent/15 hover:border-accent/30",
};

const buttonSizes: Record<ButtonSize, string> = {
  sm: "h-8 px-3 text-xs gap-1.5",
  md: "h-9.5 px-4 text-sm gap-2",
};

export function Button({
  variant = "secondary",
  size = "md",
  icon,
  loading = false,
  className,
  children,
  disabled,
  ...props
}: ButtonHTMLAttributes<HTMLButtonElement> & {
  variant?: ButtonVariant;
  size?: ButtonSize;
  icon?: ReactNode;
  loading?: boolean;
}) {
  return (
    <button
      type="button"
      className={classNames(
        "inline-flex items-center justify-center rounded-lg font-semibold transition-colors disabled:cursor-not-allowed disabled:opacity-50",
        buttonVariants[variant],
        buttonSizes[size],
        className,
      )}
      disabled={disabled || loading}
      {...props}
    >
      {loading ? <Spinner /> : icon}
      {children}
    </button>
  );
}

export function Spinner({ className }: { className?: string }) {
  return (
    <span
      aria-hidden="true"
      className={classNames(
        "inline-block size-3.5 animate-spin rounded-full border-2 border-current border-t-transparent",
        className,
      )}
    />
  );
}
