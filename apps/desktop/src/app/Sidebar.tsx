import { useEffect, useState } from "react";

import { useBootstrap } from "../components/Bootstrap";
import {
  BellIcon,
  BookOpenIcon,
  CalendarIcon,
  CheckCircleIcon,
  ChevronLeftIcon,
  CpuIcon,
  DashboardIcon,
  DriveIcon,
  FileTextIcon,
  HeartIcon,
  NetworkIcon,
  PowerIcon,
  PulseIcon,
  ServerIcon,
  SettingsIcon,
  ShieldIcon,
} from "../components/icons";
import { Badge, Tooltip } from "../components/ui";
import type { TranslationKey } from "../i18n";
import { useI18n } from "../i18n";
import { classNames } from "../lib/format";
import { navigate } from "../lib/router";
import type { Page } from "../lib/types";

interface NavItem {
  page: Page;
  labelKey: TranslationKey;
  icon: (props: { size?: number }) => React.ReactNode;
}

const groups: Array<{ labelKey: TranslationKey; items: NavItem[] }> = [
  {
    labelKey: "nav.monitor",
    items: [
      { page: "overview", labelKey: "nav.overview", icon: DashboardIcon },
      { page: "processes", labelKey: "nav.processes", icon: CpuIcon },
      { page: "network", labelKey: "nav.network", icon: NetworkIcon },
      { page: "services", labelKey: "nav.services", icon: ServerIcon },
      { page: "startup", labelKey: "nav.startup", icon: PowerIcon },
      { page: "tasks", labelKey: "nav.tasks", icon: CalendarIcon },
      { page: "drivers", labelKey: "nav.drivers", icon: DriveIcon },
      { page: "timeline", labelKey: "nav.timeline", icon: PulseIcon },
    ],
  },
  {
    labelKey: "nav.respond",
    items: [
      { page: "alerts", labelKey: "nav.alerts", icon: BellIcon },
      { page: "investigations", labelKey: "nav.investigations", icon: FileTextIcon },
    ],
  },
  {
    labelKey: "nav.evidence",
    items: [
      { page: "reports", labelKey: "nav.reports", icon: FileTextIcon },
      { page: "health", labelKey: "nav.health", icon: HeartIcon },
      { page: "settings", labelKey: "nav.settings", icon: SettingsIcon },
      { page: "about", labelKey: "nav.about", icon: BookOpenIcon },
    ],
  },
];

const SIDEBAR_KEY = "sentinel.sidebar.collapsed";

function readCollapsed(): boolean {
  try {
    return localStorage.getItem(SIDEBAR_KEY) === "true";
  } catch {
    return false;
  }
}

export function Sidebar({ page }: { page: Page }) {
  const { t } = useI18n();
  const { bootstrap } = useBootstrap();
  const [collapsed, setCollapsed] = useState(readCollapsed);
  const unreviewed = bootstrap.baseline?.unreviewedCount ?? 0;

  useEffect(() => {
    try {
      localStorage.setItem(SIDEBAR_KEY, collapsed ? "true" : "false");
    } catch {
      // Local storage can be unavailable in locked-down WebViews.
    }
  }, [collapsed]);

  return (
    <aside
      className={classNames(
        "no-print relative border-b border-sidebar-line bg-sidebar text-sidebar-ink transition-[width] duration-200 lg:sticky lg:top-0 lg:flex lg:h-screen lg:shrink-0 lg:flex-col lg:border-b-0 lg:border-e",
        collapsed ? "lg:w-[76px]" : "lg:w-[270px]",
      )}
    >
      <div
        className={classNames(
          "flex shrink-0 items-center gap-3 px-4 py-3.5 lg:py-4",
          collapsed ? "lg:justify-center lg:px-3" : "lg:px-5",
        )}
      >
        <div className="flex size-10 shrink-0 items-center justify-center rounded-xl border border-sidebar-line bg-white/5 text-accent">
          <ShieldIcon size={22} />
        </div>
        <div className={classNames("min-w-0", collapsed && "lg:hidden")}>
          <p className="truncate text-sm font-semibold tracking-tight text-sidebar-ink">
            {t("app.name")}
          </p>
          <p className="truncate text-[0.68rem] text-sidebar-muted">{t("app.subtitle")}</p>
        </div>
        <span className={classNames("ms-auto hidden shrink-0", !collapsed && "lg:inline-flex")}>
          <Badge tone="accent">{t("app.readOnly")}</Badge>
        </span>
      </div>

      <button
        type="button"
        aria-label={collapsed ? t("nav.expandSidebar") : t("nav.collapseSidebar")}
        aria-expanded={!collapsed}
        onClick={() => setCollapsed((value) => !value)}
        className="absolute -end-4 top-1/2 z-20 hidden size-7 -translate-y-1/2 items-center justify-center rounded-full border border-sidebar-line bg-sidebar text-sidebar-muted shadow-float transition-colors hover:text-sidebar-ink focus:outline-none focus:ring-2 focus:ring-accent/40 lg:inline-flex"
      >
        <ChevronLeftIcon
          size={14}
          className={collapsed ? "rotate-180 rtl:rotate-0" : "rtl:rotate-180"}
        />
      </button>

      <nav
        aria-label={t("nav.primary")}
        className={classNames(
          "flex gap-1 overflow-x-auto px-3 pb-3 lg:block lg:min-h-0 lg:flex-1 lg:overflow-x-hidden lg:overflow-y-auto lg:px-3 lg:pb-3",
          collapsed ? "lg:space-y-1" : "lg:space-y-3",
        )}
      >
        {groups.map((group) => (
          <div key={group.labelKey} className="contents lg:block">
            <p
              className={classNames(
                "mb-1.5 hidden px-2 text-[0.62rem] font-bold uppercase tracking-[0.18em] text-sidebar-muted/70 lg:block",
                collapsed && "lg:hidden",
              )}
            >
              {t(group.labelKey)}
            </p>
            <div
              className={classNames(
                "flex gap-1 lg:block",
                collapsed ? "lg:space-y-1" : "lg:space-y-0.5",
              )}
            >
              {group.items.map((item) => {
                const Icon = item.icon;
                const active = page === item.page;
                const link = (
                  <a
                    key={item.page}
                    href={`#/${item.page}`}
                    aria-current={active ? "page" : undefined}
                    aria-label={collapsed ? t(item.labelKey) : undefined}
                    className={classNames(
                      "nav-link shrink-0 whitespace-nowrap",
                      collapsed && "lg:mx-auto lg:size-9 lg:justify-center lg:gap-0 lg:px-0",
                    )}
                    onClick={(event) => {
                      if (event.metaKey || event.ctrlKey || event.shiftKey) {
                        return;
                      }
                      event.preventDefault();
                      navigate(item.page);
                    }}
                  >
                    <Icon size={collapsed ? 18 : 16} />
                    <span className={collapsed ? "lg:hidden" : undefined}>{t(item.labelKey)}</span>
                  </a>
                );
                return collapsed ? (
                  <Tooltip key={item.page} label={t(item.labelKey)} className="shrink-0 lg:w-full">
                    {link}
                  </Tooltip>
                ) : (
                  link
                );
              })}
            </div>
          </div>
        ))}
      </nav>

      <div
        className={classNames(
          "hidden shrink-0 border-t border-sidebar-line/70 px-4 py-3 lg:block",
          collapsed && "lg:px-3",
        )}
      >
        {collapsed ? (
          <Tooltip label={t("settings.baselineReview")} className="w-full">
            <button
              type="button"
              aria-label={t("settings.baselineReview")}
              onClick={() => navigate("settings", "baseline")}
              className="relative mx-auto flex size-9 items-center justify-center rounded-xl border border-sidebar-line bg-white/[0.035] text-sidebar-muted transition-colors hover:bg-white/[0.06] hover:text-sidebar-ink"
            >
              <CheckCircleIcon size={17} />
              {unreviewed > 0 ? (
                <span
                  className="absolute end-1.5 top-1.5 size-1.5 rounded-full bg-warn"
                  aria-hidden="true"
                />
              ) : null}
            </button>
          </Tooltip>
        ) : (
          <button
            type="button"
            onClick={() => navigate("settings", "baseline")}
            className="block w-full rounded-xl border border-sidebar-line bg-white/[0.035] px-3 py-2.5 text-start transition-colors hover:bg-white/[0.06]"
          >
            <div className="flex items-center justify-between gap-2">
              <p className="text-[0.64rem] font-semibold uppercase tracking-[0.12em] text-sidebar-muted">
                {t("overview.baseline")}
              </p>
              <span
                className={`size-2 rounded-full ${unreviewed > 0 ? "bg-warn" : "bg-success"}`}
                aria-hidden="true"
              />
            </div>
            <p className="mt-1 text-[0.74rem] leading-5 text-sidebar-ink">
              {bootstrap.baseline
                ? `v${bootstrap.baseline.version} · ${t("overview.unreviewed", {
                    count: bootstrap.baseline.unreviewedCount,
                  })}`
                : t("settings.noBaseline")}
            </p>
          </button>
        )}
        <p
          className={classNames(
            "mt-2 px-1 text-[0.62rem] leading-5 text-sidebar-muted/75",
            collapsed && "lg:hidden",
          )}
        >
          {t("app.noNetworkEgress")} · {t("app.localOnly")}
        </p>
      </div>
    </aside>
  );
}
