import type { ReactNode } from "react";

import { LockIcon } from "../../../components/icons";
import { Button, Card, Note } from "../../../components/ui";
import { useI18n } from "../../../i18n";
import { navigate } from "../../../lib/router";

function PolicyBlock({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section className="border-t border-line/70 pt-4 first:border-t-0 first:pt-0">
      <h3 className="text-sm font-semibold text-ink">{title}</h3>
      <div className="mt-1.5 space-y-2 text-[0.76rem] leading-6 text-muted">{children}</div>
    </section>
  );
}

export function PrivacyTab() {
  const { t } = useI18n();

  return (
    <div className="grid gap-4 xl:grid-cols-12">
      <Card
        className="xl:col-span-8"
        title={t("about.privacyTitle")}
        subtitle={t("about.privacyIntro")}
      >
        <div className="space-y-4">
          <PolicyBlock title={t("about.privacyLocalTitle")}>
            <p>{t("about.privacyLocalBody")}</p>
          </PolicyBlock>

          <PolicyBlock title={t("about.privacyScopeTitle")}>
            <p>{t("about.privacyScopeBody")}</p>
          </PolicyBlock>

          <PolicyBlock title={t("about.privacyStoredTitle")}>
            <p>{t("about.privacyStoredBody")}</p>
            <ul className="list-disc space-y-1 ps-5">
              <li>{t("about.privacyStoredItem1")}</li>
              <li>{t("about.privacyStoredItem2")}</li>
              <li>{t("about.privacyStoredItem3")}</li>
              <li>{t("about.privacyStoredItem4")}</li>
              <li>{t("about.privacyStoredItem5")}</li>
            </ul>
          </PolicyBlock>

          <PolicyBlock title={t("about.privacyRedactionTitle")}>
            <p>{t("about.privacyRedactionBody")}</p>
          </PolicyBlock>

          <PolicyBlock title={t("about.privacyRetentionTitle")}>
            <p>{t("about.privacyRetentionBody")}</p>
          </PolicyBlock>

          <PolicyBlock title={t("about.privacyBackupsTitle")}>
            <p>{t("about.privacyBackupsBody")}</p>
          </PolicyBlock>

          <PolicyBlock title={t("about.privacyNoNetworkTitle")}>
            <p>{t("about.privacyNoNetworkBody")}</p>
          </PolicyBlock>

          <PolicyBlock title={t("about.privacySecurityTitle")}>
            <p>{t("about.privacySecurityBody")}</p>
          </PolicyBlock>

          <PolicyBlock title={t("about.privacyRightsTitle")}>
            <p>{t("about.privacyRightsBody")}</p>
          </PolicyBlock>

          <PolicyBlock title={t("about.privacyControlTitle")}>
            <p>{t("about.privacyControlBody")}</p>
          </PolicyBlock>
        </div>
      </Card>

      <div className="space-y-4 xl:col-span-4">
        <Note tone="info" icon={<LockIcon size={16} />}>
          {t("about.privacyShort")}
        </Note>
        <Card title={t("about.privacyActions")}>
          <div className="flex flex-col gap-2">
            <Button size="sm" variant="secondary" onClick={() => navigate("settings", "data")}>
              {t("about.openDataSettings")}
            </Button>
            <Button size="sm" variant="ghost" onClick={() => navigate("about", "terms")}>
              {t("about.openTerms")}
            </Button>
          </div>
        </Card>
        <Card title={t("about.privacyContactTitle")}>
          <p className="text-[0.72rem] leading-6 text-muted">{t("about.privacyContactBody")}</p>
        </Card>
        <Card title={t("about.privacyEffective")}>
          <p className="text-[0.72rem] leading-6 text-muted">{t("about.privacyEffectiveBody")}</p>
        </Card>
      </div>
    </div>
  );
}
