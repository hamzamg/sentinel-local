import { useBootstrap } from "../../../components/Bootstrap";
import { CheckCircleIcon, InfoIcon, ShieldIcon } from "../../../components/icons";
import { Badge, Button, Card, DefinitionList, Note } from "../../../components/ui";
import type { TranslationKey } from "../../../i18n";
import { useI18n } from "../../../i18n";
import { navigate } from "../../../lib/router";

export function AboutAppTab() {
  const { t } = useI18n();
  const { bootstrap } = useBootstrap();

  return (
    <div className="grid gap-4 xl:grid-cols-12">
      <div className="space-y-4 xl:col-span-7">
        <Card>
          <div className="flex flex-wrap items-start gap-4">
            <div className="flex size-14 shrink-0 items-center justify-center rounded-2xl border border-accent/20 bg-accent-soft/40 text-accent">
              <ShieldIcon size={28} />
            </div>
            <div className="min-w-0 flex-1">
              <p className="text-lg font-semibold tracking-tight text-ink">{t("app.name")}</p>
              <p className="mt-1 text-xs text-muted">
                {t("about.versionLine", {
                  version: bootstrap.appVersion,
                  os: bootstrap.osName ?? "Windows",
                })}
              </p>
              <p className="mt-3 max-w-2xl text-[0.78rem] leading-6 text-muted">
                {t("about.productBody")}
              </p>
            </div>
          </div>
          <div className="mt-5 flex flex-wrap gap-2 border-t border-line/70 pt-4">
            <Badge tone={bootstrap.isAdmin ? "warn" : "success"}>
              {bootstrap.isAdmin ? t("settings.coverage.adminOn") : t("settings.coverage.adminOff")}
            </Badge>
            <Badge tone={bootstrap.sysmonPresent ? "success" : "neutral"}>
              {t("app.sysmon")}:{" "}
              {bootstrap.sysmonPresent ? t("settings.present") : t("settings.absent")}
            </Badge>
            <Badge tone={bootstrap.securityLogReadable ? "success" : "danger"}>
              {t("settings.securityLog")}:{" "}
              {bootstrap.securityLogReadable ? t("settings.readable") : t("settings.notReadable")}
            </Badge>
          </div>
        </Card>

        <Card title={t("about.safety")} subtitle={t("about.safetyBody")}>
          <ul className="space-y-2.5">
            {(
              [
                "about.safetyItem1",
                "about.safetyItem2",
                "about.safetyItem3",
                "about.safetyItem4",
                "about.safetyItem5",
              ] as TranslationKey[]
            ).map((key) => (
              <li key={key} className="flex gap-2.5 text-[0.76rem] leading-6 text-muted">
                <CheckCircleIcon size={15} className="mt-1 shrink-0 text-success" />
                <span>{t(key)}</span>
              </li>
            ))}
          </ul>
        </Card>

        <Note tone="info" icon={<InfoIcon size={16} />}>
          {t("about.disclaimer")}
        </Note>
      </div>

      <div className="space-y-4 xl:col-span-5">
        <Card title={t("about.product")}>
          <p className="text-[0.76rem] leading-6 text-muted">{t("about.productIntro")}</p>
          <div className="mt-4 flex flex-wrap gap-2">
            <Button size="sm" variant="primary" onClick={() => navigate("settings", "coverage")}>
              {t("about.openCoverage")}
            </Button>
            <Button size="sm" variant="secondary" onClick={() => navigate("about", "admin")}>
              {t("about.openAdminGuide")}
            </Button>
          </div>
        </Card>

        <Card title={t("about.dataFolder")}>
          <DefinitionList
            items={[
              [t("settings.dataDir"), bootstrap.dataDir],
              [t("settings.database"), bootstrap.databasePath],
              [t("settings.logsDir"), bootstrap.logsDir],
            ]}
          />
        </Card>

        <Card title={t("about.status")} subtitle={t("about.statusHint")}>
          <div className="flex flex-wrap gap-2">
            <Badge tone={bootstrap.monitoringEnabled ? "success" : "warn"}>
              {bootstrap.monitoringEnabled ? t("status.monitoring") : t("status.paused")}
            </Badge>
            <Badge tone="neutral">
              {t("settings.rules")}: {bootstrap.ruleCount}
            </Badge>
            <Badge tone={bootstrap.baseline ? "success" : "warn"}>
              {t("overview.baseline")}:{" "}
              {bootstrap.baseline ? `v${bootstrap.baseline.version}` : t("common.none")}
            </Badge>
          </div>
        </Card>
      </div>
    </div>
  );
}
