import { listen } from "@tauri-apps/api/event";
import { useEffect } from "react";
import { Shell } from "./app/Shell";
import { AboutPage } from "./features/about/AboutPage";
import { AlertsPage } from "./features/alerts/AlertsPage";
import { DriversPage } from "./features/drivers/DriversPage";
import { TimelinePage } from "./features/events/TimelinePage";
import { HealthPage } from "./features/health/HealthPage";
import { InvestigationsPage } from "./features/investigations/InvestigationsPage";
import { NetworkPage } from "./features/network/NetworkPage";
import { OverviewPage } from "./features/overview/OverviewPage";
import { ProcessesPage } from "./features/processes/ProcessesPage";
import { ReportsPage } from "./features/reports/ReportsPage";
import { ServicesPage } from "./features/services/ServicesPage";
import { SettingsPage } from "./features/settings/SettingsPage";
import { StartupPage } from "./features/startup/StartupPage";
import { TasksPage } from "./features/tasks/TasksPage";
import type { TranslationKey } from "./i18n";
import { useI18n } from "./i18n";
import { call } from "./lib/api";
import { navigate, useRoute } from "./lib/router";
import type { Page } from "./lib/types";

const titleKeys: Record<Page, TranslationKey> = {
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

export function App() {
  const route = useRoute();
  const { t } = useI18n();

  useEffect(() => {
    document.title = `${t(titleKeys[route.page])} · ${t("app.name")}`;
  }, [route.page, t]);

  useEffect(() => {
    const openPendingAlert = () => {
      void call<number | null>("take_pending_notification_alert")
        .then((alertId) => {
          if (alertId) {
            navigate("alerts", String(alertId));
          }
        })
        .catch(() => {
          // The backend may not be ready during early focus; the next focus
          // event retries without disturbing the current page.
        });
    };
    window.addEventListener("focus", openPendingAlert);
    return () => window.removeEventListener("focus", openPendingAlert);
  }, []);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    void listen<number>("notification-clicked", (event) => {
      if (event.payload) {
        navigate("alerts", String(event.payload));
      }
    })
      .then((dispose) => {
        unlisten = dispose;
      })
      .catch(() => {
        // Browser-only preview mode has no Tauri event bridge.
      });
    return () => unlisten?.();
  }, []);

  const content = (() => {
    switch (route.page) {
      case "processes":
        return <ProcessesPage />;
      case "network":
        return <NetworkPage />;
      case "services":
        return <ServicesPage />;
      case "startup":
        return <StartupPage />;
      case "tasks":
        return <TasksPage />;
      case "drivers":
        return <DriversPage />;
      case "timeline":
        return <TimelinePage />;
      case "alerts":
        return <AlertsPage alertId={route.id} />;
      case "investigations":
        return <InvestigationsPage />;
      case "reports":
        return <ReportsPage />;
      case "health":
        return <HealthPage />;
      case "settings":
        return <SettingsPage tab={route.id} />;
      case "about":
        return <AboutPage tab={route.id} />;
      default:
        return <OverviewPage />;
    }
  })();

  return <Shell page={route.page}>{content}</Shell>;
}
