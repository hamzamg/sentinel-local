import { useState } from "react";

import { useToast } from "../../components/Toast";
import { useI18n } from "../../i18n";
import { call, errorMessage } from "../../lib/api";

export function useRestartAsAdmin() {
  const { t } = useI18n();
  const { notify } = useToast();
  const [restarting, setRestarting] = useState(false);

  const restart = async () => {
    setRestarting(true);
    try {
      await call("restart_as_admin");
      notify(t("settings.coverage.restarting"), "info");
    } catch (error) {
      notify(errorMessage(error), "error");
    } finally {
      setRestarting(false);
    }
  };

  return { restart, restarting };
}
