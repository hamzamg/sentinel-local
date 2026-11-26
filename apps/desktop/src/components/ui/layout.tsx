import type { ReactNode } from "react";
import { useI18n } from "../../i18n";
import { classNames, formatNumber } from "../../lib/format";
import { AlertTriangleIcon, ShieldIcon } from "../icons";
import { Button } from "./button";

export function PageHeader({
  eyebrow,
  title,
  description,
  actions,
}: {
  eyebrow?: string;
  title: string;
  description?: string;
  actions?: ReactNode;
}) {
  return (
    <header className="fade-rise mb-6 flex flex-wrap items-end justify-between gap-4">
      <div className="min-w-0">
        {eyebrow ? <p className="eyebrow mb-2">{eyebrow}</p> : null}
        <h1 className="display text-3xl font-semibold text-ink sm:text-[2.15rem]">{title}</h1>
        {description ? (
          <p dir="auto" className="mt-2 max-w-3xl text-sm leading-6 text-muted">
            {description}
          </p>
        ) : null}
      </div>
      {actions ? <div className="flex flex-wrap items-center gap-2">{actions}</div> : null}
    </header>
  );
}

export function Card({
  title,
  subtitle,
  actions,
  children,
  className,
  padded = true,
}: {
  title?: ReactNode;
  subtitle?: ReactNode;
  actions?: ReactNode;
  children: ReactNode;
  className?: string;
  padded?: boolean;
}) {
  return (
    <section className={classNames("panel overflow-hidden", className)}>
      {title || actions ? (
        <div className="flex flex-wrap items-start justify-between gap-3 border-b border-line/80 px-5 py-4">
          <div className="min-w-0">
            {title ? <h2 className="text-sm font-semibold text-ink">{title}</h2> : null}
            {subtitle ? <p className="mt-1 text-xs leading-5 text-muted">{subtitle}</p> : null}
          </div>
          {actions ? <div className="flex shrink-0 items-center gap-2">{actions}</div> : null}
        </div>
      ) : null}
      <div className={padded ? "px-5 py-4" : ""}>{children}</div>
    </section>
  );
}

export function SectionTitle({
  title,
  hint,
  action,
}: {
  title: string;
  hint?: string;
  action?: ReactNode;
}) {
  return (
    <div className="mb-3 flex items-end justify-between gap-3">
      <div>
        <h2 className="text-sm font-semibold tracking-tight text-ink">{title}</h2>
        {hint ? <p className="mt-0.5 text-xs text-muted">{hint}</p> : null}
      </div>
      {action}
    </div>
  );
}

export function StatCard({
  label,
  value,
  hint,
  href,
  tone = "neutral",
  icon,
}: {
  label: string;
  value: number | string;
  hint?: string;
  href?: string;
  tone?: "neutral" | "accent" | "warn" | "danger";
  icon?: ReactNode;
}) {
  const accent =
    tone === "accent"
      ? "text-accent"
      : tone === "warn"
        ? "text-warn"
        : tone === "danger"
          ? "text-danger"
          : "text-ink";
  const body = (
    <>
      <div className="flex items-start justify-between gap-2">
        <p className="text-[0.7rem] font-semibold uppercase tracking-[0.13em] text-muted">
          {label}
        </p>
        {icon ? <span className="text-muted">{icon}</span> : null}
      </div>
      <p className={classNames("display numeric mt-3 text-[2.1rem] font-semibold", accent)}>
        {typeof value === "number" ? formatNumber(value) : value}
      </p>
      {hint ? <p className="mt-1 text-xs leading-5 text-muted">{hint}</p> : null}
    </>
  );
  return href ? (
    <a
      href={href}
      className="panel group block px-4 py-3.5 transition-colors hover:border-accent/40 hover:bg-accent-soft/30"
    >
      {body}
    </a>
  ) : (
    <div className="panel px-4 py-3.5">{body}</div>
  );
}

export function EmptyState({
  title,
  description,
  action,
  icon,
}: {
  title: string;
  description?: string;
  action?: ReactNode;
  icon?: ReactNode;
}) {
  return (
    <div className="flex flex-col items-center justify-center px-6 py-14 text-center">
      <div className="mb-4 flex size-11 items-center justify-center rounded-full border border-line bg-canvas text-muted">
        {icon ?? <ShieldIcon size={20} />}
      </div>
      <p className="text-sm font-semibold text-ink">{title}</p>
      {description ? (
        <p className="mt-1.5 max-w-md text-xs leading-5 text-muted">{description}</p>
      ) : null}
      {action ? <div className="mt-4">{action}</div> : null}
    </div>
  );
}

export function ErrorState({
  message,
  onRetry,
  compact = false,
}: {
  message?: string;
  onRetry?: () => void;
  compact?: boolean;
}) {
  const { t } = useI18n();
  return (
    <div
      className={classNames(
        "flex flex-wrap items-center justify-between gap-3 rounded-xl border border-danger/25 bg-danger-soft/60 text-danger",
        compact ? "px-3 py-2 text-xs" : "px-4 py-3 text-sm",
      )}
      role="alert"
    >
      <div className="flex items-center gap-2">
        <AlertTriangleIcon size={16} />
        <span>{message || t("errors.loadFailed")}</span>
      </div>
      {onRetry ? (
        <Button size="sm" variant="secondary" onClick={onRetry}>
          {t("common.retry")}
        </Button>
      ) : null}
    </div>
  );
}

export function LoadingBlock({ rows = 4 }: { rows?: number }) {
  return (
    <div className="space-y-2.5" role="status" aria-busy="true" aria-label="Loading">
      {Array.from({ length: rows }, (_, index) => (
        // biome-ignore lint/suspicious/noArrayIndexKey: static skeleton rows have no identity
        <div key={index} className="skeleton h-8 w-full" />
      ))}
    </div>
  );
}

export function Note({
  children,
  tone = "neutral",
  icon,
}: {
  children: ReactNode;
  tone?: "neutral" | "warn" | "danger" | "info";
  icon?: ReactNode;
}) {
  return (
    <div
      className={classNames(
        "flex gap-2.5 rounded-xl border px-3.5 py-3 text-xs leading-5",
        tone === "warn"
          ? "border-warn/25 bg-warn-soft/60 text-warn"
          : tone === "danger"
            ? "border-danger/25 bg-danger-soft/60 text-danger"
            : tone === "info"
              ? "border-info/25 bg-info-soft/60 text-info"
              : "border-line bg-canvas/70 text-muted",
      )}
    >
      <span className="mt-0.5 shrink-0">{icon ?? <AlertTriangleIcon size={15} />}</span>
      <div className="min-w-0">{children}</div>
    </div>
  );
}
