import { useBootstrap } from "../../components/Bootstrap";
import {
  AlertTriangleIcon,
  BellIcon,
  InfoIcon,
  RefreshIcon,
  ShieldIcon,
} from "../../components/icons";
import { Button, ErrorState, Note, PageHeader } from "../../components/ui";
import { useI18n } from "../../i18n";
import { errorMessage } from "../../lib/api";
import { usePoll } from "../../lib/hooks";
import { navigate } from "../../lib/router";
import type { Alert, Overview, Paged } from "../../lib/types";
import { OverviewActivity } from "./OverviewActivity";
import { OverviewKpis } from "./OverviewKpis";
import { OverviewSecurityCards } from "./OverviewSecurityCards";

export function OverviewPage() {
  const { t } = useI18n();
  const { bootstrap } = useBootstrap();
  const overview = usePoll<Overview>("get_overview", undefined, 6_000);
  const recentAlerts = usePoll<Paged<Alert>>(
    "list_alerts",
    { filter: { limit: 5, offset: 0 } },
    8_000,
  );

  if (overview.loading && !overview.data) {
    return (
      <div>
        <PageHeader
          eyebrow={t("app.name")}
          title={t("overview.title")}
          description={t("overview.subtitle")}
        />
        <div className="grid gap-3 sm:grid-cols-2 xl:grid-cols-4">
          {Array.from({ length: 8 }, (_, index) => (
            // biome-ignore lint/suspicious/noArrayIndexKey: static loading placeholders have no identity
            <div key={index} className="panel h-28 p-4">
              <div className="skeleton h-3 w-24" />
              <div className="skeleton mt-4 h-8 w-16" />
            </div>
          ))}
        </div>
      </div>
    );
  }

  if (!overview.data) {
    return (
      <div>
        <PageHeader title={t("overview.title")} description={t("overview.subtitle")} />
        <ErrorState
          message={overview.error ? errorMessage(overview.error) : undefined}
          onRetry={overview.refresh}
        />
      </div>
    );
  }

  const data = overview.data;
  const totalAlerts =
    data.alerts.informational +
    data.alerts.low +
    data.alerts.medium +
    data.alerts.high +
    data.alerts.critical;
  const activeSources = data.health.filter((source) => source.state === "healthy").length;
  const alertList = recentAlerts.data?.items ?? [];

  return (
    <div className="space-y-6">
      <PageHeader
        eyebrow={t("app.name")}
        title={t("overview.title")}
        description={t("overview.subtitle")}
        actions={
          <>
            <Button
              variant="secondary"
              icon={<RefreshIcon size={15} />}
              onClick={() => {
                overview.refresh();
                recentAlerts.refresh();
              }}
            >
              {t("common.refresh")}
            </Button>
            <Button
              variant="primary"
              icon={<BellIcon size={15} />}
              onClick={() => navigate("alerts")}
            >
              {t("nav.alerts")}
            </Button>
          </>
        }
      />

      {!data.monitoringEnabled ? (
        <Note tone="warn" icon={<InfoIcon size={16} />}>
          <strong>{t("overview.monitoringOff")}.</strong> {t("settings.monitoringHint")}
        </Note>
      ) : (
        <div className="grid gap-3 lg:grid-cols-2">
          {!data.sysmonPresent ? (
            <Note tone="warn" icon={<AlertTriangleIcon size={16} />}>
              {t("overview.sysmonMissing")}
            </Note>
          ) : null}
          {!bootstrap.securityLogReadable && data.sysmonPresent ? (
            <Note tone="info" icon={<InfoIcon size={16} />}>
              {t("overview.securityMissing")}
            </Note>
          ) : null}
        </div>
      )}

      <OverviewKpis data={data} totalAlerts={totalAlerts} activeSources={activeSources} />

      <OverviewSecurityCards data={data} />

      <OverviewActivity data={data} alerts={alertList} />

      <Note tone="neutral" icon={<ShieldIcon size={16} />}>
        {t("overview.readOnlyBanner")} {t("app.disclaimer")}
      </Note>
    </div>
  );
}
