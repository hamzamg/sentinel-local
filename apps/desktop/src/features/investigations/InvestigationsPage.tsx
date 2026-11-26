import { ChevronRightIcon, FileTextIcon } from "../../components/icons";
import {
  AlertStatusBadge,
  Badge,
  Button,
  Card,
  EmptyState,
  ErrorState,
  LoadingBlock,
  PageHeader,
  SeverityBadge,
} from "../../components/ui";
import { localizedRuleTitle, useI18n } from "../../i18n";
import { errorMessage } from "../../lib/api";
import { formatDateTime } from "../../lib/format";
import { usePoll } from "../../lib/hooks";
import { navigate } from "../../lib/router";
import type { Alert } from "../../lib/types";

export function InvestigationsPage() {
  const { t, lang } = useI18n();
  const investigations = usePoll<Alert[]>("list_investigations", undefined, 10_000);
  const items = investigations.data ?? [];

  return (
    <div className="space-y-5">
      <PageHeader
        eyebrow={t("nav.respond")}
        title={t("investigations.title")}
        description={t("investigations.subtitle")}
        actions={
          <Button
            variant="secondary"
            icon={<FileTextIcon size={15} />}
            onClick={investigations.refresh}
          >
            {t("common.refresh")}
          </Button>
        }
      />

      {investigations.error ? (
        <ErrorState message={errorMessage(investigations.error)} onRetry={investigations.refresh} />
      ) : null}

      {investigations.loading && !investigations.data ? <LoadingBlock rows={5} /> : null}

      {!investigations.loading && !items.length ? (
        <Card>
          <EmptyState
            title={t("investigations.empty")}
            description={t("investigations.emptyHint")}
            icon={<FileTextIcon size={20} />}
          />
        </Card>
      ) : null}

      <div className="grid gap-3 xl:grid-cols-2">
        {items.map((alert) => (
          <Card
            key={alert.id}
            className="transition-colors hover:border-accent/40"
            title={
              <span className="flex flex-wrap items-center gap-2">
                <SeverityBadge severity={alert.severity} showScore={alert.score} />
                <span>{localizedRuleTitle(t, alert.ruleId, alert.title)}</span>
              </span>
            }
            subtitle={`${alert.ruleId} · ${formatDateTime(alert.firstSeen, lang)}`}
            actions={
              <Button
                size="sm"
                variant="ghost"
                icon={<ChevronRightIcon size={14} className="rtl:rotate-180" />}
                onClick={() => navigate("alerts", String(alert.id))}
              >
                {t("investigations.open")}
              </Button>
            }
          >
            <p dir="auto" className="text-xs leading-5 text-muted">
              {alert.summary}
            </p>
            <div className="mt-3 flex flex-wrap items-center gap-2">
              <AlertStatusBadge status={alert.status} />
              <Badge tone="neutral">
                {t("investigations.evidenceItems", { count: alert.evidenceCount })}
              </Badge>
              <Badge tone="neutral">
                {t("investigations.lastSeen")}: {formatDateTime(alert.lastSeen, lang)}
              </Badge>
            </div>
            {alert.investigationSteps.length ? (
              <ul className="mt-3 space-y-1 border-t border-line pt-3">
                {alert.investigationSteps.slice(0, 2).map((step) => (
                  <li key={step} className="flex gap-2 text-[0.7rem] leading-5 text-muted">
                    <span
                      className="mt-1.5 size-1 shrink-0 rounded-full bg-accent"
                      aria-hidden="true"
                    />
                    {step}
                  </li>
                ))}
              </ul>
            ) : null}
          </Card>
        ))}
      </div>
    </div>
  );
}
