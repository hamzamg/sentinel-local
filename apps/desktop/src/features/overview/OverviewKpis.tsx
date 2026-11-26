import {
  BellIcon,
  CalendarIcon,
  CpuIcon,
  DriveIcon,
  HeartIcon,
  NetworkIcon,
  PowerIcon,
  ServerIcon,
} from "../../components/icons";
import { StatCard } from "../../components/ui";
import { useI18n } from "../../i18n";
import { formatDateTime, formatNumber } from "../../lib/format";
import type { Overview } from "../../lib/types";

export function OverviewKpis({
  data,
  totalAlerts,
  activeSources,
}: {
  data: Overview;
  totalAlerts: number;
  activeSources: number;
}) {
  const { t, lang } = useI18n();
  return (
    <section
      aria-label={t("overview.coverage")}
      className="grid gap-3 sm:grid-cols-2 xl:grid-cols-4"
    >
      <StatCard
        label={t("overview.processes")}
        value={data.processCount}
        hint={t("overview.collected", { time: formatDateTime(data.collectedAt, lang) })}
        href="#/processes"
        icon={<CpuIcon size={17} />}
      />
      <StatCard
        label={t("overview.connections")}
        value={data.connectionCount}
        hint={`${formatNumber(data.listeningCount)} ${t("overview.listening").toLowerCase()}`}
        href="#/network"
        icon={<NetworkIcon size={17} />}
      />
      <StatCard
        label={t("overview.services")}
        value={data.serviceCount}
        hint={
          data.newServices > 0
            ? t("overview.newSinceBaseline", { count: data.newServices })
            : t("common.none")
        }
        href="#/services"
        icon={<ServerIcon size={17} />}
      />
      <StatCard
        label={t("overview.startup")}
        value={data.startupCount}
        hint={
          data.newStartupEntries > 0
            ? t("overview.newSinceBaseline", { count: data.newStartupEntries })
            : t("common.none")
        }
        href="#/startup"
        icon={<PowerIcon size={17} />}
      />
      <StatCard
        label={t("overview.tasks")}
        value={data.taskCount}
        hint={
          data.newTasks > 0
            ? t("overview.newSinceBaseline", { count: data.newTasks })
            : t("common.none")
        }
        href="#/tasks"
        icon={<CalendarIcon size={17} />}
      />
      <StatCard
        label={t("overview.drivers")}
        value={data.driverCount}
        hint={
          data.newDrivers > 0
            ? t("overview.newSinceBaseline", { count: data.newDrivers })
            : t("common.none")
        }
        href="#/drivers"
        icon={<DriveIcon size={17} />}
      />
      <StatCard
        label={t("overview.openAlerts")}
        value={totalAlerts}
        hint={t("overview.alertsBySeverity")}
        href="#/alerts"
        tone={data.alerts.critical + data.alerts.high > 0 ? "danger" : "neutral"}
        icon={<BellIcon size={17} />}
      />
      <StatCard
        label={t("overview.coverage")}
        value={`${activeSources}/${data.health.length || 0}`}
        hint={t("overview.healthySources", {
          healthy: activeSources,
          total: data.health.length,
        })}
        href="#/health"
        tone={activeSources < data.health.length ? "warn" : "accent"}
        icon={<HeartIcon size={17} />}
      />
    </section>
  );
}
