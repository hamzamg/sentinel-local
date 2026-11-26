import { GaugeIcon } from "../../../components/icons";
import { Card, Field, Note, SelectField } from "../../../components/ui";
import { useI18n } from "../../../i18n";
import { severityKey } from "../../../lib/format";
import type { AppSettings, Severity } from "../../../lib/types";
import { NumberField, ToggleRow } from "../SettingsControls";

const severities: Severity[] = ["low", "medium", "high", "critical"];

export function GeneralTab({
  form,
  update,
}: {
  form: AppSettings;
  update: <K extends keyof AppSettings>(key: K, value: AppSettings[K]) => void;
}) {
  const { t } = useI18n();

  return (
    <div className="grid gap-4 xl:grid-cols-2">
      <Card title={t("settings.monitoring")} subtitle={t("settings.monitoringHint")}>
        <div className="space-y-3">
          <ToggleRow
            label={t("settings.monitoring")}
            hint={t("settings.monitoringHint")}
            checked={form.monitoringEnabled}
            onChange={(value) => update("monitoringEnabled", value)}
          />
          <ToggleRow
            label={t("settings.notifications")}
            hint={t("settings.notificationsHint")}
            checked={form.notificationsEnabled}
            onChange={(value) => update("notificationsEnabled", value)}
          />
          <Field label={t("settings.notifyMin")}>
            <SelectField
              label={t("settings.notifyMin")}
              value={form.notificationMinSeverity}
              onChange={(value) => update("notificationMinSeverity", value as Severity)}
              options={severities.map((value) => ({
                value,
                label: t(severityKey(value)),
              }))}
              className="w-full"
            />
          </Field>
        </div>
      </Card>

      <Card title={t("settings.retention")} subtitle={t("settings.retentionHint")}>
        <div className="space-y-3">
          <NumberField
            label={t("settings.retention")}
            value={form.retentionDays}
            min={1}
            max={365}
            onChange={(value) => update("retentionDays", value)}
          />
          <ToggleRow
            label={t("settings.reportsEnabled")}
            checked={form.reportsEnabled}
            onChange={(value) => update("reportsEnabled", value)}
          />
        </div>
      </Card>

      <div className="xl:col-span-2">
        <Note tone="info" icon={<GaugeIcon size={16} />}>
          {t("settings.launchAtLoginHint")}
        </Note>
      </div>
    </div>
  );
}
