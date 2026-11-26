import { Card, EmptyState, Pagination } from "../../components/ui";
import { useI18n } from "../../i18n";
import type { HealthView } from "../../lib/types";

export function CheckpointTable({
  checkpoints,
  page,
}: {
  checkpoints: HealthView["checkpoints"];
  page: {
    limit: number;
    offset: number;
    setOffset: (offset: number) => void;
    changeLimit: (limit: number) => void;
  };
}) {
  const { t } = useI18n();
  const pageCheckpoints = checkpoints.slice(page.offset, page.offset + page.limit);
  return (
    <Card title={t("health.checkpoint")} padded={false}>
      <div className="overflow-x-auto">
        <table className="data-table">
          <thead>
            <tr>
              <th>{t("health.source")}</th>
              <th>{t("health.checkpoint")}</th>
              <th>{t("health.gaps")}</th>
              <th>{t("health.gapDetail")}</th>
            </tr>
          </thead>
          <tbody>
            {pageCheckpoints.map((checkpoint) => (
              <tr key={checkpoint.source}>
                <td className="font-mono text-[0.7rem] text-ink">{checkpoint.source}</td>
                <td className="font-mono text-[0.7rem] text-muted">
                  {checkpoint.checkpoint ?? "—"}
                </td>
                <td className="numeric text-xs">{checkpoint.gapCount}</td>
                <td className="max-w-96 text-[0.7rem] text-muted">
                  {checkpoint.lastGapDetail ?? "—"}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      {!checkpoints.length ? <EmptyState title={t("common.noData")} /> : null}
      {checkpoints.length ? (
        <Pagination
          total={checkpoints.length}
          limit={page.limit}
          offset={page.offset}
          onChange={page.setOffset}
          onPageSizeChange={page.changeLimit}
        />
      ) : null}
    </Card>
  );
}
