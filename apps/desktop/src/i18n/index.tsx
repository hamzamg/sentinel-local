import type { ReactNode } from "react";
import { createContext, useCallback, useContext, useEffect, useMemo, useState } from "react";

import { ar } from "./ar";
import type { TranslationKey } from "./en";
import { en } from "./en";

export type Language = "en" | "ar";

type Vars = Record<string, string | number>;

interface I18nValue {
  lang: Language;
  setLang: (lang: Language) => void;
  t: (key: TranslationKey, vars?: Vars) => string;
  dir: "ltr" | "rtl";
  isRtl: boolean;
}

const I18nContext = createContext<I18nValue | null>(null);

function readLanguage(): Language {
  try {
    return localStorage.getItem("sentinel.language") === "ar" ? "ar" : "en";
  } catch {
    return "en";
  }
}

export function I18nProvider({ children }: { children: ReactNode }) {
  const [lang, setLangState] = useState<Language>(readLanguage);

  useEffect(() => {
    document.documentElement.lang = lang;
    document.documentElement.dir = lang === "ar" ? "rtl" : "ltr";
    try {
      localStorage.setItem("sentinel.language", lang);
    } catch {
      // Local storage can be unavailable in locked-down WebViews.
    }
  }, [lang]);

  const setLang = useCallback((value: Language) => setLangState(value), []);

  const t = useCallback(
    (key: TranslationKey, vars?: Vars) => {
      const dictionary = lang === "ar" ? ar : en;
      let value: string = dictionary[key] ?? key;
      if (vars) {
        for (const [name, replacement] of Object.entries(vars)) {
          value = value.replaceAll(`{${name}}`, String(replacement));
        }
      }
      return value;
    },
    [lang],
  );

  const value = useMemo<I18nValue>(
    () => ({
      lang,
      setLang,
      t,
      dir: lang === "ar" ? "rtl" : "ltr",
      isRtl: lang === "ar",
    }),
    [lang, setLang, t],
  );

  return <I18nContext.Provider value={value}>{children}</I18nContext.Provider>;
}

export function useI18n(): I18nValue {
  const context = useContext(I18nContext);
  if (!context) {
    throw new Error("useI18n must be used inside I18nProvider");
  }
  return context;
}

export function ruleTitleKey(ruleId: string): TranslationKey | null {
  const key = `rule.${ruleId}`;
  return Object.hasOwn(en, key) ? (key as TranslationKey) : null;
}

export function localizedRuleTitle(
  t: (key: TranslationKey) => string,
  ruleId: string,
  fallback: string,
): string {
  const key = ruleTitleKey(ruleId);
  return key ? t(key) : fallback;
}

export type { TranslationKey };
