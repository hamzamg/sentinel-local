import type { ReactNode } from "react";

import { useI18n } from "../i18n";
import type { Page } from "../lib/types";
import { Sidebar } from "./Sidebar";
import { Topbar } from "./Topbar";

export function Shell({ page, children }: { page: Page; children: ReactNode }) {
  const { t } = useI18n();
  return (
    <div className="min-h-screen lg:flex">
      <a
        href="#main"
        className="sr-only focus:not-sr-only focus:fixed focus:start-4 focus:top-4 focus:z-[60] focus:rounded-lg focus:bg-accent focus:px-4 focus:py-2 focus:text-sm focus:font-semibold focus:text-on-accent"
      >
        {t("app.skipToContent")}
      </a>
      <Sidebar page={page} />
      <div className="flex min-w-0 flex-1 flex-col">
        <Topbar page={page} />
        <main id="main" className="mx-auto w-full max-w-[1560px] flex-1 px-4 py-6 sm:px-6 lg:px-8">
          {children}
        </main>
        <footer className="mx-auto flex w-full max-w-[1560px] flex-wrap items-center justify-between gap-2 border-t border-line/70 px-4 py-4 text-[0.7rem] text-muted sm:px-6 lg:px-8">
          <span>{t("app.disclaimer")}</span>
          <span className="inline-flex items-center gap-2">
            <span>{t("app.readOnly")}</span>
            <span aria-hidden="true">·</span>
            <span>{t("app.localOnly")}</span>
          </span>
        </footer>
      </div>
    </div>
  );
}
