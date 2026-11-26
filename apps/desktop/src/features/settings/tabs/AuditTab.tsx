import { Card, EmptyState, LoadingBlock, Pagination } from "../../../components/ui";
import { useI18n } from "../../../i18n";
import { formatDateTime } from "../../../lib/format";
import { usePagedState, usePoll } from "../../../lib/hooks";
import type { AuditEntry } from "../../../lib/types";

export function AuditTab() {
  const { t, lang } = useI18n();
  const audit = usePoll<AuditEntry[]>("get_audit_log", undefined, 30_000);
  const { limit, offset, setOffset, changeLimit } = usePagedState(20);
  const entries = audit.data ?? [];
  const page = entries.slice(offset, offset + limit);

  return (
    <Card title={t("settings.auditLog")} subtitle={t("settings.auditHint")}>
      {audit.loading && !audit.data ? <LoadingBlock rows={6} /> : null}
      {entries.length ? (
        <>
          <ul className="space-y-2">
            {page.map((entry) => (
              <li
                key={`${entry.timestamp}-${entry.action}-${entry.detail}`}
                className="rounded-xl border border-line bg-canvas/40 px-3 py-2.5 text-[0.7rem] leading-5"
              >
                <div className="flex flex-wrap items-center gap-2">
                  <span className="font-mono text-muted">
                    {formatDateTime(entry.timestamp, lang)}
                  </span>
                  <span className="font-semibold text-ink">{entry.action}</span>
                </div>
                <p className="mt-0.5 text-muted">{entry.detail}</p>
              </li>
            ))}
          </ul>
          <div className="mt-3">
            <Pagination
              total={entries.length}
              limit={limit}
              offset={offset}
              onChange={setOffset}
              onPageSizeChange={changeLimit}
            />
          </div>
        </>
      ) : (
        <EmptyState title={t("settings.noAudit")} />
      )}
    </Card>
  );
}
