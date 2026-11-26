import { LanguagesIcon, MoonIcon, SunIcon } from "../../../components/icons";
import { Button, Card } from "../../../components/ui";
import { useI18n } from "../../../i18n";
import { useTheme } from "../../../lib/theme";

export function AppearanceTab() {
  const { t, lang, setLang } = useI18n();
  const { mode, setMode } = useTheme();

  return (
    <div className="grid gap-4 xl:grid-cols-2">
      <Card title={t("settings.theme")} subtitle={t("settings.themeHint")}>
        <div className="flex flex-wrap items-center gap-2">
          <Button
            variant={mode === "light" ? "primary" : "secondary"}
            size="sm"
            icon={<SunIcon size={14} />}
            onClick={() => setMode("light")}
          >
            {t("settings.themeLight")}
          </Button>
          <Button
            variant={mode === "dark" ? "primary" : "secondary"}
            size="sm"
            icon={<MoonIcon size={14} />}
            onClick={() => setMode("dark")}
          >
            {t("settings.themeDark")}
          </Button>
          <Button
            variant={mode === "system" ? "primary" : "secondary"}
            size="sm"
            onClick={() => setMode("system")}
          >
            {t("settings.themeSystem")}
          </Button>
        </div>
      </Card>

      <Card title={t("settings.language")} subtitle={t("settings.languageHint")}>
        <div className="flex flex-wrap items-center gap-2">
          <Button
            variant={lang === "en" ? "primary" : "secondary"}
            size="sm"
            onClick={() => setLang("en")}
          >
            English
          </Button>
          <Button
            variant={lang === "ar" ? "primary" : "secondary"}
            size="sm"
            icon={<LanguagesIcon size={14} />}
            onClick={() => setLang("ar")}
          >
            العربية
          </Button>
        </div>
      </Card>
    </div>
  );
}
