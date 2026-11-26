import { FileTextIcon } from "../../components/icons";
import { Badge, Card, EmptyState, KeyValue } from "../../components/ui";
import { useI18n } from "../../i18n";
import { formatDateTime } from "../../lib/format";
import type { Alert } from "../../lib/types";

export function AlertEvidenceTimeline({ items }: { items: Alert["evidence"] }) {
  const { t, lang } = useI18n();

  return (
    <Card title={t("alerts.evidenceTimeline")} subtitle={t("alerts.redactionNote")} padded={false}>
      {items.length ? (
        <ol className="relative space-y-0 px-4 py-2">
          {items.map((evidence, index) => (
            <li key={evidence.evidenceKey} className="relative flex gap-3 py-3">
              <div className="flex w-5 shrink-0 flex-col items-center">
                <span
                  className="mt-1 size-2 rounded-full border-2 border-accent bg-surface"
                  aria-hidden="true"
                />
                {index < items.length - 1 ? (
                  <span className="mt-1 w-px flex-1 bg-line" aria-hidden="true" />
                ) : null}
              </div>
              <div className="min-w-0 flex-1">
                <div className="flex flex-wrap items-center gap-2">
                  <Badge tone="neutral">{evidence.kind.replaceAll("_", " ")}</Badge>
                  <span className="text-[0.68rem] text-muted">
                    {formatDateTime(evidence.observedAt, lang)}
                  </span>
                </div>
                <p dir="auto" className="mt-1 text-sm text-ink">
                  {evidence.summary}
                </p>
                <details className="mt-1.5">
                  <summary className="cursor-pointer text-[0.68rem] text-accent">
                    {t("common.details")}
                  </summary>
                  <div className="mt-1.5">
                    <KeyValue value={evidence.details} />
                  </div>
                </details>
              </div>
            </li>
          ))}
        </ol>
      ) : (
        <EmptyState title={t("alerts.noEvidence")} icon={<FileTextIcon size={20} />} />
      )}
    </Card>
  );
}
