import { createContext, type ReactNode, useContext, useMemo } from "react";
import { type Bundles, type Locale, type Translate, translator } from "./fluent";

export type { Bundles, Locale, Translate, TranslateArgs } from "./fluent";
export { createBundles } from "./fluent";

/** A language setting: a locale, or the operating system's. */
export type LanguageChoice = Locale | "system";
export type I18nValue = { locale: Locale; t: Translate };

/** The UI locale for a language setting, following the OS when set to system. */
export function resolveLocale(language: LanguageChoice): Locale {
  if (language !== "system") return language;
  const preferred = navigator.languages.find((tag) => tag.startsWith("fr") || tag.startsWith("en"));
  return preferred?.startsWith("fr") ? "fr" : "en";
}

const I18nContext = createContext<I18nValue | null>(null);

export function I18nProvider({
  bundles,
  language,
  children,
}: {
  bundles: Bundles;
  language: LanguageChoice;
  children: ReactNode;
}) {
  const value = useMemo<I18nValue>(() => {
    const locale = resolveLocale(language);
    return { locale, t: translator(bundles, locale) };
  }, [bundles, language]);
  document.documentElement.lang = value.locale;
  return <I18nContext value={value}>{children}</I18nContext>;
}

export function useI18n(): I18nValue {
  const value = useContext(I18nContext);
  if (!value) throw new Error("useI18n is used outside I18nProvider.");
  return value;
}

export const useT = (): Translate => useI18n().t;
