import { useState } from "react";

import { useBootstrap } from "../../../components/Bootstrap";
import { FileTextIcon, InfoIcon } from "../../../components/icons";
import { useToast } from "../../../components/Toast";
import {
  Badge,
  Button,
  Card,
  ErrorState,
  LoadingBlock,
  Note,
  SeverityBadge,
  Switch,
} from "../../../components/ui";
import { useI18n } from "../../../i18n";
import { call, errorMessage } from "../../../lib/api";
import { usePoll } from "../../../lib/hooks";
import type { RuleSummary, Severity } from "../../../lib/types";

export function RulesTab() {
  const { t } = useI18n();
  const { notify } = useToast();
  const { bootstrap, refresh: refreshBootstrap } = useBootstrap();
  const rules = usePoll<RuleSummary[]>("get_rules", undefined, 30_000);
  const [ruleBusy, setRuleBusy] = useState<string | null>(null);
  const [reloading, setReloading] = useState(false);

  const reloadRules = async () => {
    setReloading(true);
    try {
      const count = await call<number>("reload_rules");
      notify(t("settings.rulesReloaded", { count }), "success");
      rules.refresh();
    } catch (error) {
      notify(errorMessage(error), "error");
    } finally {
      setReloading(false);
    }
  };

  const toggleRule = async (rule: RuleSummary) => {
    setRuleBusy(rule.id);
    try {
      const count = await call<number>("set_rule_enabled", {
        ruleId: rule.id,
        enabled: rule.enabled !== "true",
      });
      notify(t("settings.ruleToggled", { count }), "success");
      rules.refresh();
      refreshBootstrap();
    } catch (error) {
      notify(errorMessage(error), "error");
    } finally {
      setRuleBusy(null);
    }
  };

  return (
    <div className="space-y-4">
      <Card title={t("settings.rules")} subtitle={t("settings.rulesHint")}>
        <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
          <div className="flex items-center gap-2">
            <Badge tone="accent">
              {rules.data?.length ?? bootstrap.ruleCount} {t("common.items")}
            </Badge>
            <Badge tone="neutral">
              {(rules.data ?? []).filter((rule) => rule.enabled === "true").length}{" "}
              {t("settings.ruleEnabled")}
            </Badge>
          </div>
          <Button
            size="sm"
            variant="secondary"
            loading={reloading}
            icon={<FileTextIcon size={14} />}
            onClick={reloadRules}
          >
            {t("settings.reloadRules")}
          </Button>
        </div>

        <p className="mb-3 text-[0.7rem] leading-5 text-muted">{t("settings.ruleToggleHint")}</p>

        {rules.loading && !rules.data ? <LoadingBlock rows={6} /> : null}
        {rules.error ? (
          <ErrorState message={errorMessage(rules.error)} onRetry={rules.refresh} />
        ) : null}

        <div className="space-y-2">
          {(rules.data ?? []).map((rule) => {
            const severity = (rule.severity ?? "low") as Severity;
            const enabled = rule.enabled === "true";
            return (
              <div key={rule.id} className="rounded-xl border border-line bg-canvas/50 px-3 py-3">
                <div className="flex flex-wrap items-center gap-2">
                  <Badge tone="neutral">{rule.id}</Badge>
                  <SeverityBadge severity={severity} />
                  <span className="min-w-0 flex-1 truncate text-xs font-medium text-ink">
                    {rule.name}
                  </span>
                  <Switch
                    checked={enabled}
                    disabled={ruleBusy === rule.id}
                    label={`${rule.id} ${t("settings.ruleEnabled")}`}
                    onChange={() => void toggleRule(rule)}
                  />
                </div>
                <p className="mt-2 break-all font-mono text-[0.62rem] leading-5 text-muted">
                  <span className="me-1 uppercase tracking-wide text-ink/70">
                    {t("settings.rulePath")}:
                  </span>
                  {rule.path || "?"}
                </p>
              </div>
            );
          })}
        </div>
      </Card>

      <Note tone="info" icon={<InfoIcon size={16} />}>
        {t("settings.rulesNote")}
      </Note>
    </div>
  );
}
