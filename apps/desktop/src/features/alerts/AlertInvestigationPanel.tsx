import { Button, Card, ScoreMeter } from "../../components/ui";
import type { TranslationKey } from "../../i18n";
import { useI18n } from "../../i18n";
import { alertStatusKey } from "../../lib/format";
import type { Alert, AlertStatus } from "../../lib/types";

const transitionMap: Record<AlertStatus, AlertStatus[]> = {
  new: ["acknowledged", "investigating", "resolved", "false_positive"],
  acknowledged: ["investigating", "resolved", "false_positive", "new"],
  investigating: ["resolved", "false_positive", "acknowledged"],
  resolved: ["investigating", "false_positive"],
  false_positive: ["investigating", "resolved"],
};

function scoreLabel(label: string, t: (key: TranslationKey) => string): string {
  if (label.endsWith("base score")) {
    return t("alerts.score.base");
  }
  const map: Record<string, TranslationKey> = {
    "user-writable path": "alerts.score.userWritable",
    "unsigned or invalid signature": "alerts.score.signature",
    "signature unavailable": "alerts.score.signatureUnknown",
    "external destination": "alerts.score.external",
    "repeat behavior": "alerts.score.repeat",
    "sensitive service account": "alerts.score.sensitiveAccount",
    "correlated sequence": "alerts.score.sequence",
    "new since baseline": "alerts.score.baselineNew",
  };
  const key = map[label];
  return key ? t(key) : label;
}

export function AlertInvestigationPanel({
  data,
  busy,
  note,
  onNote,
  onStatus,
  onAddNote,
}: {
  data: Alert;
  busy: string | null;
  note: string;
  onNote: (value: string) => void;
  onStatus: (status: AlertStatus) => void;
  onAddNote: () => void;
}) {
  const { t } = useI18n();
  const allowed = transitionMap[data.status];

  return (
    <div className="space-y-4 xl:col-span-4">
      <Card title={t("alerts.score")}>
        <div className="flex items-center justify-between text-xs text-muted">
          <span>{t("alerts.scoreBreakdown")}</span>
          <span className="numeric text-base font-semibold text-ink">{data.score}/100</span>
        </div>
        <div className="mt-2">
          <ScoreMeter score={data.score} />
        </div>
        <ul className="mt-4 space-y-2">
          {data.scoreContributions.map((item) => (
            <li key={item.label} className="flex items-center justify-between gap-2 text-xs">
              <span className="min-w-0 text-muted">{scoreLabel(item.label, t)}</span>
              <span className="numeric shrink-0 font-semibold text-ink">+{item.points}</span>
            </li>
          ))}
        </ul>
      </Card>

      <Card title={t("alerts.status")}>
        <div className="flex flex-wrap gap-2">
          {allowed.map((status) => (
            <Button
              key={status}
              size="sm"
              variant={
                status === "false_positive"
                  ? "secondary"
                  : status === "resolved"
                    ? "quiet"
                    : "primary"
              }
              loading={busy === status}
              onClick={() => onStatus(status)}
            >
              {t(alertStatusKey(status))}
            </Button>
          ))}
        </div>
        <div className="mt-4">
          <label htmlFor="alert-note" className="mb-1.5 block text-xs font-semibold text-ink">
            {t("alerts.notes")}
          </label>
          <textarea
            id="alert-note"
            value={note}
            onChange={(event) => onNote(event.target.value)}
            placeholder={t("alerts.notePlaceholder")}
            rows={3}
            maxLength={2000}
            className="w-full rounded-lg border border-line bg-raised px-3 py-2 text-sm text-ink placeholder:text-muted/70 focus:border-accent/50 focus:outline-none focus:ring-2 focus:ring-accent/20"
          />
          <div className="mt-2 flex justify-end">
            <Button size="sm" variant="secondary" loading={busy === "note"} onClick={onAddNote}>
              {t("alerts.addNote")}
            </Button>
          </div>
        </div>
        {data.notes ? (
          <div className="mt-3 whitespace-pre-wrap rounded-lg border border-line bg-canvas p-3 text-xs leading-5 text-ink">
            {data.notes}
          </div>
        ) : null}
      </Card>
    </div>
  );
}
