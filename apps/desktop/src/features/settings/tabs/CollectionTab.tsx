import { GaugeIcon } from "../../../components/icons";
import { Card, Note } from "../../../components/ui";
import { useI18n } from "../../../i18n";
import type { AppSettings } from "../../../lib/types";
import { NumberField } from "../SettingsControls";

export function CollectionTab({
  form,
  update,
}: {
  form: AppSettings;
  update: <K extends keyof AppSettings>(key: K, value: AppSettings[K]) => void;
}) {
  const { t } = useI18n();

  return (
    <div className="space-y-4">
      <Card title={t("settings.intervals")} subtitle={t("settings.intervalsHint")}>
        <div className="grid gap-3 sm:grid-cols-2 xl:grid-cols-3">
          <NumberField
            label={t("settings.processInterval")}
            value={form.processIntervalSeconds}
            min={5}
            max={300}
            onChange={(value) => update("processIntervalSeconds", value)}
          />
          <NumberField
            label={t("settings.networkInterval")}
            value={form.networkIntervalSeconds}
            min={5}
            max={300}
            onChange={(value) => update("networkIntervalSeconds", value)}
          />
          <NumberField
            label={t("settings.serviceInterval")}
            value={form.serviceIntervalSeconds}
            min={30}
            max={3600}
            onChange={(value) => update("serviceIntervalSeconds", value)}
          />
          <NumberField
            label={t("settings.persistenceInterval")}
            value={form.persistenceIntervalSeconds}
            min={60}
            max={3600}
            onChange={(value) => update("persistenceIntervalSeconds", value)}
          />
          <NumberField
            label={t("settings.defenderInterval")}
            value={form.defenderIntervalSeconds}
            min={30}
            max={3600}
            onChange={(value) => update("defenderIntervalSeconds", value)}
          />
          <NumberField
            label={t("settings.eventPoll")}
            value={form.eventPollSeconds}
            min={2}
            max={60}
            onChange={(value) => update("eventPollSeconds", value)}
          />
        </div>
      </Card>

      <Note tone="info" icon={<GaugeIcon size={16} />}>
        {t("settings.intervalsNote")}
      </Note>
    </div>
  );
}
