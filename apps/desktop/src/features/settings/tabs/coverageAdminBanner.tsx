import { ShieldIcon } from "../../../components/icons";
import { Badge, Button } from "../../../components/ui";
import { useI18n } from "../../../i18n";

export function CoverageAdminBanner({
  isAdmin,
  restarting,
  onRestart,
}: {
  isAdmin: boolean;
  restarting: boolean;
  onRestart: () => void;
}) {
  const { t } = useI18n();
  return (
    <div className="flex flex-wrap items-center justify-between gap-3 rounded-2xl border border-accent/20 bg-accent-soft/30 px-4 py-4">
      <div className="flex min-w-0 items-start gap-3">
        <div className="flex size-10 shrink-0 items-center justify-center rounded-xl border border-accent/20 bg-surface text-accent">
          <ShieldIcon size={20} />
        </div>
        <div>
          <p className="text-sm font-semibold text-ink">{t("settings.coverage.admin")}</p>
          <p className="mt-0.5 max-w-xl text-[0.7rem] leading-5 text-muted">
            {t("settings.coverage.restartAdminHint")}
          </p>
        </div>
      </div>
      <div className="flex flex-wrap items-center gap-2">
        <Badge tone={isAdmin ? "success" : "warn"}>
          {isAdmin ? t("settings.coverage.adminOn") : t("settings.coverage.adminOff")}
        </Badge>
        <Button
          size="sm"
          variant={isAdmin ? "secondary" : "primary"}
          loading={restarting}
          disabled={isAdmin}
          icon={<ShieldIcon size={14} />}
          onClick={onRestart}
        >
          {isAdmin ? t("settings.coverage.alreadyAdmin") : t("settings.coverage.restartAdmin")}
        </Button>
      </div>
    </div>
  );
}
