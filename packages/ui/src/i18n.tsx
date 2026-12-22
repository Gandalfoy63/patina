import { FluentBundle, FluentResource, type FluentVariable } from "@fluent/bundle";
import { createContext, type ReactNode, useContext, useMemo } from "react";

export type Locale = "en" | "fr";
/** A language setting: a locale, or the operating system's. */
export type LanguageChoice = Locale | "system";
export type TranslateArgs = Record<string, FluentVariable>;
export type Translate = (id: string, args?: TranslateArgs) => string;
export type I18nValue = { locale: Locale; t: Translate };
/** An app's strings, built once at load from its English and French sources. */
export type Bundles = Record<Locale, FluentBundle>;

/** The UI locale for a language setting, following the OS when set to system. */
export function resolveLocale(language: LanguageChoice): Locale {
  if (language !== "system") return language;
  const preferred = navigator.languages.find((tag) => tag.startsWith("fr") || tag.startsWith("en"));
  return preferred?.startsWith("fr") ? "fr" : "en";
}

function createBundle(locale: Locale, source: string): FluentBundle {
  const bundle = new FluentBundle(locale, { useIsolating: false });
  const errors = bundle.addResource(new FluentResource(source));
  for (const error of errors) console.error(`Fluent ${locale}:`, error);
  return bundle;
}

export function createBundles(sources: Record<Locale, string>): Bundles {
  return { en: createBundle("en", sources.en), fr: createBundle("fr", sources.fr) };
}

function format(bundle: FluentBundle, id: string, args?: TranslateArgs): string | null {
  const message = bundle.getMessage(id);
  if (!message?.value) return null;
  return bundle.formatPattern(message.value, args);
}

const I18nContext = createContext<I18nValue | null>(null);

/** A missing French string falls back to English, a missing English one to its id. */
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
    const t: Translate = (id, args) =>
      format(bundles[locale], id, args) ?? format(bundles.en, id, args) ?? id;
    return { locale, t };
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
