import type { ReactNode } from "react";

import { ChevronRightIcon } from "../../../components/icons";
import { Badge } from "../../../components/ui";

export function Phrase({ children }: { children: ReactNode }) {
  return (
    <code className="mt-2 block rounded-lg border border-line bg-canvas px-3 py-2 font-mono text-[0.68rem] leading-5 text-ink">
      {children}
    </code>
  );
}

export function GuideItem({
  icon,
  title,
  summary,
  status,
  tone,
  children,
}: {
  icon: ReactNode;
  title: string;
  summary: string;
  status: string;
  tone: "success" | "warn" | "danger" | "neutral";
  children: ReactNode;
}) {
  return (
    <details className="group rounded-2xl border border-line bg-surface shadow-panel">
      <summary className="flex cursor-pointer list-none items-center gap-3 px-4 py-3.5 [&::-webkit-details-marker]:hidden">
        <span className="flex size-9 shrink-0 items-center justify-center rounded-xl border border-line bg-canvas text-accent">
          {icon}
        </span>
        <span className="min-w-0 flex-1">
          <span className="block text-sm font-semibold text-ink">{title}</span>
          <span className="mt-0.5 block text-[0.7rem] leading-5 text-muted">{summary}</span>
        </span>
        <Badge tone={tone}>{status}</Badge>
        <ChevronRightIcon
          size={15}
          className="shrink-0 text-muted transition-transform group-open:rotate-90 rtl:rotate-180 rtl:group-open:rotate-90"
        />
      </summary>
      <div className="space-y-2 border-t border-line/70 px-4 py-4 text-[0.76rem] leading-6 text-muted">
        {children}
      </div>
    </details>
  );
}

export function StatusTile({
  label,
  value,
  tone,
}: {
  label: string;
  value: string;
  tone: "success" | "warn" | "danger" | "neutral";
}) {
  return (
    <div className="rounded-xl border border-line bg-canvas/40 px-3 py-2.5">
      <p className="text-[0.62rem] font-semibold uppercase tracking-wide text-muted">{label}</p>
      <div className="mt-1">
        <Badge tone={tone}>{value}</Badge>
      </div>
    </div>
  );
}
