import { lazy, Suspense, useState } from "react";
import { DownloadIcon, EyeIcon, FileTextIcon } from "../../components/icons";
import { useToast } from "../../components/Toast";
import {
  Button,
  Card,
  EmptyState,
  ErrorState,
  LoadingBlock,
  Modal,
  Note,
  PageHeader,
  Pagination,
} from "../../components/ui";
import { useI18n } from "../../i18n";
import { call, errorMessage } from "../../lib/api";
import { formatBytes, formatDateTime } from "../../lib/format";
import { usePagedState, usePoll } from "../../lib/hooks";
import type { ReportContent, ReportEntry } from "../../lib/types";

const ReportPreview = lazy(() =>
  import("./ReportPreview").then((module) => ({ default: module.ReportPreview })),
);

export function ReportsPage() {
  const { t, lang } = useI18n();
  const { notify } = useToast();
  const reports = usePoll<ReportEntry[]>("list_reports", undefined, 30_000);
  const { limit, offset, setOffset, changeLimit } = usePagedState();
  const [busy, setBusy] = useState<string | null>(null);
  const [preview, setPreview] = useState<ReportContent | null>(null);

  const generate = async (kind: "daily" | "weekly") => {
    setBusy(kind);
    try {
      const entry = await call<ReportEntry>("generate_report", { kind });
      notify(`${t("reports.generatedAt")}: ${entry.period}`, "success");
      reports.refresh();
    } catch (error) {
      notify(errorMessage(error), "error");
    } finally {
      setBusy(null);
    }
  };

  const openPreview = async (entry: ReportEntry) => {
    setBusy(entry.path);
    try {
      const content = await call<ReportContent>("read_report", { path: entry.path });
      setPreview(content);
    } catch (error) {
      notify(errorMessage(error), "error");
    } finally {
      setBusy(null);
    }
  };

  const items = reports.data ?? [];
  const pageItems = items.slice(offset, offset + limit);

  return (
    <div className="space-y-5">
      <PageHeader
        eyebrow={t("nav.evidence")}
        title={t("reports.title")}
        description={t("reports.subtitle")}
        actions={
          <>
            <Button
              variant="secondary"
              loading={busy === "daily"}
              icon={<FileTextIcon size={15} />}
              onClick={() => generate("daily")}
            >
              {t("reports.generateDaily")}
            </Button>
            <Button
              variant="primary"
              loading={busy === "weekly"}
              icon={<FileTextIcon size={15} />}
              onClick={() => generate("weekly")}
            >
              {t("reports.generateWeekly")}
            </Button>
          </>
        }
      />

      <Note tone="info" icon={<FileTextIcon size={16} />}>
        {t("reports.localNote")}
      </Note>

      {reports.error ? (
        <ErrorState message={errorMessage(reports.error)} onRetry={reports.refresh} />
      ) : null}

      <Card padded={false}>
        <div className="overflow-x-auto">
          <table className="data-table">
            <thead>
              <tr>
                <th>{t("reports.report")}</th>
                <th>{t("reports.period")}</th>
                <th>{t("reports.generatedAt")}</th>
                <th>{t("reports.size")}</th>
                <th />
              </tr>
            </thead>
            <tbody>
              {pageItems.map((entry) => (
                <tr key={entry.path}>
                  <td>
                    <div className="flex items-center gap-2">
                      <BadgeReport kind={entry.kind} />
                      <span className="text-sm font-medium text-ink">{entry.title}</span>
                    </div>
                  </td>
                  <td className="font-mono text-xs text-muted">{entry.period}</td>
                  <td className="whitespace-nowrap text-[0.7rem] text-muted">
                    {formatDateTime(entry.generatedAt, lang)}
                  </td>
                  <td className="numeric text-xs text-muted">{formatBytes(entry.sizeBytes)}</td>
                  <td className="text-end">
                    <Button
                      size="sm"
                      variant="secondary"
                      loading={busy === entry.path}
                      icon={<EyeIcon size={14} />}
                      onClick={() => openPreview(entry)}
                    >
                      {t("reports.preview")}
                    </Button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
        {!items.length && !reports.loading ? (
          <EmptyState title={t("reports.empty")} icon={<FileTextIcon size={20} />} />
        ) : null}
        {reports.loading && !reports.data ? (
          <div className="p-4">
            <LoadingBlock rows={5} />
          </div>
        ) : null}
        <Pagination
          total={items.length}
          limit={limit}
          offset={offset}
          onChange={setOffset}
          onPageSizeChange={changeLimit}
        />
      </Card>

      <Modal
        open={Boolean(preview)}
        onClose={() => setPreview(null)}
        title={t("reports.previewTitle")}
        wide
        footer={
          <div className="flex items-center justify-between gap-3">
            <span className="font-mono text-[0.65rem] text-muted">{preview?.path}</span>
            <Button variant="secondary" onClick={() => setPreview(null)}>
              {t("common.close")}
            </Button>
          </div>
        }
      >
        <Suspense fallback={<LoadingBlock rows={6} />}>
          <ReportPreview content={preview?.content ?? ""} />
        </Suspense>
      </Modal>
    </div>
  );
}

function BadgeReport({ kind }: { kind: string }) {
  return (
    <span className="inline-flex items-center gap-1 rounded-full border border-line bg-canvas px-2 py-0.5 text-[0.65rem] font-semibold uppercase tracking-wide text-muted">
      <DownloadIcon size={12} />
      {kind}
    </span>
  );
}
