// Words on the screen. The English text is its own key: t("Add a drive").
// scripts/strings.mjs collects every one into locales/en.json; to translate, copy that file and list it here.
import en from "../locales/en.json";

const catalogs: Record<string, Record<string, string>> = { en };
const lang = typeof navigator === "undefined" ? "en" : navigator.language;
export const locale = catalogs[lang] ? lang : catalogs[lang.split("-")[0]] ? lang.split("-")[0] : "en";
/** Dates and numbers follow the person's own region, also when the words are English. */
export const region = lang || "en-US";

export function t(text: string, vars: Record<string, string | number> = {}): string {
  return (catalogs[locale][text] ?? text).replace(/\{(\w+)\}/g, (_, k: string) => k in vars ? String(vars[k]) : `{${k}}`);
}
