import { useState } from "react";

import { useBootstrap } from "../../../components/Bootstrap";
import { DatabaseIcon, DownloadIcon, LockIcon, RefreshIcon } from "../../../components/icons";
import { useToast } from "../../../components/Toast";
import { Badge, Button, Card, DefinitionList, Field, Modal, Note } from "../../../components/ui";
import { useI18n } from "../../../i18n";
import { call, errorMessage } from "../../../lib/api";
import { formatBytes, formatDateTime } from "../../../lib/format";
import { usePoll } from "../../../lib/hooks";
import { navigate } from "../../../lib/router";
import type { BackupEntry, BackupResult, DiagnosticResult } from "../../../lib/types";

const RESTORE_PHRASE = "RESTORE LOCAL BACKUP";

export function DataTab() {
  const { t, lang } = useI18n();
  const { notify } = useToast();
  const { bootstrap } = useBootstrap();
  const backups = usePoll<BackupEntry[]>("list_backups", undefined, 30_000);
  const [backup, setBackup] = useState<BackupResult | null>(null);
  const [diagnostic, setDiagnostic] = useState<DiagnosticResult | null>(null);
  const [backingUp, setBackingUp] = useState(false);
  const [diagnosing, setDiagnosing] = useState(false);
  const [restoreTarget, setRestoreTarget] = useState<BackupEntry | null>(null);
  const [restorePhrase, setRestorePhrase] = useState("");
  const [restoring, setRestoring] = useState(false);

  const runBackup = async () => {
    setBackingUp(true);
    try {
      const result = await call<BackupResult>("backup_database");
      setBackup(result);
      notify(t("settings.backupDone", { path: result.path }), "success");
      backups.refresh();
    } catch (error) {
      notify(errorMessage(error), "error");
    } finally {
      setBackingUp(false);
    }
  };

  const runDiagnostics = async () => {
    setDiagnosing(true);
    try {
      const result = await call<DiagnosticResult>("export_diagnostics");
      setDiagnostic(result);
      notify(t("settings.diagnosticsDone", { path: result.path }), "success");
    } catch (error) {
      notify(errorMessage(error), "error");
    } finally {
      setDiagnosing(false);
    }
  };

  const restore = async () => {
    if (!restoreTarget) {
      return;
    }
    if (restorePhrase.trim() !== RESTORE_PHRASE) {
      notify(t("errors.validation"), "error");
      return;
    }
    setRestoring(true);
    try {
      await call("restore_backup", {
        backupFile: restoreTarget.name,
        confirmation: restorePhrase.trim(),
      });
      notify(t("settings.restoreStarted"), "info");
    } catch (error) {
      notify(errorMessage(error), "error");
      setRestoring(false);
    }
  };

  return (
    <div className="space-y-4">
      <div className="grid gap-4 xl:grid-cols-12">
        <Card
          className="xl:col-span-7"
          title={t("settings.dataPrivacy")}
          subtitle={t("settings.dataPrivacyHint")}
        >
          <DefinitionList
            items={[
              [t("settings.dataDir"), bootstrap.dataDir],
              [t("settings.database"), bootstrap.databasePath],
              [t("settings.reportsDir"), bootstrap.reportsDir],
              [t("settings.exportsDir"), bootstrap.exportsDir],
              [t("settings.logsDir"), bootstrap.logsDir],
            ]}
          />
          <div className="mt-4 flex flex-wrap items-center gap-2">
            <Button
              size="sm"
              variant="secondary"
              loading={backingUp}
              icon={<DatabaseIcon size={14} />}
              onClick={runBackup}
            >
              {t("settings.backup")}
            </Button>
            <Button
              size="sm"
              variant="secondary"
              loading={diagnosing}
              icon={<DownloadIcon size={14} />}
              onClick={runDiagnostics}
            >
              {t("settings.diagnostics")}
            </Button>
            {backup ? (
              <Badge tone="success">
                {t("reports.size")}: {formatBytes(backup.sizeBytes)}
              </Badge>
            ) : null}
            {diagnostic ? (
              <Badge tone="info">
                {t("reports.size")}: {formatBytes(diagnostic.sizeBytes)}
              </Badge>
            ) : null}
          </div>
          <p className="mt-3 text-[0.7rem] leading-5 text-muted">{t("settings.backupHint")}</p>
          <p className="mt-2 text-[0.7rem] leading-5 text-muted">{t("settings.diagnosticsHint")}</p>
        </Card>

        <div className="space-y-4 xl:col-span-5">
          <Card title={t("settings.privacyShort")}>
            <Note tone="info" icon={<LockIcon size={16} />}>
              {t("settings.privacyShortHint")}
            </Note>
            <Button
              className="mt-3"
              size="sm"
              variant="secondary"
              onClick={() => navigate("about", "privacy")}
            >
              {t("about.openPrivacy")}
            </Button>
          </Card>
          <Card title={t("settings.retention")} subtitle={t("settings.retentionHint")}>
            <p className="text-[0.72rem] leading-6 text-muted">{t("settings.retentionDetail")}</p>
          </Card>
        </div>
      </div>

      <Card
        title={t("settings.backupsTitle")}
        subtitle={t("settings.backupsHint")}
        actions={
          <Button
            size="sm"
            variant="ghost"
            icon={<RefreshIcon size={14} />}
            onClick={backups.refresh}
          >
            {t("common.refresh")}
          </Button>
        }
      >
        {backups.data?.length ? (
          <ul className="space-y-2">
            {backups.data.map((entry) => (
              <li
                key={entry.path}
                className="flex flex-wrap items-center gap-3 rounded-xl border border-line bg-canvas/40 px-3 py-2.5"
              >
                <DatabaseIcon size={15} className="shrink-0 text-muted" />
                <div className="min-w-0 flex-1">
                  <p className="truncate font-mono text-[0.7rem] text-ink">{entry.name}</p>
                  <p className="mt-0.5 text-[0.65rem] text-muted">
                    {formatDateTime(entry.modifiedAt, lang)} · {formatBytes(entry.sizeBytes)}
                  </p>
                </div>
                <Button
                  size="sm"
                  variant="secondary"
                  onClick={() => {
                    setRestorePhrase("");
                    setRestoreTarget(entry);
                  }}
                >
                  {t("settings.restore")}
                </Button>
              </li>
            ))}
          </ul>
        ) : (
          <p className="text-[0.7rem] text-muted">{t("settings.noBackups")}</p>
        )}
        <p className="mt-3 text-[0.7rem] leading-5 text-muted">{t("settings.restoreNote")}</p>
      </Card>

      <Modal
        open={Boolean(restoreTarget)}
        onClose={() => setRestoreTarget(null)}
        title={t("settings.restoreTitle")}
        footer={
          <div className="flex items-center justify-end gap-2">
            <Button variant="secondary" onClick={() => setRestoreTarget(null)}>
              {t("common.close")}
            </Button>
            <Button
              variant="danger"
              loading={restoring}
              disabled={restorePhrase.trim() !== RESTORE_PHRASE}
              onClick={restore}
            >
              {t("settings.restoreConfirm")}
            </Button>
          </div>
        }
      >
        {restoreTarget ? (
          <div className="space-y-3">
            <p className="font-mono text-xs text-ink">{restoreTarget.name}</p>
            <Note tone="warn">{t("settings.restoreWarning")}</Note>
            <p className="text-xs leading-5 text-muted">{t("settings.restorePhraseHint")}</p>
            <p className="rounded-lg border border-line bg-canvas px-3 py-2 font-mono text-xs text-ink">
              {RESTORE_PHRASE}
            </p>
            <Field label={t("settings.restorePhrase")}>
              <input
                value={restorePhrase}
                onChange={(event) => setRestorePhrase(event.target.value)}
                autoComplete="off"
                className="h-9.5 w-full rounded-lg border border-line bg-raised px-3 font-mono text-xs text-ink focus:border-accent/50 focus:outline-none focus:ring-2 focus:ring-accent/20"
              />
            </Field>
          </div>
        ) : null}
      </Modal>
    </div>
  );
}
