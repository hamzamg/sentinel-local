import type {
  AlertStatus,
  Confidence,
  HealthState,
  PathScope,
  Severity,
  SignatureStatus,
} from "./types";

export function classNames(...values: Array<string | false | null | undefined>): string {
  return values.filter(Boolean).join(" ");
}

export function formatNumber(value: number): string {
  return new Intl.NumberFormat(undefined, { maximumFractionDigits: 0 }).format(value);
}

export function formatDateTime(value: string | null | undefined, lang: "en" | "ar"): string {
  if (!value) {
    return "—";
  }
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) {
    return value;
  }
  return new Intl.DateTimeFormat(lang === "ar" ? "ar" : "en-GB", {
    dateStyle: "medium",
    timeStyle: "short",
  }).format(date);
}

export function formatDate(value: string | null | undefined, lang: "en" | "ar"): string {
  if (!value) {
    return "—";
  }
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) {
    return value;
  }
  return new Intl.DateTimeFormat(lang === "ar" ? "ar" : "en-GB", {
    dateStyle: "medium",
  }).format(date);
}

export function formatRelative(value: string | null | undefined, lang: "en" | "ar"): string {
  if (!value) {
    return "—";
  }
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) {
    return value;
  }
  const seconds = Math.round((date.getTime() - Date.now()) / 1000);
  const formatter = new Intl.RelativeTimeFormat(lang === "ar" ? "ar" : "en", {
    numeric: "auto",
  });
  const absolute = Math.abs(seconds);
  if (absolute < 60) {
    return formatter.format(seconds, "second");
  }
  if (absolute < 3_600) {
    return formatter.format(Math.round(seconds / 60), "minute");
  }
  if (absolute < 86_400) {
    return formatter.format(Math.round(seconds / 3_600), "hour");
  }
  return formatter.format(Math.round(seconds / 86_400), "day");
}

export function formatDuration(seconds: number): string {
  if (!Number.isFinite(seconds) || seconds < 0) {
    return "—";
  }
  const days = Math.floor(seconds / 86_400);
  const hours = Math.floor((seconds % 86_400) / 3_600);
  const minutes = Math.floor((seconds % 3_600) / 60);
  if (days > 0) {
    return `${days}d ${hours}h`;
  }
  if (hours > 0) {
    return `${hours}h ${minutes}m`;
  }
  return `${minutes}m`;
}

export function formatBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) {
    return "0 B";
  }
  const units = ["B", "KiB", "MiB", "GiB"];
  const index = Math.min(Math.floor(Math.log(bytes) / Math.log(1024)), units.length - 1);
  return `${(bytes / 1024 ** index).toFixed(index === 0 ? 0 : 1)} ${units[index]}`;
}

export function shorten(value: string | null | undefined, max = 72): string {
  if (!value) {
    return "—";
  }
  if (value.length <= max) {
    return value;
  }
  return `${value.slice(0, max - 1)}…`;
}

export function basename(path: string | null | undefined): string {
  if (!path) {
    return "—";
  }
  const parts = path.split(/[\\/]/);
  return parts[parts.length - 1] || path;
}

export function severityKey(
  severity: Severity,
):
  | "severity.informational"
  | "severity.low"
  | "severity.medium"
  | "severity.high"
  | "severity.critical" {
  return `severity.${severity}`;
}

export function confidenceKey(confidence: Confidence) {
  return `confidence.${confidence}` as const;
}

export function healthKey(state: HealthState) {
  return `status.${state}` as const;
}

export function alertStatusKey(status: AlertStatus) {
  return `alertStatus.${status}` as const;
}

export function signatureKey(status: SignatureStatus) {
  return `signature.${status}` as const;
}

export function scopeKey(scope: PathScope) {
  return `scope.${scope}` as const;
}

export function levelKey(level: string) {
  const normalized = level.toLowerCase();
  const map = {
    critical: "level.critical",
    error: "level.error",
    warning: "level.warning",
    information: "level.information",
    verbose: "level.verbose",
  } as const;
  return map[normalized as keyof typeof map] ?? "level.information";
}

export function severityRank(severity: Severity): number {
  return ["informational", "low", "medium", "high", "critical"].indexOf(severity);
}

export function scoreTone(score: number): "low" | "medium" | "high" | "critical" {
  if (score >= 80) {
    return "critical";
  }
  if (score >= 60) {
    return "high";
  }
  if (score >= 40) {
    return "medium";
  }
  return "low";
}

export function titleCase(value: string): string {
  return value.replaceAll("_", " ").replace(/\b\w/g, (character) => character.toUpperCase());
}

export function percent(value: number, total: number): number {
  if (total <= 0) {
    return 0;
  }
  return Math.max(0, Math.min(100, Math.round((value / total) * 100)));
}

export function humanKind(value: string): string {
  return titleCase(value);
}

export function formatPort(port: number | null | undefined): string {
  return port && port > 0 ? String(port) : "—";
}
