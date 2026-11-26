import { BookOpenIcon, KeyIcon, LockIcon, ScaleIcon, ShieldIcon } from "../../components/icons";
import { Tabs } from "../../components/Tabs";
import { Button, PageHeader } from "../../components/ui";
import type { TranslationKey } from "../../i18n";
import { useI18n } from "../../i18n";
import { navigate } from "../../lib/router";
import { AboutAppTab } from "./tabs/AboutAppTab";
import { AdminGuideTab } from "./tabs/AdminGuideTab";
import { PrivacyTab } from "./tabs/PrivacyTab";
import { TermsTab } from "./tabs/TermsTab";

type AboutTabId = "app" | "privacy" | "terms" | "admin";

const tabs: Array<{
  id: AboutTabId;
  labelKey: TranslationKey;
  icon: (props: { size?: number }) => React.ReactNode;
}> = [
  { id: "app", labelKey: "about.tab.app", icon: ShieldIcon },
  { id: "privacy", labelKey: "about.tab.privacy", icon: LockIcon },
  { id: "terms", labelKey: "about.tab.terms", icon: ScaleIcon },
  { id: "admin", labelKey: "about.tab.admin", icon: KeyIcon },
];

export function AboutPage({ tab }: { tab?: string }) {
  const { t } = useI18n();
  const activeTab = (tabs.find((entry) => entry.id === tab)?.id ?? "app") as AboutTabId;

  return (
    <div className="space-y-5">
      <PageHeader
        eyebrow={t("nav.help")}
        title={t("about.title")}
        description={t("about.subtitle")}
        actions={
          <Button
            variant="secondary"
            size="sm"
            icon={<BookOpenIcon size={14} />}
            onClick={() =>
              activeTab === "admin" ? navigate("settings", "coverage") : navigate("about", "admin")
            }
          >
            {activeTab === "admin" ? t("about.openCoverage") : t("about.openAdminGuide")}
          </Button>
        }
      />

      <Tabs
        tabs={tabs.map((entry) => ({
          id: entry.id,
          label: t(entry.labelKey),
          icon: <entry.icon size={14} />,
        }))}
        active={activeTab}
        onChange={(id) => navigate("about", id)}
        ariaLabel={t("about.title")}
        panelIdPrefix="about"
      />

      <div
        id={`about-panel-${activeTab}`}
        role="tabpanel"
        aria-label={t(tabs.find((entry) => entry.id === activeTab)?.labelKey ?? "about.title")}
        className="space-y-4"
      >
        {activeTab === "app" ? <AboutAppTab /> : null}
        {activeTab === "privacy" ? <PrivacyTab /> : null}
        {activeTab === "terms" ? <TermsTab /> : null}
        {activeTab === "admin" ? <AdminGuideTab /> : null}
      </div>
    </div>
  );
}
