import { Badge, Card } from "../../../components/ui";
import { useI18n } from "../../../i18n";
import { formatDateTime } from "../../../lib/format";
import type { CoverageActionHistory } from "../../../lib/types";

export function CoverageHistory({
  entries,
  label,
}: {
  entries: CoverageActionHistory[];
  label: (action: string) => string;
}) {
  const { t, lang } = useI18n();
  return (
    <Card title={t("settings.coverage.history")} subtitle={t("settings.coverage.historyHint")}>
      {entries.length ? (
        <ul className="space-y-2">
          {entries.map((entry) => (
            <li
              key={entry.id}
              className="rounded-xl border border-line bg-canvas/40 px-3 py-2.5 text-[0.7rem] leading-5"
            >
              <div className="flex flex-wrap items-center gap-2">
                <Badge tone={entry.enabled ? "success" : "neutral"}>
                  {entry.enabled ? t("settings.coverage.enabled") : t("settings.coverage.disabled")}
                </Badge>
                <span className="font-medium text-ink">{label(entry.action)}</span>
                <span className="ms-auto font-mono text-muted">
                  {formatDateTime(entry.appliedAt, lang)}
                </span>
              </div>
              {entry.beforeState || entry.afterState ? (
                <p className="mt-1 text-muted">
                  {entry.beforeState ?? "?"} → {entry.afterState ?? "?"}
                </p>
              ) : null}
              {entry.backupSha256 ? (
                <p className="mt-1 break-all font-mono text-[0.62rem] text-muted">
                  {t("settings.coverage.backupHash")}: {entry.backupSha256}
                </p>
              ) : null}
            </li>
          ))}
        </ul>
      ) : (
        <p className="text-[0.7rem] text-muted">{t("settings.coverage.noHistory")}</p>
      )}
    </Card>
  );
}
