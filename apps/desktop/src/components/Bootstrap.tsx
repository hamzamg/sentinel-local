import type { ReactNode } from "react";
import { createContext, useContext } from "react";
import { ShieldIcon } from "../components/icons";
import { Button, Spinner } from "../components/ui";
import { useI18n } from "../i18n";
import { errorMessage } from "../lib/api";
import { usePoll } from "../lib/hooks";
import type { Bootstrap } from "../lib/types";

interface BootstrapValue {
  bootstrap: Bootstrap;
  refresh: () => void;
}

const BootstrapContext = createContext<BootstrapValue | null>(null);

export function BootstrapProvider({ children }: { children: ReactNode }) {
  const bootstrap = usePoll<Bootstrap>("get_bootstrap", undefined, 30_000);
  const { t } = useI18n();

  if (bootstrap.loading && !bootstrap.data) {
    return (
      <div className="flex min-h-screen items-center justify-center px-6">
        <div className="panel flex max-w-sm flex-col items-center px-8 py-10 text-center">
          <div className="mb-5 flex size-14 items-center justify-center rounded-2xl bg-accent-soft text-accent">
            <ShieldIcon size={28} />
          </div>
          <p className="text-sm font-semibold text-ink">{t("app.loading")}</p>
          <p className="mt-2 text-xs leading-5 text-muted">{t("app.disclaimer")}</p>
          <div className="mt-5 text-accent">
            <Spinner className="size-5" />
          </div>
        </div>
      </div>
    );
  }

  if (!bootstrap.data) {
    return (
      <div className="flex min-h-screen items-center justify-center px-6">
        <div className="panel max-w-lg px-8 py-8">
          <p className="eyebrow">{t("app.name")}</p>
          <h1 className="display mt-2 text-2xl font-semibold text-ink">{t("app.loadError")}</h1>
          <p className="mt-3 text-sm leading-6 text-muted">{t("app.loadErrorHint")}</p>
          {bootstrap.error ? (
            <p className="mt-3 rounded-lg border border-danger/25 bg-danger-soft px-3 py-2 font-mono text-xs text-danger">
              {errorMessage(bootstrap.error)}
            </p>
          ) : null}
          <div className="mt-5">
            <Button variant="primary" onClick={bootstrap.refresh}>
              {t("app.retry")}
            </Button>
          </div>
        </div>
      </div>
    );
  }

  return (
    <BootstrapContext.Provider value={{ bootstrap: bootstrap.data, refresh: bootstrap.refresh }}>
      {children}
    </BootstrapContext.Provider>
  );
}

export function useBootstrap(): BootstrapValue {
  const context = useContext(BootstrapContext);
  if (!context) {
    throw new Error("useBootstrap must be used inside BootstrapProvider");
  }
  return context;
}
