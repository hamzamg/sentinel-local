import { BellIcon, FileTextIcon } from "../../components/icons";
import {
  AlertStatusBadge,
  Badge,
  Button,
  Card,
  EmptyState,
  LoadingBlock,
  Meter,
  SeverityBadge,
  HealthBadge as SourceHealthBadge,
} from "../../components/ui";
import { localizedRuleTitle, useI18n } from "../../i18n";
import { formatDateTime, percent, severityKey } from "../../lib/format";
import { navigate } from "../../lib/router";
import type { Alert, Overview } from "../../lib/types";

const severityOrder = ["critical", "high", "medium", "low", "informational"] as const;

export function OverviewActivity({ data, alerts }: { data: Overview; alerts: Alert[] }) {
  const { t, lang } = useI18n();
  const totalAlerts =
    data.alerts.informational +
    data.alerts.low +
    data.alerts.medium +
    data.alerts.high +
    data.alerts.critical;

  return (
    <>
      <div className="grid gap-4 xl:grid-cols-12">
        <Card
          className="xl:col-span-5"
          title={t("overview.alertsBySeverity")}
          actions={
            <Button size="sm" variant="ghost" onClick={() => navigate("alerts")}>
              {t("overview.viewAll")}
            </Button>
          }
        >
          <div className="space-y-3">
            {severityOrder.map((severity) => {
              const count = data.alerts[severity];
              return (
                <div key={severity} className="grid grid-cols-[6.5rem_1fr_2rem] items-center gap-2">
                  <span className="text-xs text-muted">{t(severityKey(severity))}</span>
                  <Meter
                    value={percent(count, Math.max(totalAlerts, 1))}
                    tone={
                      severity === "critical"
                        ? "danger"
                        : severity === "high"
                          ? "warn"
                          : severity === "medium"
                            ? "info"
                            : severity === "low"
                              ? "accent"
                              : "success"
                    }
                  />
                  <span className="numeric text-end text-xs font-semibold text-ink">{count}</span>
                </div>
              );
            })}
          </div>
          <div className="mt-4 flex items-center justify-between border-t border-line pt-3 text-xs text-muted">
            <span>{t("overview.openAlerts")}</span>
            <span className="numeric font-semibold text-ink">{totalAlerts}</span>
          </div>
        </Card>

        <Card
          className="xl:col-span-7"
          title={t("overview.recentAlerts")}
          actions={
            <Button size="sm" variant="ghost" onClick={() => navigate("alerts")}>
              {t("overview.viewAll")}
            </Button>
          }
        >
          {alerts.length ? (
            <ul className="divide-y divide-line/70">
              {alerts.map((alert) => (
                <li key={alert.id}>
                  <button
                    type="button"
                    onClick={() => navigate("alerts", String(alert.id))}
                    className="flex w-full items-start gap-3 py-2.5 text-start transition-colors hover:bg-accent-soft/30"
                  >
                    <SeverityBadge severity={alert.severity} showScore={alert.score} />
                    <span className="min-w-0 flex-1">
                      <span className="block truncate text-sm font-medium text-ink">
                        {localizedRuleTitle(t, alert.ruleId, alert.title)}
                      </span>
                      <span className="mt-0.5 block truncate text-[0.7rem] text-muted">
                        {alert.ruleId} · {formatDateTime(alert.lastSeen, lang)}
                      </span>
                    </span>
                    <AlertStatusBadge status={alert.status} />
                  </button>
                </li>
              ))}
            </ul>
          ) : (
            <EmptyState title={t("overview.noAlerts")} icon={<BellIcon size={20} />} />
          )}
        </Card>
      </div>

      <div className="grid gap-4 xl:grid-cols-12">
        <Card
          className="xl:col-span-7"
          title={t("overview.recentTimeline")}
          actions={
            <Button size="sm" variant="ghost" onClick={() => navigate("timeline")}>
              {t("overview.viewAll")}
            </Button>
          }
        >
          {data.recentEvents.length ? (
            <ul className="divide-y divide-line/70">
              {data.recentEvents.map((event) => (
                <li key={event.eventKey} className="flex items-start gap-3 py-2.5">
                  <span className="mt-0.5 w-28 shrink-0 text-[0.68rem] text-muted">
                    {formatDateTime(event.timestamp, lang)}
                  </span>
                  <span className="min-w-0 flex-1">
                    <span className="block truncate text-sm text-ink">{event.summary}</span>
                    <span className="mt-0.5 block truncate text-[0.68rem] text-muted">
                      {event.channel} · {event.provider}
                      {event.remoteAddress ? ` · ${event.remoteAddress}` : ""}
                    </span>
                  </span>
                  <Badge tone="neutral">{event.kind.replaceAll("_", " ")}</Badge>
                </li>
              ))}
            </ul>
          ) : (
            <EmptyState title={t("overview.noEvents")} icon={<FileTextIcon size={20} />} />
          )}
        </Card>

        <Card
          className="xl:col-span-5"
          title={t("overview.sourceHealth")}
          actions={
            <Button size="sm" variant="ghost" onClick={() => navigate("health")}>
              {t("overview.viewAll")}
            </Button>
          }
        >
          <div className="grid gap-2">
            {data.health.slice(0, 8).map((source) => (
              <div
                key={source.source}
                className="flex items-center justify-between gap-3 rounded-lg border border-line/70 bg-canvas/50 px-3 py-2"
              >
                <span className="truncate text-xs text-ink">{source.source}</span>
                <div className="flex shrink-0 items-center gap-2">
                  {source.droppedEvents > 0 ? (
                    <Badge tone="warn">{source.droppedEvents} drop</Badge>
                  ) : null}
                  <SourceHealthBadge state={source.state} />
                </div>
              </div>
            ))}
            {!data.health.length ? <LoadingBlock rows={3} /> : null}
          </div>
        </Card>
      </div>
    </>
  );
}
