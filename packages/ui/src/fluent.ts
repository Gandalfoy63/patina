import { FluentBundle, FluentResource, type FluentVariable } from "@fluent/bundle";

export type Locale = "en" | "fr";
export const LOCALES: readonly Locale[] = ["en", "fr"];
export type TranslateArgs = Record<string, FluentVariable>;
export type Translate = (id: string, args?: TranslateArgs) => string;
/** An app's strings, built once at load from its English and French sources. */
export type Bundles = Record<Locale, FluentBundle>;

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

/** A missing French string falls back to English, a missing English one to its id. */
export function translator(bundles: Bundles, locale: Locale): Translate {
  return (id, args) => format(bundles[locale], id, args) ?? format(bundles.en, id, args) ?? id;
}
