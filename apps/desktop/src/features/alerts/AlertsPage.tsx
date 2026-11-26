import { useEffect, useState } from "react";
import { BellIcon } from "../../components/icons";
import {
  AlertStatusBadge,
  Badge,
  Button,
  Card,
  EmptyState,
  ErrorState,
  LoadingBlock,
  PageHeader,
  Pagination,
  SearchInput,
  SelectField,
  SeverityBadge,
} from "../../components/ui";
import { localizedRuleTitle, useI18n } from "../../i18n";
import { errorMessage } from "../../lib/api";
import { alertStatusKey, confidenceKey, formatDateTime, severityKey } from "../../lib/format";
import { useDebouncedValue, usePagedState, usePoll } from "../../lib/hooks";
import { navigate } from "../../lib/router";
import type { Alert, AlertStatus, Paged, Severity } from "../../lib/types";
import { AlertDetail } from "./AlertDetail";

const severities: Severity[] = ["critical", "high", "medium", "low", "informational"];
const statuses: AlertStatus[] = [
  "new",
  "acknowledged",
  "investigating",
  "resolved",
  "false_positive",
];

export function AlertsPage({ alertId }: { alertId?: string }) {
  const { lang } = useI18n();
  const numericId = alertId ? Number(alertId) : 0;

  if (Number.isFinite(numericId) && numericId > 0) {
    return <AlertDetail alertId={numericId} onBack={() => navigate("alerts")} />;
  }
  return <AlertList lang={lang} />;
}

function AlertList({ lang }: { lang: "en" | "ar" }) {
  const { t } = useI18n();
  const [search, setSearch] = useState("");
  const [severity, setSeverity] = useState("");
  const [status, setStatus] = useState("");
  const { limit, offset, setOffset, changeLimit } = usePagedState();
  const debounced = useDebouncedValue(search);

  useEffect(() => {
    void debounced;
    void severity;
    void status;
    setOffset(0);
  }, [debounced, severity, status, setOffset]);

  const alerts = usePoll<Paged<Alert>>(
    "list_alerts",
    {
      filter: {
        search: debounced || undefined,
        severity: severity || undefined,
        status: status || undefined,
        limit,
        offset,
      },
    },
    8_000,
  );
  const items = alerts.data?.items ?? [];

  return (
    <div className="space-y-5">
      <PageHeader
        eyebrow={t("nav.respond")}
        title={t("alerts.title")}
        description={t("alerts.subtitle")}
        actions={
          <Button variant="secondary" icon={<BellIcon size={15} />} onClick={alerts.refresh}>
            {t("common.refresh")}
          </Button>
        }
      />
      <Card padded={false}>
        <div className="flex flex-wrap items-center gap-2 px-4 py-3">
          <SearchInput
            value={search}
            onChange={setSearch}
            placeholder={t("alerts.searchPlaceholder")}
            className="min-w-56 flex-1"
          />
          <SelectField
            label={t("alerts.severity")}
            value={severity}
            onChange={setSeverity}
            options={[
              { value: "", label: t("common.all") },
              ...severities.map((value) => ({ value, label: t(severityKey(value)) })),
            ]}
          />
          <SelectField
            label={t("alerts.status")}
            value={status}
            onChange={setStatus}
            options={[
              { value: "", label: t("common.all") },
              ...statuses.map((value) => ({ value, label: t(alertStatusKey(value)) })),
            ]}
          />
        </div>
        {alerts.error ? (
          <div className="px-4 pb-3">
            <ErrorState message={errorMessage(alerts.error)} onRetry={alerts.refresh} compact />
          </div>
        ) : null}
        <div className="overflow-x-auto">
          <table className="data-table">
            <thead>
              <tr>
                <th>{t("alerts.severity")}</th>
                <th>{t("alerts.title")}</th>
                <th>{t("alerts.rule")}</th>
                <th>{t("alerts.score")}</th>
                <th>{t("alerts.status")}</th>
                <th>{t("alerts.lastSeen")}</th>
              </tr>
            </thead>
            <tbody>
              {items.map((alert) => (
                <tr
                  key={alert.id}
                  className="row-link"
                  tabIndex={0}
                  onClick={() => navigate("alerts", String(alert.id))}
                  onKeyDown={(event) => {
                    if (event.key === "Enter" || event.key === " ") {
                      event.preventDefault();
                      navigate("alerts", String(alert.id));
                    }
                  }}
                >
                  <td>
                    <SeverityBadge severity={alert.severity} />
                  </td>
                  <td className="max-w-[34rem]">
                    <p className="text-sm font-medium text-ink">
                      {localizedRuleTitle(t, alert.ruleId, alert.title)}
                    </p>
                    <p
                      dir="auto"
                      className="mt-0.5 line-clamp-2 text-[0.7rem] leading-5 text-muted"
                    >
                      {alert.summary}
                    </p>
                  </td>
                  <td>
                    <Badge tone="neutral">{alert.ruleId}</Badge>
                    <p className="mt-1 text-[0.65rem] text-muted">
                      {t(confidenceKey(alert.confidence))}
                    </p>
                  </td>
                  <td className="numeric text-sm font-semibold text-ink">{alert.score}</td>
                  <td>
                    <AlertStatusBadge status={alert.status} />
                  </td>
                  <td className="whitespace-nowrap text-[0.7rem] text-muted">
                    {formatDateTime(alert.lastSeen, lang)}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
        {!items.length && !alerts.loading ? (
          <EmptyState title={t("alerts.noAlerts")} icon={<BellIcon size={20} />} />
        ) : null}
        {alerts.loading && !alerts.data ? (
          <div className="p-4">
            <LoadingBlock rows={6} />
          </div>
        ) : null}
        <Pagination
          total={alerts.data?.total ?? 0}
          limit={limit}
          offset={alerts.data?.offset ?? 0}
          onChange={setOffset}
          onPageSizeChange={changeLimit}
        />
      </Card>
      <p className="px-1 text-[0.7rem] leading-5 text-muted">{t("alerts.redactionNote")}</p>
    </div>
  );
}
