import { ScaleIcon } from "../../../components/icons";
import { Button, Card, Note } from "../../../components/ui";
import { useI18n } from "../../../i18n";
import { navigate } from "../../../lib/router";

export function TermsTab() {
  const { t } = useI18n();

  const sections = [
    ["about.termsLicenseTitle", "about.termsLicenseBody"],
    ["about.termsAsIsTitle", "about.termsAsIsBody"],
    ["about.termsNoWarrantyTitle", "about.termsNoWarrantyBody"],
    ["about.termsLiabilityTitle", "about.termsLiabilityBody"],
    ["about.termsNotProofTitle", "about.termsNotProofBody"],
    ["about.termsResponsibilityTitle", "about.termsResponsibilityBody"],
    ["about.termsAcceptableTitle", "about.termsAcceptableBody"],
    ["about.termsChangesTitle", "about.termsChangesBody"],
  ] as const;

  return (
    <div className="grid gap-4 xl:grid-cols-12">
      <Card
        className="xl:col-span-8"
        title={t("about.termsTitle")}
        subtitle={t("about.termsIntro")}
      >
        <div className="space-y-4">
          {sections.map(([title, body], index) => (
            <section
              key={title}
              className="border-t border-line/70 pt-4 first:border-t-0 first:pt-0"
            >
              <h3 className="flex items-start gap-2 text-sm font-semibold text-ink">
                <span className="mt-0.5 flex size-5 shrink-0 items-center justify-center rounded-md bg-canvas text-[0.62rem] text-muted">
                  {index + 1}
                </span>
                {t(title)}
              </h3>
              <p className="mt-1.5 ps-7 text-[0.76rem] leading-6 text-muted">{t(body)}</p>
            </section>
          ))}
        </div>
      </Card>

      <div className="space-y-4 xl:col-span-4">
        <Note tone="info" icon={<ScaleIcon size={16} />}>
          {t("about.termsNotice")}
        </Note>
        <Card title={t("about.termsPrivacyTitle")}>
          <p className="text-[0.72rem] leading-6 text-muted">{t("about.termsPrivacyBody")}</p>
          <Button
            className="mt-3"
            size="sm"
            variant="secondary"
            onClick={() => navigate("about", "privacy")}
          >
            {t("about.openPrivacy")}
          </Button>
        </Card>
        <Card title={t("about.termsEffective")}>
          <p className="text-[0.72rem] leading-6 text-muted">{t("about.termsEffectiveBody")}</p>
        </Card>
      </div>
    </div>
  );
}
