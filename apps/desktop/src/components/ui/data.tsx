import type { CSSProperties, ReactNode } from "react";
import { scoreTone } from "../../lib/format";

export function Field({
  label,
  hint,
  children,
  htmlFor,
}: {
  label: string;
  hint?: string;
  children: ReactNode;
  htmlFor?: string;
}) {
  return (
    <div className="space-y-1.5">
      <label htmlFor={htmlFor} className="block text-xs font-semibold text-ink">
        {label}
      </label>
      {children}
      {hint ? <p className="text-[0.7rem] leading-5 text-muted">{hint}</p> : null}
    </div>
  );
}

export function DefinitionList({ items }: { items: Array<[string, ReactNode]> }) {
  return (
    <dl className="grid grid-cols-1 gap-x-6 gap-y-3 sm:grid-cols-2">
      {items.map(([label, value]) => (
        <div key={label} className="min-w-0">
          <dt className="text-[0.68rem] font-semibold uppercase tracking-[0.1em] text-muted">
            {label}
          </dt>
          <dd className="mt-1 break-words text-sm text-ink">{value}</dd>
        </div>
      ))}
    </dl>
  );
}

export function KeyValue({ value }: { value: unknown }) {
  if (value === null || value === undefined) {
    return <span className="text-muted">—</span>;
  }
  if (typeof value === "string" || typeof value === "number" || typeof value === "boolean") {
    return <span className="break-all font-mono text-[0.72rem]">{String(value)}</span>;
  }
  return (
    <pre className="max-h-60 overflow-auto rounded-lg border border-line bg-canvas p-2 font-mono text-[0.7rem] leading-5">
      {JSON.stringify(value, null, 2)}
    </pre>
  );
}

/**
 * Accessible, direction-aware toggle. The knob uses logical RTL overrides so
 * "on" always sits at the inline end of the track in both English and Arabic.
 */

export function Meter({
  value,
  tone = "accent",
  label,
}: {
  value: number;
  tone?: "accent" | "warn" | "danger" | "success" | "info";
  label?: string;
}) {
  const color =
    tone === "warn"
      ? "var(--warn)"
      : tone === "danger"
        ? "var(--danger)"
        : tone === "success"
          ? "var(--success)"
          : tone === "info"
            ? "var(--info)"
            : "var(--accent)";
  return (
    <div
      className="meter"
      role="progressbar"
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={Math.round(value)}
      aria-label={label}
      style={
        {
          "--meter-value": `${Math.max(0, Math.min(100, value))}%`,
          "--meter-color": color,
        } as CSSProperties
      }
    >
      <div className="meter-fill" />
    </div>
  );
}

export function ScoreMeter({ score }: { score: number }) {
  const tone = scoreTone(score);
  return (
    <Meter
      value={score}
      tone={tone === "critical" || tone === "high" ? "danger" : tone === "medium" ? "warn" : "info"}
      label={`Risk score ${score}`}
    />
  );
}
