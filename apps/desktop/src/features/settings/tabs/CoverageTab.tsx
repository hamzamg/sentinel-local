import { useState } from "react";

import { useBootstrap } from "../../../components/Bootstrap";
import { AlertTriangleIcon, LockIcon } from "../../../components/icons";
import { useToast } from "../../../components/Toast";
import { Button, Card, ErrorState, Field, Modal, Note } from "../../../components/ui";
import { useI18n } from "../../../i18n";
import { call, errorMessage } from "../../../lib/api";
import { formatDateTime } from "../../../lib/format";
import { usePoll } from "../../../lib/hooks";
import type {
  CoverageAction,
  CoverageActionHistory,
  CoverageStatus,
  HealthView,
} from "../../../lib/types";
import { useRestartAsAdmin } from "../useRestartAsAdmin";
import { CoverageAdminBanner } from "./coverageAdminBanner";
import { CoverageHistory } from "./coverageHistory";
import { CoverageReadRow, CoverageToggleRow } from "./coverageRows";

export function CoverageTab() {
  const { t, lang } = useI18n();
  const { notify } = useToast();
  const { bootstrap } = useBootstrap();
  const { restart, restarting } = useRestartAsAdmin();
  const health = usePoll<HealthView>("get_health", undefined, 20_000);
  const coverage = usePoll<CoverageAction[]>("list_coverage_actions", undefined, 30_000);
  const status = usePoll<CoverageStatus[]>("get_coverage_status", undefined, 20_000);
  const history = usePoll<CoverageActionHistory[]>(
    "list_coverage_history",
    { limitCount: 20 },
    30_000,
  );
  const [pending, setPending] = useState<{
    action: string;
    enabled: boolean;
    label: string;
    phrase: string;
  } | null>(null);
  const [phrase, setPhrase] = useState("");
  const [busy, setBusy] = useState(false);

  const coverageMap = new Map((coverage.data ?? []).map((entry) => [entry.action, entry]));
  const statusMap = new Map((status.data ?? []).map((entry) => [entry.action, entry]));
  const coverageRecord = (action: string) => coverageMap.get(action);
  const coverageStatus = (action: string) => statusMap.get(action);
  const sysmonSource = health.data?.sources.find((source) => source.source.includes("Sysmon"));
  const securitySource = health.data?.sources.find((source) => source.source.includes("Security"));
  const taskSchedulerSource = health.data?.sources.find((source) =>
    source.source.includes("TaskScheduler"),
  );
  const taskSchedulerEnabled =
    coverageStatus("task_scheduler")?.enabled ?? taskSchedulerSource?.state === "healthy";
  const checked = (action: string) =>
    coverageStatus(action)?.enabled ?? coverageRecord(action)?.enabled ?? false;

  const phraseFor = (action: string, enabled: boolean) => {
    const phrases: Record<string, [string, string]> = {
      task_scheduler: ["APPROVE TASK SCHEDULER CHANNEL", "ROLLBACK TASK SCHEDULER CHANNEL"],
      audit_logon: ["APPROVE AUDIT LOGON", "ROLLBACK AUDIT LOGON"],
      audit_policy_change: ["APPROVE AUDIT POLICY CHANGE", "ROLLBACK AUDIT POLICY CHANGE"],
      audit_privilege_use: ["APPROVE AUDIT PRIVILEGE USE", "ROLLBACK AUDIT PRIVILEGE USE"],
    };
    return phrases[action]?.[enabled ? 0 : 1] ?? "";
  };

  const testNotification = async () => {
    try {
      const alertId = await call<number>("send_test_notification");
      notify(
        alertId
          ? t("settings.coverage.testNotificationSent", { id: alertId })
          : t("settings.coverage.testNotificationNoAlert"),
        "info",
      );
    } catch (error) {
      notify(errorMessage(error), "error");
    }
  };

  const request = (action: string, enabled: boolean, label: string) => {
    setPhrase("");
    setPending({ action, enabled, label, phrase: phraseFor(action, enabled) });
  };

  const apply = async () => {
    if (!pending) {
      return;
    }
    if (phrase.trim() !== pending.phrase) {
      notify(t("errors.validation"), "error");
      return;
    }
    setBusy(true);
    try {
      await call<CoverageAction>("apply_coverage_action", {
        action: pending.action,
        enabled: pending.enabled,
        confirmation: phrase.trim(),
      });
      notify(t("settings.coverage.appliedToast"), "success");
      setPending(null);
      coverage.refresh();
      status.refresh();
      history.refresh();
      health.refresh();
    } catch (error) {
      notify(errorMessage(error), "error");
    } finally {
      setBusy(false);
    }
  };

  const coverageLabel = (action: string) =>
    ({
      task_scheduler: t("settings.coverage.taskScheduler"),
      audit_logon: t("settings.coverage.auditLogon"),
      audit_policy_change: t("settings.coverage.auditPolicy"),
      audit_privilege_use: t("settings.coverage.auditPrivilege"),
    })[action] ?? action;

  const auditStatus = (action: string) => {
    const live = coverageStatus(action);
    if (live?.enabled !== null && live?.enabled !== undefined) {
      return `${live.enabled ? t("settings.coverage.enabled") : t("settings.coverage.disabled")} · ${t("settings.coverage.live")}`;
    }
    const record = coverageRecord(action);
    return record
      ? `${t("settings.coverage.applied")} · ${formatDateTime(record.appliedAt, lang)}`
      : t("settings.coverage.notApplied");
  };

  return (
    <div className="space-y-4">
      <Card title={t("settings.coverage")} subtitle={t("settings.coverageHint")}>
        <div className="space-y-3">
          <CoverageAdminBanner
            isAdmin={bootstrap.isAdmin}
            restarting={restarting}
            onRestart={restart}
          />

          {health.error ? (
            <ErrorState message={errorMessage(health.error)} onRetry={health.refresh} />
          ) : (
            <div className="grid gap-2 lg:grid-cols-2">
              <CoverageReadRow
                label={t("settings.coverage.sysmon")}
                state={sysmonSource?.state}
                readableLabel={t("settings.coverage.readable")}
                unauthorizedLabel={t("settings.coverage.unauthorized")}
              />
              <CoverageReadRow
                label={t("settings.coverage.security")}
                state={securitySource?.state}
                readableLabel={t("settings.coverage.readable")}
                unauthorizedLabel={t("settings.coverage.unauthorized")}
              />
            </div>
          )}

          <div className="grid gap-2 lg:grid-cols-2">
            <CoverageToggleRow
              label={t("settings.coverage.taskScheduler")}
              hint={t("settings.coverage.taskSchedulerNote")}
              checked={taskSchedulerEnabled}
              disabled={!bootstrap.isAdmin || busy}
              status={
                coverageStatus("task_scheduler")?.enabled !== null &&
                coverageStatus("task_scheduler")?.enabled !== undefined
                  ? `${taskSchedulerEnabled ? t("settings.coverage.enabled") : t("settings.coverage.disabled")} · ${t("settings.coverage.live")}`
                  : taskSchedulerSource?.state === "disabled"
                    ? t("settings.coverage.disabled")
                    : (taskSchedulerSource?.state ?? t("settings.coverage.notApplied"))
              }
              onChange={(enabled) =>
                request("task_scheduler", enabled, t("settings.coverage.taskScheduler"))
              }
            />
            <div className="rounded-xl border border-line bg-canvas/40 px-3 py-2.5">
              <p className="text-xs font-medium text-ink">{t("settings.coverage.auditNote")}</p>
              <p className="mt-0.5 text-[0.68rem] leading-5 text-muted">
                {t("settings.coverage.auditNoteHint")}
              </p>
            </div>
          </div>

          <div className="space-y-2 border-t border-line pt-3">
            <p className="text-[0.7rem] font-semibold uppercase tracking-[0.12em] text-muted">
              {t("settings.coverage.auditPolicies")}
            </p>
            <CoverageToggleRow
              label={t("settings.coverage.auditLogon")}
              checked={checked("audit_logon")}
              disabled={!bootstrap.isAdmin || busy}
              status={auditStatus("audit_logon")}
              onChange={(enabled) =>
                request("audit_logon", enabled, t("settings.coverage.auditLogon"))
              }
            />
            <CoverageToggleRow
              label={t("settings.coverage.auditPolicy")}
              checked={checked("audit_policy_change")}
              disabled={!bootstrap.isAdmin || busy}
              status={auditStatus("audit_policy_change")}
              onChange={(enabled) =>
                request("audit_policy_change", enabled, t("settings.coverage.auditPolicy"))
              }
            />
            <CoverageToggleRow
              label={t("settings.coverage.auditPrivilege")}
              checked={checked("audit_privilege_use")}
              disabled={!bootstrap.isAdmin || busy}
              status={auditStatus("audit_privilege_use")}
              onChange={(enabled) =>
                request("audit_privilege_use", enabled, t("settings.coverage.auditPrivilege"))
              }
            />
          </div>

          {!bootstrap.isAdmin ? (
            <Note tone="warn" icon={<LockIcon size={16} />}>
              {t("settings.coverage.requiresAdmin")}
            </Note>
          ) : null}
          <Note tone="info" icon={<AlertTriangleIcon size={16} />}>
            {t("settings.coverage.backupNote")}
          </Note>
          <div className="flex flex-wrap items-center gap-2">
            <Button size="sm" variant="secondary" onClick={testNotification}>
              {t("settings.coverage.testNotification")}
            </Button>
            <span className="text-[0.65rem] leading-5 text-muted">
              {t("settings.coverage.testNotificationHint")}
            </span>
          </div>
        </div>
      </Card>

      <CoverageHistory entries={history.data ?? []} label={coverageLabel} />

      <Modal
        open={Boolean(pending)}
        onClose={() => setPending(null)}
        title={t("settings.coverage.confirmTitle")}
        footer={
          <div className="flex items-center justify-end gap-2">
            <Button variant="secondary" onClick={() => setPending(null)}>
              {t("common.close")}
            </Button>
            <Button
              variant="primary"
              loading={busy}
              disabled={phrase.trim() !== (pending?.phrase ?? "")}
              onClick={apply}
            >
              {t("settings.coverage.confirm")}
            </Button>
          </div>
        }
      >
        {pending ? (
          <div className="space-y-3">
            <p className="text-sm font-medium text-ink">{pending.label}</p>
            <Note tone="warn">{t("settings.coverage.confirmHint")}</Note>
            <p className="rounded-lg border border-line bg-canvas px-3 py-2 font-mono text-xs text-ink">
              {pending.phrase}
            </p>
            <Field label={t("settings.coverage.phrase")}>
              <input
                value={phrase}
                onChange={(event) => setPhrase(event.target.value)}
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
