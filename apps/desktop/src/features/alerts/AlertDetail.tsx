import { useState } from "react";
import {
  AlertTriangleIcon,
  ChevronLeftIcon,
  DownloadIcon,
  EyeIcon,
  ShieldIcon,
} from "../../components/icons";
import { useToast } from "../../components/Toast";
import {
  AlertStatusBadge,
  Badge,
  Button,
  Card,
  ErrorState,
  LoadingBlock,
  Modal,
  Note,
  PageHeader,
  SeverityBadge,
} from "../../components/ui";
import { ruleTitleKey, useI18n } from "../../i18n";
import { call, errorMessage } from "../../lib/api";
import { confidenceKey, formatDateTime } from "../../lib/format";
import { usePoll } from "../../lib/hooks";
import type { Alert, AlertStatus, ExportPreview } from "../../lib/types";
import { AlertEvidenceTimeline } from "./AlertEvidenceTimeline";
import { AlertInvestigationPanel } from "./AlertInvestigationPanel";

export function AlertDetail({ alertId, onBack }: { alertId: number; onBack: () => void }) {
  const { t, lang } = useI18n();
  const { notify } = useToast();
  const alert = usePoll<Alert>("get_alert", { alertId }, 0);
  const [note, setNote] = useState("");
  const [busy, setBusy] = useState<string | null>(null);
  const [preview, setPreview] = useState<ExportPreview | null>(null);

  const updateStatus = async (status: AlertStatus) => {
    setBusy(status);
    try {
      await call<Alert>("update_alert_status", {
        alertId,
        status,
        note: note.trim() || null,
      });
      notify(t("alerts.updated"), "success");
      setNote("");
      alert.refresh();
    } catch (error) {
      notify(errorMessage(error), "error");
    } finally {
      setBusy(null);
    }
  };

  const addNote = async () => {
    if (!note.trim()) {
      return;
    }
    setBusy("note");
    try {
      await call<Alert>("add_alert_note", { alertId, note: note.trim() });
      notify(t("alerts.noteAdded"), "success");
      setNote("");
      alert.refresh();
    } catch (error) {
      notify(errorMessage(error), "error");
    } finally {
      setBusy(null);
    }
  };

  const openPreview = async () => {
    setBusy("preview");
    try {
      const result = await call<ExportPreview>("preview_alert_export", { alertId });
      setPreview(result);
    } catch (error) {
      notify(errorMessage(error), "error");
    } finally {
      setBusy(null);
    }
  };

  const saveExport = async () => {
    setBusy("save");
    try {
      const path = await call<string>("save_alert_export", { alertId });
      notify(t("alerts.exportSaved", { path }), "success");
      setPreview(null);
    } catch (error) {
      notify(errorMessage(error), "error");
    } finally {
      setBusy(null);
    }
  };

  if (alert.loading && !alert.data) {
    return (
      <div>
        <Button variant="ghost" icon={<ChevronLeftIcon size={15} />} onClick={onBack}>
          {t("alerts.backToList")}
        </Button>
        <div className="mt-4">
          <LoadingBlock rows={8} />
        </div>
      </div>
    );
  }

  if (!alert.data) {
    return (
      <div>
        <Button variant="ghost" icon={<ChevronLeftIcon size={15} />} onClick={onBack}>
          {t("alerts.backToList")}
        </Button>
        <div className="mt-4">
          <ErrorState
            message={alert.error ? errorMessage(alert.error) : undefined}
            onRetry={alert.refresh}
          />
        </div>
      </div>
    );
  }

  const data = alert.data;
  const localizedRuleTitle = ruleTitleKey(data.ruleId);
  const title = localizedRuleTitle ? t(localizedRuleTitle) : data.title;

  return (
    <div className="space-y-5">
      <div>
        <Button variant="ghost" icon={<ChevronLeftIcon size={15} />} onClick={onBack}>
          {t("alerts.backToList")}
        </Button>
      </div>

      <PageHeader
        eyebrow={`${data.ruleId} · ${t("alerts.detailTitle")}`}
        title={title}
        description={data.summary}
        actions={
          <>
            <Button
              variant="secondary"
              loading={busy === "preview"}
              icon={<EyeIcon size={15} />}
              onClick={openPreview}
            >
              {t("alerts.exportEvidence")}
            </Button>
            <Button
              variant="secondary"
              icon={<ShieldIcon size={15} />}
              onClick={() => alert.refresh()}
            >
              {t("common.refresh")}
            </Button>
          </>
        }
      />

      <div className="flex flex-wrap items-center gap-2">
        <SeverityBadge severity={data.severity} showScore={data.score} />
        <Badge tone="neutral">{t(confidenceKey(data.confidence))}</Badge>
        <AlertStatusBadge status={data.status} />
        <Badge tone="neutral">
          {t("alerts.evidence")}: {data.evidenceCount}
        </Badge>
        {data.mitreAttack.map((technique) => (
          <Badge key={technique} tone="info">
            {technique}
          </Badge>
        ))}
      </div>

      <div className="grid gap-4 xl:grid-cols-12">
        <Card className="xl:col-span-8" title={t("alerts.whyFlagged")}>
          <p dir="auto" className="text-sm leading-6 text-ink">
            {data.whyFlagged}
          </p>
          <div className="mt-4 grid gap-3 md:grid-cols-2">
            <div className="rounded-xl border border-line bg-canvas/60 p-3">
              <p className="text-[0.68rem] font-semibold uppercase tracking-[0.1em] text-muted">
                {t("alerts.falsePositives")}
              </p>
              <p dir="auto" className="mt-1.5 text-xs leading-5 text-ink">
                {data.falsePositiveNotes}
              </p>
            </div>
            <div className="rounded-xl border border-line bg-canvas/60 p-3">
              <p className="text-[0.68rem] font-semibold uppercase tracking-[0.1em] text-muted">
                {t("alerts.investigationSteps")}
              </p>
              <ul className="mt-1.5 space-y-1.5">
                {data.investigationSteps.map((step) => (
                  <li key={step} className="flex gap-2 text-xs leading-5 text-ink">
                    <span
                      className="mt-1.5 size-1 shrink-0 rounded-full bg-accent"
                      aria-hidden="true"
                    />
                    <span dir="auto">{step}</span>
                  </li>
                ))}
              </ul>
            </div>
          </div>
          <div className="mt-4 grid gap-3 md:grid-cols-2">
            <div>
              <p className="text-[0.68rem] font-semibold uppercase tracking-[0.1em] text-muted">
                {t("alerts.firstSeen")}
              </p>
              <p className="mt-1 text-sm text-ink">{formatDateTime(data.firstSeen, lang)}</p>
            </div>
            <div>
              <p className="text-[0.68rem] font-semibold uppercase tracking-[0.1em] text-muted">
                {t("alerts.lastSeen")}
              </p>
              <p className="mt-1 text-sm text-ink">{formatDateTime(data.lastSeen, lang)}</p>
            </div>
          </div>
          {data.entityKey ? (
            <div className="mt-4">
              <p className="text-[0.68rem] font-semibold uppercase tracking-[0.1em] text-muted">
                {t("alerts.relatedEntity")}
              </p>
              <p className="mt-1 break-all font-mono text-[0.7rem] text-ink">{data.entityKey}</p>
            </div>
          ) : null}
        </Card>

        <AlertInvestigationPanel
          data={data}
          busy={busy}
          note={note}
          onNote={setNote}
          onStatus={updateStatus}
          onAddNote={addNote}
        />
      </div>

      <AlertEvidenceTimeline items={data.evidence} />

      <Note tone="neutral" icon={<AlertTriangleIcon size={16} />}>
        {t("app.disclaimer")} {t("alerts.redactionNote")}
      </Note>

      <Modal
        open={Boolean(preview)}
        onClose={() => setPreview(null)}
        title={t("alerts.exportPreviewTitle")}
        wide
        footer={
          <div className="flex flex-wrap items-center justify-between gap-3">
            <p className="max-w-xl text-[0.68rem] leading-5 text-muted">
              {t("alerts.exportWarning")}
            </p>
            <Button
              variant="primary"
              loading={busy === "save"}
              icon={<DownloadIcon size={15} />}
              onClick={saveExport}
            >
              {t("alerts.saveExport")}
            </Button>
          </div>
        }
      >
        <p className="mb-2 text-xs text-muted">{t("alerts.exportPreviewHint")}</p>
        <p className="mb-2 font-mono text-[0.7rem] text-ink">{preview?.filename}</p>
        <pre className="max-h-[55vh] overflow-auto rounded-xl border border-line bg-canvas p-3 font-mono text-[0.68rem] leading-5 text-ink">
          {preview?.content}
        </pre>
      </Modal>
    </div>
  );
}
