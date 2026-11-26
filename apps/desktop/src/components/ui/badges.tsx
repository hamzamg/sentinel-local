import type { ReactNode } from "react";
import type { TranslationKey } from "../../i18n";
import { useI18n } from "../../i18n";
import { alertStatusKey, classNames, healthKey, severityKey, signatureKey } from "../../lib/format";
import type { AlertStatus, HealthState, Severity, SignatureStatus } from "../../lib/types";

type Tone = "neutral" | "accent" | "warn" | "danger" | "success" | "info";

const toneClasses: Record<Tone, string> = {
  neutral: "border-line bg-canvas text-muted",
  accent: "border-accent/25 bg-accent-soft text-accent",
  warn: "border-warn/25 bg-warn-soft text-warn",
  danger: "border-danger/25 bg-danger-soft text-danger",
  success: "border-success/25 bg-success-soft text-success",
  info: "border-info/25 bg-info-soft text-info",
};

export function Badge({
  children,
  tone = "neutral",
  className,
}: {
  children: ReactNode;
  tone?: Tone;
  className?: string;
}) {
  return (
    <span
      className={classNames(
        "inline-flex items-center gap-1.5 rounded-full border px-2 py-0.5 text-[0.68rem] font-semibold leading-5 whitespace-nowrap",
        toneClasses[tone],
        className,
      )}
    >
      {children}
    </span>
  );
}

export function SeverityBadge({ severity, showScore }: { severity: Severity; showScore?: number }) {
  const { t } = useI18n();
  const tone: Tone =
    severity === "critical"
      ? "danger"
      : severity === "high"
        ? "warn"
        : severity === "medium"
          ? "info"
          : severity === "low"
            ? "accent"
            : "neutral";
  return (
    <Badge tone={tone}>
      <span aria-hidden="true" className="size-1.5 rounded-full bg-current opacity-80" />
      {t(severityKey(severity))}
      {typeof showScore === "number" ? (
        <span className="font-mono text-[0.65rem] opacity-70">{showScore}</span>
      ) : null}
    </Badge>
  );
}

export function HealthBadge({ state }: { state: HealthState }) {
  const { t } = useI18n();
  const tone: Tone =
    state === "healthy"
      ? "success"
      : state === "degraded" || state === "starting"
        ? "warn"
        : state === "unauthorized" || state === "error"
          ? "danger"
          : "neutral";
  return (
    <Badge tone={tone}>
      <span aria-hidden="true" className="size-1.5 rounded-full bg-current" />
      {t(healthKey(state))}
    </Badge>
  );
}

export function AlertStatusBadge({ status }: { status: AlertStatus }) {
  const { t } = useI18n();
  const tone: Tone =
    status === "new"
      ? "accent"
      : status === "investigating"
        ? "warn"
        : status === "resolved"
          ? "success"
          : status === "false_positive"
            ? "neutral"
            : "info";
  return <Badge tone={tone}>{t(alertStatusKey(status))}</Badge>;
}

export function SignatureBadge({ status }: { status: SignatureStatus }) {
  const { t } = useI18n();
  const tone: Tone =
    status === "valid"
      ? "success"
      : status === "unsigned"
        ? "warn"
        : status === "invalid"
          ? "danger"
          : "neutral";
  return <Badge tone={tone}>{t(signatureKey(status))}</Badge>;
}

export function ScopeBadge({ scope }: { scope: string }) {
  const { t } = useI18n();
  return <Badge tone="neutral">{t(`scope.${scope}` as TranslationKey)}</Badge>;
}

export function NewBadge() {
  const { t } = useI18n();
  return (
    <Badge tone="accent" className="uppercase tracking-wide">
      {t("common.new")}
    </Badge>
  );
}
