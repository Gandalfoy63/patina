import { createBundles } from "@patina/ui";
import englishSource from "./en.ftl?raw";
import frenchSource from "./fr.ftl?raw";

export const BUNDLES = createBundles({ en: englishSource, fr: frenchSource });
