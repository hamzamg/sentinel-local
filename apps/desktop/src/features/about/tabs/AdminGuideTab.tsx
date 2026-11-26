import { useBootstrap } from "../../../components/Bootstrap";
import { AlertTriangleIcon, KeyIcon, LockIcon, ShieldIcon } from "../../../components/icons";
import { Badge, Button, Card, Note } from "../../../components/ui";
import { useI18n } from "../../../i18n";
import { usePoll } from "../../../lib/hooks";
import { navigate } from "../../../lib/router";
import type { CoverageAction, HealthView } from "../../../lib/types";
import { useRestartAsAdmin } from "../../settings/useRestartAsAdmin";
import { GuideItem, Phrase, StatusTile } from "./adminGuideParts";

export function AdminGuideTab() {
  const { t } = useI18n();
  const { bootstrap } = useBootstrap();
  const { restart, restarting } = useRestartAsAdmin();
  const health = usePoll<HealthView>("get_health", undefined, 20_000);
  const coverage = usePoll<CoverageAction[]>("list_coverage_actions", undefined, 30_000);

  const source = (needle: string) =>
    health.data?.sources.find((entry) => entry.source.includes(needle));
  const sysmon = source("Sysmon");
  const security = source("Security");
  const taskScheduler = source("TaskScheduler");
  const auditActive = (coverage.data ?? []).filter(
    (entry) => entry.enabled && entry.action.startsWith("audit_"),
  ).length;

  const securityTone =
    security?.state === "healthy"
      ? "success"
      : security?.state === "unauthorized"
        ? "warn"
        : "neutral";
  const sysmonTone =
    sysmon?.state === "healthy" ? "success" : bootstrap.sysmonPresent ? "warn" : "neutral";
  const taskTone =
    taskScheduler?.state === "healthy"
      ? "success"
      : taskScheduler?.state === "disabled"
        ? "warn"
        : "neutral";

  return (
    <div className="space-y-4">
      <Card title={t("about.adminTitle")} subtitle={t("about.adminIntro")}>
        <div className="flex flex-wrap items-center justify-between gap-3 rounded-2xl border border-accent/20 bg-accent-soft/30 px-4 py-4">
          <div className="flex min-w-0 items-start gap-3">
            <div className="flex size-10 shrink-0 items-center justify-center rounded-xl border border-accent/20 bg-surface text-accent">
              <ShieldIcon size={20} />
            </div>
            <div>
              <p className="text-sm font-semibold text-ink">{t("about.adminRestartTitle")}</p>
              <p className="mt-0.5 max-w-2xl text-[0.7rem] leading-5 text-muted">
                {t("about.adminRestartSummary")}
              </p>
            </div>
          </div>
          <div className="flex flex-wrap items-center gap-2">
            <Badge tone={bootstrap.isAdmin ? "success" : "warn"}>
              {bootstrap.isAdmin ? t("settings.coverage.adminOn") : t("settings.coverage.adminOff")}
            </Badge>
            <Button
              size="sm"
              variant={bootstrap.isAdmin ? "secondary" : "primary"}
              loading={restarting}
              disabled={bootstrap.isAdmin}
              onClick={restart}
            >
              {bootstrap.isAdmin
                ? t("settings.coverage.alreadyAdmin")
                : t("settings.coverage.restartAdmin")}
            </Button>
          </div>
        </div>

        <div className="mt-4 grid gap-2 sm:grid-cols-2 xl:grid-cols-4">
          <StatusTile
            label={t("settings.coverage.security")}
            value={
              security?.state === "healthy"
                ? t("settings.coverage.readable")
                : t("settings.coverage.unauthorized")
            }
            tone={securityTone}
          />
          <StatusTile
            label={t("settings.coverage.sysmon")}
            value={
              sysmon?.state === "healthy"
                ? t("settings.coverage.readable")
                : bootstrap.sysmonPresent
                  ? t("about.admin.needsElevation")
                  : t("settings.absent")
            }
            tone={sysmonTone}
          />
          <StatusTile
            label={t("settings.coverage.taskScheduler")}
            value={
              taskScheduler?.state === "healthy"
                ? t("settings.coverage.enabled")
                : taskScheduler?.state === "disabled"
                  ? t("settings.coverage.disabled")
                  : t("settings.coverage.notApplied")
            }
            tone={taskTone}
          />
          <StatusTile
            label={t("settings.coverage.auditPolicies")}
            value={
              coverage.loading && !coverage.data
                ? t("common.loading")
                : auditActive
                  ? t("about.admin.auditActive", { count: auditActive })
                  : t("settings.coverage.notApplied")
            }
            tone={auditActive ? "success" : "neutral"}
          />
        </div>
      </Card>

      <div className="space-y-3">
        <GuideItem
          icon={<ShieldIcon size={17} />}
          title={t("about.admin.restartTitle")}
          summary={t("about.admin.restartSummary")}
          status={
            bootstrap.isAdmin ? t("settings.coverage.adminOn") : t("settings.coverage.adminOff")
          }
          tone={bootstrap.isAdmin ? "success" : "warn"}
        >
          <ol className="list-decimal space-y-1.5 ps-5">
            <li>{t("about.admin.restartStep1")}</li>
            <li>{t("about.admin.restartStep2")}</li>
            <li>{t("about.admin.restartStep3")}</li>
          </ol>
          <Note tone="info">{t("about.admin.restartNote")}</Note>
        </GuideItem>

        <GuideItem
          icon={<LockIcon size={17} />}
          title={t("about.admin.securityTitle")}
          summary={t("about.admin.securitySummary")}
          status={
            security?.state === "healthy"
              ? t("settings.coverage.readable")
              : t("about.admin.needsElevation")
          }
          tone={securityTone}
        >
          <p>{t("about.admin.securityBody")}</p>
          <ol className="list-decimal space-y-1.5 ps-5">
            <li>{t("about.admin.securityStep1")}</li>
            <li>{t("about.admin.securityStep2")}</li>
            <li>{t("about.admin.securityStep3")}</li>
          </ol>
          <Note tone="info">{t("about.admin.securityNote")}</Note>
        </GuideItem>

        <GuideItem
          icon={<KeyIcon size={17} />}
          title={t("about.admin.sysmonTitle")}
          summary={t("about.admin.sysmonSummary")}
          status={
            sysmon?.state === "healthy"
              ? t("settings.coverage.readable")
              : bootstrap.sysmonPresent
                ? t("about.admin.needsElevation")
                : t("settings.absent")
          }
          tone={sysmonTone}
        >
          <p>{t("about.admin.sysmonBody")}</p>
          <ol className="list-decimal space-y-1.5 ps-5">
            <li>{t("about.admin.sysmonStep1")}</li>
            <li>{t("about.admin.sysmonStep2")}</li>
            <li>{t("about.admin.sysmonStep3")}</li>
          </ol>
          <Note tone="warn">{t("about.admin.sysmonNote")}</Note>
        </GuideItem>

        <GuideItem
          icon={<KeyIcon size={17} />}
          title={t("about.admin.taskTitle")}
          summary={t("about.admin.taskSummary")}
          status={
            taskScheduler?.state === "healthy"
              ? t("settings.coverage.enabled")
              : taskScheduler?.state === "disabled"
                ? t("settings.coverage.disabled")
                : t("settings.coverage.notApplied")
          }
          tone={taskTone}
        >
          <p>{t("about.admin.taskBody")}</p>
          <ol className="list-decimal space-y-1.5 ps-5">
            <li>{t("about.admin.taskStep1")}</li>
            <li>{t("about.admin.taskStep2")}</li>
            <li>{t("about.admin.taskStep3")}</li>
          </ol>
          <Phrase>APPROVE TASK SCHEDULER CHANNEL</Phrase>
          <p className="text-[0.7rem]">
            {t("about.admin.rollbackHint")} <code>ROLLBACK TASK SCHEDULER CHANNEL</code>
          </p>
          <div className="flex flex-wrap gap-2 pt-1">
            <Button size="sm" variant="secondary" onClick={() => navigate("settings", "coverage")}>
              {t("about.openCoverage")}
            </Button>
          </div>
        </GuideItem>

        <GuideItem
          icon={<KeyIcon size={17} />}
          title={t("about.admin.auditTitle")}
          summary={t("about.admin.auditSummary")}
          status={
            auditActive
              ? t("about.admin.auditActive", { count: auditActive })
              : t("settings.coverage.notApplied")
          }
          tone={auditActive ? "success" : "neutral"}
        >
          <p>{t("about.admin.auditBody")}</p>
          <ol className="list-decimal space-y-1.5 ps-5">
            <li>{t("about.admin.auditStep1")}</li>
            <li>{t("about.admin.auditStep2")}</li>
            <li>{t("about.admin.auditStep3")}</li>
            <li>{t("about.admin.auditStep4")}</li>
          </ol>
          <div className="grid gap-2 sm:grid-cols-3">
            <div>
              <p className="text-[0.62rem] font-semibold uppercase tracking-wide text-muted">
                {t("settings.coverage.auditLogon")}
              </p>
              <Phrase>APPROVE AUDIT LOGON</Phrase>
            </div>
            <div>
              <p className="text-[0.62rem] font-semibold uppercase tracking-wide text-muted">
                {t("settings.coverage.auditPolicy")}
              </p>
              <Phrase>APPROVE AUDIT POLICY CHANGE</Phrase>
            </div>
            <div>
              <p className="text-[0.62rem] font-semibold uppercase tracking-wide text-muted">
                {t("settings.coverage.auditPrivilege")}
              </p>
              <Phrase>APPROVE AUDIT PRIVILEGE USE</Phrase>
            </div>
          </div>
          <p className="text-[0.7rem]">
            {t("about.admin.rollbackHint")} <code>ROLLBACK AUDIT ...</code>
          </p>
          <div className="flex flex-wrap gap-2 pt-1">
            <Button size="sm" variant="secondary" onClick={() => navigate("settings", "coverage")}>
              {t("about.openCoverage")}
            </Button>
          </div>
        </GuideItem>
      </div>

      <Note tone="danger" icon={<AlertTriangleIcon size={16} />}>
        {t("about.admin.safety")}
      </Note>
    </div>
  );
}
