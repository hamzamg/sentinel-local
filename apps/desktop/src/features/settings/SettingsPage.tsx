import { useEffect, useState } from "react";

import { useBootstrap } from "../../components/Bootstrap";
import {
  CheckCircleIcon,
  ClockIcon,
  DatabaseIcon,
  FileTextIcon,
  GaugeIcon,
  SettingsIcon,
  ShieldIcon,
  SunIcon,
} from "../../components/icons";
import { Tabs } from "../../components/Tabs";
import { useToast } from "../../components/Toast";
import { Badge, Button, ErrorState, LoadingBlock, Note, PageHeader } from "../../components/ui";
import type { TranslationKey } from "../../i18n";
import { useI18n } from "../../i18n";
import { call, errorMessage } from "../../lib/api";
import { usePoll } from "../../lib/hooks";
import { navigate } from "../../lib/router";
import type { AppSettings } from "../../lib/types";
import { AppearanceTab } from "./tabs/AppearanceTab";
import { AuditTab } from "./tabs/AuditTab";
import { BaselineTab } from "./tabs/BaselineTab";
import { CollectionTab } from "./tabs/CollectionTab";
import { CoverageTab } from "./tabs/CoverageTab";
import { DataTab } from "./tabs/DataTab";
import { GeneralTab } from "./tabs/GeneralTab";
import { RulesTab } from "./tabs/RulesTab";
import { useRestartAsAdmin } from "./useRestartAsAdmin";

type SettingsTabId =
  | "general"
  | "collection"
  | "appearance"
  | "rules"
  | "coverage"
  | "baseline"
  | "data"
  | "audit";

function settingsValid(form: AppSettings): boolean {
  return (
    form.retentionDays >= 1 &&
    form.retentionDays <= 365 &&
    form.processIntervalSeconds >= 5 &&
    form.processIntervalSeconds <= 300 &&
    form.networkIntervalSeconds >= 5 &&
    form.networkIntervalSeconds <= 300 &&
    form.serviceIntervalSeconds >= 30 &&
    form.serviceIntervalSeconds <= 3600 &&
    form.persistenceIntervalSeconds >= 60 &&
    form.persistenceIntervalSeconds <= 3600 &&
    form.defenderIntervalSeconds >= 30 &&
    form.defenderIntervalSeconds <= 3600 &&
    form.eventPollSeconds >= 2 &&
    form.eventPollSeconds <= 60
  );
}

const tabs: Array<{
  id: SettingsTabId;
  labelKey: TranslationKey;
  icon: (props: { size?: number }) => React.ReactNode;
}> = [
  { id: "general", labelKey: "settings.tab.general", icon: SettingsIcon },
  { id: "collection", labelKey: "settings.tab.collection", icon: GaugeIcon },
  { id: "appearance", labelKey: "settings.tab.appearance", icon: SunIcon },
  { id: "rules", labelKey: "settings.tab.rules", icon: FileTextIcon },
  { id: "coverage", labelKey: "settings.tab.coverage", icon: ShieldIcon },
  { id: "baseline", labelKey: "settings.tab.baseline", icon: CheckCircleIcon },
  { id: "data", labelKey: "settings.tab.data", icon: DatabaseIcon },
  { id: "audit", labelKey: "settings.tab.audit", icon: ClockIcon },
];

export function SettingsPage({ tab }: { tab?: string }) {
  const { t } = useI18n();
  const { notify } = useToast();
  const { bootstrap, refresh: refreshBootstrap } = useBootstrap();
  const { restart, restarting } = useRestartAsAdmin();
  const settingsPoll = usePoll<AppSettings>("get_settings", undefined, 0);
  const [form, setForm] = useState<AppSettings | null>(null);
  const [savedForm, setSavedForm] = useState<AppSettings | null>(null);
  const [saving, setSaving] = useState(false);

  const activeTab = (tabs.find((entry) => entry.id === tab)?.id ?? "general") as SettingsTabId;
  const dirty = Boolean(form && savedForm && JSON.stringify(form) !== JSON.stringify(savedForm));
  const valid = form ? settingsValid(form) : false;

  useEffect(() => {
    if (settingsPoll.data) {
      setForm(settingsPoll.data);
      setSavedForm(settingsPoll.data);
    }
  }, [settingsPoll.data]);

  const update = <K extends keyof AppSettings>(key: K, value: AppSettings[K]) => {
    setForm((current) => (current ? { ...current, [key]: value } : current));
  };

  const save = async () => {
    if (!form) {
      return;
    }
    if (!settingsValid(form)) {
      notify(t("settings.invalidRanges"), "error");
      return;
    }
    setSaving(true);
    try {
      const saved = await call<AppSettings>("update_settings", { settings: form });
      setForm(saved);
      setSavedForm(saved);
      notify(t("settings.saved"), "success");
      refreshBootstrap();
    } catch (error) {
      notify(errorMessage(error), "error");
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="space-y-5">
      <PageHeader
        eyebrow={t("nav.evidence")}
        title={t("settings.title")}
        description={t("settings.subtitle")}
        actions={
          <div className="flex flex-wrap items-center gap-2">
            {bootstrap.isAdmin ? (
              <Badge tone="success">{t("settings.coverage.adminOn")}</Badge>
            ) : (
              <Button
                variant="secondary"
                size="sm"
                loading={restarting}
                icon={<ShieldIcon size={14} />}
                onClick={restart}
              >
                {t("settings.coverage.restartAdmin")}
              </Button>
            )}
            <Button variant="primary" onClick={save} loading={saving} disabled={!form || !valid}>
              {t("common.save")}
            </Button>
          </div>
        }
      />

      {settingsPoll.error ? (
        <ErrorState message={errorMessage(settingsPoll.error)} onRetry={settingsPoll.refresh} />
      ) : null}
      {form && !valid ? <Note tone="warn">{t("settings.invalidRanges")}</Note> : null}

      <Tabs
        tabs={tabs.map((entry) => ({
          id: entry.id,
          label: t(entry.labelKey),
          icon: <entry.icon size={14} />,
        }))}
        active={activeTab}
        onChange={(id) => navigate("settings", id)}
        ariaLabel={t("settings.title")}
        panelIdPrefix="settings"
      />

      {!form ? (
        <LoadingBlock rows={8} />
      ) : (
        <div
          id={`settings-panel-${activeTab}`}
          role="tabpanel"
          aria-label={t(tabs.find((entry) => entry.id === activeTab)?.labelKey ?? "settings.title")}
          className="space-y-4"
        >
          {activeTab === "general" ? <GeneralTab form={form} update={update} /> : null}
          {activeTab === "collection" ? <CollectionTab form={form} update={update} /> : null}
          {activeTab === "appearance" ? <AppearanceTab /> : null}
          {activeTab === "rules" ? <RulesTab /> : null}
          {activeTab === "coverage" ? <CoverageTab /> : null}
          {activeTab === "baseline" ? <BaselineTab /> : null}
          {activeTab === "data" ? <DataTab /> : null}
          {activeTab === "audit" ? <AuditTab /> : null}
        </div>
      )}

      {dirty ? (
        <div className="sticky bottom-4 z-20 flex flex-wrap items-center justify-between gap-2 rounded-2xl border border-accent/25 bg-surface/95 px-4 py-3 shadow-float backdrop-blur">
          <p className="text-xs font-medium text-ink">{t("settings.unsaved")}</p>
          <div className="flex items-center gap-2">
            <Button variant="ghost" size="sm" onClick={() => setForm(savedForm)} disabled={saving}>
              {t("settings.discard")}
            </Button>
            <Button variant="primary" size="sm" loading={saving} onClick={save} disabled={!valid}>
              {t("common.save")}
            </Button>
          </div>
        </div>
      ) : null}
    </div>
  );
}
