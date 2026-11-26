import { useState } from "react";

import { useBootstrap } from "../components/Bootstrap";
import {
  ChevronRightIcon,
  LanguagesIcon,
  MoonIcon,
  RefreshIcon,
  SunIcon,
} from "../components/icons";
import { useToast } from "../components/Toast";
import { Badge, Button } from "../components/ui";
import type { TranslationKey } from "../i18n";
import { useI18n } from "../i18n";
import { call, errorMessage } from "../lib/api";
import { usePoll } from "../lib/hooks";
import { useTheme } from "../lib/theme";
import type { HealthView, Page, RefreshSummary } from "../lib/types";

const pageKeys: Record<Page, TranslationKey> = {
  overview: "nav.overview",
  processes: "nav.processes",
  network: "nav.network",
  services: "nav.services",
  startup: "nav.startup",
  tasks: "nav.tasks",
  drivers: "nav.drivers",
  timeline: "nav.timeline",
  alerts: "nav.alerts",
  investigations: "nav.investigations",
  reports: "nav.reports",
  health: "nav.health",
  settings: "nav.settings",
  about: "nav.about",
};

export function Topbar({ page }: { page: Page }) {
  const { t, lang, setLang } = useI18n();
  const { bootstrap, refresh: refreshBootstrap } = useBootstrap();
  const { mode, setMode } = useTheme();
  const { notify } = useToast();
  const health = usePoll<HealthView>("get_health", undefined, 20_000);
  const [refreshing, setRefreshing] = useState(false);

  const sources = health.data?.sources ?? [];
  const healthy = sources.filter((source) => source.state === "healthy").length;
  const hasError = sources.some(
    (source) => source.state === "error" || source.state === "unauthorized",
  );

  const themeLabel =
    mode === "light"
      ? t("settings.themeLight")
      : mode === "dark"
        ? t("settings.themeDark")
        : t("settings.themeSystem");

  const refresh = async () => {
    setRefreshing(true);
    try {
      const summary = await call<RefreshSummary>("refresh_now");
      notify(t("toast.refreshStarted", { events: summary.eventRecords }));
      health.refresh();
      refreshBootstrap();
    } catch (error) {
      notify(errorMessage(error), "error");
    } finally {
      setRefreshing(false);
    }
  };

  const cycleTheme = () => {
    setMode(mode === "light" ? "dark" : mode === "dark" ? "system" : "light");
  };

  return (
    <header className="no-print sticky top-0 z-30 border-b border-line/80 bg-canvas/85 backdrop-blur-md">
      <div className="mx-auto flex w-full max-w-[1560px] flex-wrap items-center justify-between gap-3 px-4 py-3 sm:px-6 lg:px-8">
        <div className="flex min-w-0 items-center gap-2 text-xs text-muted">
          <span className="hidden sm:inline">{t("app.name")}</span>
          <ChevronRightIcon size={13} className="hidden sm:block rtl:rotate-180" />
          <span className="truncate font-semibold text-ink">{t(pageKeys[page])}</span>
        </div>

        <div className="flex flex-wrap items-center gap-2">
          <a
            href="#/health"
            className="inline-flex items-center gap-2 rounded-full border border-line bg-surface px-2.5 py-1 text-[0.7rem] text-muted transition-colors hover:border-line-strong hover:text-ink"
          >
            <span
              aria-hidden="true"
              className={`size-1.5 rounded-full ${
                hasError ? "bg-danger" : bootstrap.monitoringEnabled ? "bg-success" : "bg-warn"
              }`}
            />
            <span className="hidden sm:inline">
              {bootstrap.monitoringEnabled ? t("status.monitoring") : t("status.paused")}
            </span>
            <span className="numeric">
              {healthy}/{sources.length || "—"}
            </span>
          </a>

          <Badge tone="neutral" className="hidden md:inline-flex">
            {bootstrap.sysmonPresent ? t("app.sysmon") : t("app.snapshotMode")}
          </Badge>

          <Button
            size="sm"
            variant="secondary"
            onClick={refresh}
            loading={refreshing}
            icon={<RefreshIcon size={14} />}
          >
            <span className="hidden sm:inline">{t("common.refreshNow")}</span>
          </Button>

          <Button
            size="sm"
            variant="ghost"
            onClick={cycleTheme}
            aria-label={`${t("settings.theme")}: ${themeLabel}`}
            title={`${t("settings.theme")}: ${themeLabel}`}
            icon={
              mode === "dark" ? (
                <MoonIcon size={15} />
              ) : mode === "light" ? (
                <SunIcon size={15} />
              ) : (
                <span className="text-[0.62rem] font-bold">A</span>
              )
            }
          />

          <Button
            size="sm"
            variant="ghost"
            onClick={() => setLang(lang === "ar" ? "en" : "ar")}
            aria-label={t("settings.language")}
            title={t("settings.language")}
            icon={<LanguagesIcon size={15} />}
          >
            <span className="text-[0.68rem] font-bold">{lang === "ar" ? "EN" : "AR"}</span>
          </Button>
        </div>
      </div>
      {health.error ? (
        <p className="border-t border-danger/20 bg-danger-soft px-4 py-1.5 text-center text-[0.7rem] text-danger sm:px-6">
          {errorMessage(health.error)}
        </p>
      ) : null}
    </header>
  );
}
