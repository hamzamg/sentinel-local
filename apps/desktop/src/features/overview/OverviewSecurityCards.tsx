import { AlertTriangleIcon, CheckCircleIcon, ShieldIcon } from "../../components/icons";
import { Badge, Button, Card, EmptyState, Meter, Note } from "../../components/ui";
import { useI18n } from "../../i18n";
import { formatDateTime, percent } from "../../lib/format";
import { navigate } from "../../lib/router";
import type { Overview } from "../../lib/types";

export function OverviewSecurityCards({ data }: { data: Overview }) {
  const { t, lang } = useI18n();
  const defenses = data.defender;

  return (
    <div className="grid gap-4 xl:grid-cols-12">
      <Card
        className="xl:col-span-4"
        title={t("overview.defender")}
        subtitle={
          defenses
            ? t("overview.collected", { time: formatDateTime(defenses.collectedAt, lang) })
            : undefined
        }
        actions={
          defenses ? (
            <Badge tone={defenses.realTimeProtectionEnabled ? "success" : "danger"}>
              {defenses.realTimeProtectionEnabled
                ? t("overview.realTimeOn")
                : t("overview.realTimeOff")}
            </Badge>
          ) : null
        }
      >
        {defenses ? (
          <div className="space-y-3">
            <div className="grid grid-cols-2 gap-2 text-xs">
              <StatusLine
                label={t("overview.antivirus")}
                ok={defenses.antivirusEnabled}
                on={t("common.enabled")}
                off={t("common.disabled")}
              />
              <StatusLine
                label={t("overview.behaviour")}
                ok={defenses.behaviorMonitoringEnabled}
                on={t("common.enabled")}
                off={t("common.disabled")}
              />
              <StatusLine
                label={t("overview.tamper")}
                ok={defenses.tamperProtected}
                on={t("common.enabled")}
                off={t("common.disabled")}
              />
              <StatusLine
                label={t("overview.signatures")}
                ok={defenses.signatureAgeDays <= 3}
                on={t("overview.signatureAge", { days: defenses.signatureAgeDays })}
                off={t("overview.signatureAge", { days: defenses.signatureAgeDays })}
              />
            </div>
            <div className="flex flex-wrap items-center gap-2 border-t border-line pt-3">
              <Badge tone="neutral">{defenses.runningMode || "—"}</Badge>
              <Badge tone={defenses.detectionsCount > 0 ? "warn" : "neutral"}>
                {defenses.detectionsCount} {t("overview.detections")}
              </Badge>
              {defenses.threats.slice(0, 2).map((threat) => (
                <Badge key={threat.name} tone={threat.isActive ? "danger" : "neutral"}>
                  {threat.name}
                  {threat.isActive ? " · active" : ""}
                </Badge>
              ))}
            </div>
            {defenses.error ? <Note tone="warn">{defenses.error}</Note> : null}
          </div>
        ) : (
          <EmptyState title={t("overview.defenderUnavailable")} icon={<ShieldIcon size={20} />} />
        )}
      </Card>

      <Card
        className="xl:col-span-4"
        title={t("overview.firewall")}
        actions={<Badge tone="accent">{t("app.readOnly")}</Badge>}
      >
        {data.firewalls.length ? (
          <div className="space-y-3">
            {data.firewalls.map((profile) => (
              <div
                key={profile.name}
                className="flex items-center justify-between gap-3 rounded-lg border border-line bg-canvas/60 px-3 py-2.5"
              >
                <div>
                  <p className="text-sm font-semibold text-ink">{profile.name}</p>
                  <p className="mt-0.5 text-[0.7rem] text-muted">
                    {profile.defaultInboundAction} / {profile.defaultOutboundAction}
                  </p>
                </div>
                <Badge tone={profile.enabled ? "success" : "danger"}>
                  {profile.enabled ? t("common.enabled") : t("common.disabled")}
                </Badge>
              </div>
            ))}
          </div>
        ) : (
          <EmptyState title={t("overview.firewallUnavailable")} icon={<ShieldIcon size={20} />} />
        )}
      </Card>

      <Card
        className="xl:col-span-4"
        title={t("overview.baseline")}
        actions={
          <Button size="sm" variant="ghost" onClick={() => navigate("settings")}>
            {t("settings.baselineReview")}
          </Button>
        }
      >
        {data.baseline ? (
          <div className="space-y-4">
            <div className="flex items-end justify-between gap-3">
              <div>
                <p className="display numeric text-3xl font-semibold text-ink">
                  v{data.baseline.version}
                </p>
                <p className="mt-1 text-xs text-muted">
                  {data.baseline.label === "Initial / Unreviewed"
                    ? t("overview.initialUnreviewed")
                    : data.baseline.label}
                </p>
              </div>
              <Badge tone={data.baseline.unreviewedCount > 0 ? "warn" : "success"}>
                {data.baseline.unreviewedCount > 0
                  ? t("overview.baselineUnreviewed")
                  : t("overview.trusted")}
              </Badge>
            </div>
            <Meter
              value={percent(data.baseline.trustedCount, data.baseline.itemCount)}
              tone={data.baseline.unreviewedCount > 0 ? "warn" : "success"}
              label={t("settings.baselineReview")}
            />
            <div className="flex items-center justify-between text-xs text-muted">
              <span>{t("overview.unreviewed", { count: data.baseline.unreviewedCount })}</span>
              <span>
                {data.baseline.trustedCount}/{data.baseline.itemCount}
              </span>
            </div>
            <p className="text-[0.7rem] leading-5 text-muted">{t("settings.baselineHint")}</p>
          </div>
        ) : (
          <EmptyState
            title={t("settings.noBaseline")}
            action={
              <Button size="sm" variant="secondary" onClick={() => navigate("settings")}>
                {t("settings.baselineReview")}
              </Button>
            }
          />
        )}
      </Card>
    </div>
  );
}

function StatusLine({
  label,
  ok,
  on,
  off,
}: {
  label: string;
  ok: boolean;
  on: string;
  off: string;
}) {
  return (
    <div className="flex items-center gap-2 rounded-lg border border-line/70 bg-canvas/50 px-2.5 py-2">
      {ok ? (
        <CheckCircleIcon size={14} className="shrink-0 text-success" />
      ) : (
        <AlertTriangleIcon size={14} className="shrink-0 text-danger" />
      )}
      <span className="min-w-0">
        <span className="block text-[0.65rem] uppercase tracking-wide text-muted">{label}</span>
        <span className="block truncate text-xs text-ink">{ok ? on : off}</span>
      </span>
    </div>
  );
}
