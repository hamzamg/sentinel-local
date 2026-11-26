import { DatabaseIcon, GaugeIcon, HeartIcon, InfoIcon, ShieldIcon } from "../../components/icons";
import {
  Badge,
  Button,
  Card,
  EmptyState,
  ErrorState,
  HealthBadge,
  LoadingBlock,
  Note,
  PageHeader,
  Pagination,
  StatCard,
} from "../../components/ui";
import { useI18n } from "../../i18n";
import { errorMessage } from "../../lib/api";
import { formatDateTime, formatNumber } from "../../lib/format";
import { usePagedState, usePoll } from "../../lib/hooks";
import type { HealthView } from "../../lib/types";
import { CheckpointTable } from "./CheckpointTable";

export function HealthPage() {
  const { t, lang } = useI18n();
  const health = usePoll<HealthView>("get_health", undefined, 10_000);
  const sourcesPage = usePagedState();
  const checkpointsPage = usePagedState();
  const coveragePage = usePagedState();

  if (health.loading && !health.data) {
    return (
      <div>
        <PageHeader title={t("health.title")} description={t("health.subtitle")} />
        <LoadingBlock rows={8} />
      </div>
    );
  }

  if (!health.data) {
    return (
      <div>
        <PageHeader title={t("health.title")} description={t("health.subtitle")} />
        <ErrorState
          message={health.error ? errorMessage(health.error) : undefined}
          onRetry={health.refresh}
        />
      </div>
    );
  }

  const data = health.data;
  const pageSources = data.sources.slice(
    sourcesPage.offset,
    sourcesPage.offset + sourcesPage.limit,
  );
  const healthy = data.sources.filter((source) => source.state === "healthy").length;
  const partial = data.sources.length - healthy;
  const eventLogsHealthy = data.sources
    .filter((source) => source.source.startsWith("eventlog:"))
    .every((source) => source.state === "healthy");

  const coverage = [
    {
      area: t("health.monitoring"),
      state: t("health.strong"),
      tone: "success" as const,
      note: t("app.readOnly"),
    },
    {
      area: t("processes.title"),
      state: data.sysmonPresent ? t("health.strong") : t("health.partial"),
      tone: data.sysmonPresent ? ("success" as const) : ("warn" as const),
      note: t("health.coverageProcess"),
    },
    {
      area: t("network.title"),
      state: data.sysmonPresent ? t("health.strong") : t("health.partial"),
      tone: data.sysmonPresent ? ("success" as const) : ("warn" as const),
      note: t("health.coverageNetwork"),
    },
    {
      area: `${t("services.title")} · ${t("startup.title")} · ${t("tasks.title")} · ${t("drivers.title")}`,
      state: t("health.partial"),
      tone: "warn" as const,
      note: t("health.coveragePersistence"),
    },
    {
      area: t("health.eventLogs"),
      state: eventLogsHealthy ? t("health.strong") : t("health.partial"),
      tone: eventLogsHealthy ? ("success" as const) : ("warn" as const),
      note: t("health.readOnlyNote"),
    },
    {
      area: t("health.securityLog"),
      state: data.securityLogReadable ? t("health.strong") : t("health.unavailable"),
      tone: data.securityLogReadable ? ("success" as const) : ("danger" as const),
      note: data.securityLogReadable ? t("settings.readable") : t("health.requiresElevation"),
    },
    {
      area: t("health.sysmon"),
      state: data.sysmonPresent ? t("health.strong") : t("health.unavailable"),
      tone: data.sysmonPresent ? ("success" as const) : ("danger" as const),
      note: data.sysmonPresent ? t("settings.present") : t("health.notInstalled"),
    },
  ];
  const pageCoverage = coverage.slice(
    coveragePage.offset,
    coveragePage.offset + coveragePage.limit,
  );

  return (
    <div className="space-y-5">
      <PageHeader
        eyebrow={t("nav.evidence")}
        title={t("health.title")}
        description={t("health.subtitle")}
        actions={
          <Button variant="secondary" icon={<HeartIcon size={15} />} onClick={health.refresh}>
            {t("common.refresh")}
          </Button>
        }
      />

      <div className="grid gap-3 sm:grid-cols-2 xl:grid-cols-4">
        <StatCard
          label={t("overview.healthySources", { healthy, total: data.sources.length })}
          value={`${healthy}/${data.sources.length}`}
          hint={`${partial} ${t("health.partial").toLowerCase()}`}
          tone={partial > 0 ? "warn" : "accent"}
          icon={<GaugeIcon size={17} />}
        />
        <StatCard
          label={t("health.gaps")}
          value={data.eventGapCount}
          hint={t("health.checkpoint")}
          tone={data.eventGapCount > 0 ? "warn" : "neutral"}
          icon={<ShieldIcon size={17} />}
        />
        <StatCard
          label={t("health.dropped")}
          value={data.droppedEvents}
          hint={t("network.coverage")}
          tone={data.droppedEvents > 0 ? "danger" : "neutral"}
          icon={<InfoIcon size={17} />}
        />
        <StatCard
          label={t("health.rulesLoaded")}
          value={data.rulesLoaded}
          hint={t("settings.rulesHint")}
          tone="accent"
          icon={<ShieldIcon size={17} />}
        />
      </div>

      <div className="grid gap-4 xl:grid-cols-12">
        <Card className="xl:col-span-5" title={t("health.database")}>
          <div className="flex items-start gap-3">
            <div className="flex size-10 items-center justify-center rounded-xl border border-line bg-canvas text-accent">
              <DatabaseIcon size={19} />
            </div>
            <div className="min-w-0">
              <p className="break-all font-mono text-[0.7rem] text-ink">{data.databasePath}</p>
              <div className="mt-2 flex flex-wrap items-center gap-2">
                <Badge tone={data.databaseIntegrity === "ok" ? "success" : "danger"}>
                  {data.databaseIntegrity === "ok"
                    ? t("health.databaseOk")
                    : t("health.databaseFailed")}
                </Badge>
                <Badge tone="neutral">{data.databaseIntegrity ?? "—"}</Badge>
              </div>
            </div>
          </div>
          <div className="mt-4 border-t border-line pt-3 text-xs leading-5 text-muted">
            {t("health.readOnlyNote")}
          </div>
        </Card>

        <Card className="xl:col-span-7" title={t("health.coverageMatrix")}>
          <div className="overflow-x-auto">
            <table className="data-table">
              <thead>
                <tr>
                  <th>{t("health.source")}</th>
                  <th>{t("health.coverage")}</th>
                  <th>{t("health.gaps")}</th>
                </tr>
              </thead>
              <tbody>
                {pageCoverage.map((row) => (
                  <tr key={row.area}>
                    <td className="text-sm text-ink">{row.area}</td>
                    <td>
                      <Badge tone={row.tone}>{row.state}</Badge>
                    </td>
                    <td className="text-[0.7rem] leading-5 text-muted">{row.note}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
          <Pagination
            total={coverage.length}
            limit={coveragePage.limit}
            offset={coveragePage.offset}
            onChange={coveragePage.setOffset}
            onPageSizeChange={coveragePage.changeLimit}
          />
        </Card>
      </div>

      <Card title={t("overview.sourceHealth")} padded={false}>
        {data.sources.length ? (
          <div className="overflow-x-auto">
            <table className="data-table">
              <thead>
                <tr>
                  <th>{t("health.source")}</th>
                  <th>{t("alerts.status")}</th>
                  <th>{t("health.lastSuccess")}</th>
                  <th>{t("health.lastError")}</th>
                  <th>{t("health.coverage")}</th>
                  <th>{t("health.gaps")}</th>
                </tr>
              </thead>
              <tbody>
                {pageSources.map((source) => (
                  <tr key={source.source}>
                    <td className="font-mono text-[0.7rem] text-ink">{source.source}</td>
                    <td>
                      <HealthBadge state={source.state} />
                    </td>
                    <td className="whitespace-nowrap text-[0.7rem] text-muted">
                      {formatDateTime(source.lastSuccess, lang)}
                    </td>
                    <td className="max-w-72 text-[0.7rem] text-danger/90">
                      {source.lastError ?? "—"}
                    </td>
                    <td className="max-w-80 text-[0.7rem] leading-5 text-muted">
                      {source.coverageNote}
                    </td>
                    <td className="numeric text-xs text-muted">
                      {formatNumber(source.consecutiveFailures)}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        ) : (
          <EmptyState title={t("common.noData")} />
        )}
        {data.sources.length ? (
          <Pagination
            total={data.sources.length}
            limit={sourcesPage.limit}
            offset={sourcesPage.offset}
            onChange={sourcesPage.setOffset}
            onPageSizeChange={sourcesPage.changeLimit}
          />
        ) : null}
      </Card>

      <CheckpointTable checkpoints={data.checkpoints} page={checkpointsPage} />

      <Note tone="info" icon={<InfoIcon size={16} />}>
        {t("health.readOnlyNote")} {t("app.disclaimer")}
      </Note>
    </div>
  );
}
