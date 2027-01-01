// Turning numbers and drives into words.
import { region, t } from "./i18n";
import { S } from "./state.svelte";
import type { Trip } from "./types";

const KM = 1.609344;
export const km = () => S.set.units === "km";
export const unit = () => (km() ? t("km") : t("miles"));
export const toU = (mi: number) => (km() ? mi * KM : mi);
export const num = (n: number, d = 0) => n.toLocaleString(region, { minimumFractionDigits: d, maximumFractionDigits: d });
export const dist = (mi: number) => `${num(toU(mi), 1)} ${unit()}`;
export const v1 = (mi: number) => +toU(mi).toFixed(1);
export const cash = (v: number, c = S.set.cur) => {
  try { return new Intl.NumberFormat(region, { style: "currency", currency: c }).format(v); } catch { return `${v.toFixed(2)} ${c}`; }
};
export const drives = (n: number) => t(n === 1 ? "{n} drive" : "{n} drives", { n: num(n) });
export const nPlaces = (n: number) => t(n === 1 ? "{n} place" : "{n} places", { n: num(n) });
export const guessNote = () => t("Money amounts are a guess, not exact. Your company decides the final amount.");

type Side = "from" | "to";
type Names = Partial<Record<`${Side}Name`, string | null> & Record<`${Side}Hide`, number> & Record<`${Side}Type`, string>>;
/** A private place never shows its name. */
export const place = (v: Names, side: Side) => (v[`${side}Hide`] ? (v[`${side}Type`] === "Home" || v[`${side}Name`] === "Home" ? t("Home") : t("Private place")) : v[`${side}Name`] || t("Unknown place"));
export const trip = (v: Names) => t("{a} to {b}", { a: place(v, "from"), b: place(v, "to") });

export const kindName = (k: string) => (k === "toWork" ? t("Home to work") : k === "toHome" ? t("Work to home") : S.set.kinds.find((x) => x.id === k)?.name ?? t("Not sorted yet"));
export const whyText = (w: string) => ({ ask: t("Needs an answer"), off: t("You turned it off"), late: t("Outside work hours"), place: t("Place is not counted") })[w] ?? kindName(w.replace("kind:", ""));
export const HOW: Record<string, string> = { auto: t("Auto"), manual: t("By hand"), odometer: t("From dashboard"), import: t("From a file") };
export const how = (v: Pick<Trip, "src" | "edited">) => (v.edited ? t("{how}, then changed", { how: HOW[v.src] }) : HOW[v.src]);
export const line = (v: Pick<Trip, "num" | "src" | "edited" | "ticket" | "sent">) => [v.num, how(v), v.ticket && t("Ticket {x}", { x: v.ticket }), v.sent && t("Sent")].filter(Boolean).join(", ");
/** Each company keeps its own color; the letters say the same thing without color. */
export const hue = (id: number) => Math.max(0, S.companies.findIndex((c) => c.id === id)) % 6;

export const TYPES = ["Client", "Job site", "Office", "Warehouse", "Supplier", "Parking", "Home", "Other"];
const TYPE_TEXT: Record<string, string> = { Client: t("Client"), "Job site": t("Job site"), Office: t("Office"), Warehouse: t("Warehouse"), Supplier: t("Supplier"), Parking: t("Parking"), Home: t("Home"), Other: t("Other") };
export const typeName = (x: string) => TYPE_TEXT[x] ?? x;
export const CATS: [string, string][] = [["parking", t("Parking")], ["toll", t("Tolls")], ["fuel", t("Fuel")], ["charge", t("EV charging")], ["food", t("Meals")], ["other", t("Other")]];
export const RATES: [string, string][] = [["us", t("United States")], ["uk", t("United Kingdom")], ["ca", t("Canada")], ["au", t("Australia")], ["custom", t("Somewhere else, or my own rate")]];
export const RATE_CUR: Record<string, { cur: string; units: "mi" | "km" }> = { us: { cur: "USD", units: "mi" }, uk: { cur: "GBP", units: "mi" }, ca: { cur: "CAD", units: "km" }, au: { cur: "AUD", units: "km" } };
export const rateSay = () => {
  const r = S.rate, v = new Intl.NumberFormat(region, { style: "currency", currency: r.cur, minimumFractionDigits: 2, maximumFractionDigits: 3 }).format(r.v);
  return r.km ? t("{v} for each kilometer", { v }) : t("{v} for each mile", { v });
};

const TOP = ["USD", "EUR", "GBP", "CAD", "AUD", "MXN"];
let list: [string, string][] | undefined;
export function currencies(): [string, string][] {
  if (list) return list;
  let codes = TOP;
  try { codes = Intl.supportedValuesOf("currency"); } catch { /* old system: the common ones */ }
  const names = new Intl.DisplayNames(region, { type: "currency" });
  return (list = [...TOP, ...codes.filter((c) => !TOP.includes(c))].map((c) => [c, `${names.of(c) ?? c} (${c})`]));
}
/** A number someone typed, with a dot or a comma. */
export const val = (x: unknown) => Number(String(x ?? "").trim().replace(/[, ](?=\d{3}(\D|$))/g, "").replace(",", ".")) || 0;
/** Does a drive for this reason go into the total? */
export const counts = (kind: string, fromHome: boolean) => (kind === "commute" ? (fromHome ? S.set.toWork : S.set.toHome) : S.set.kinds.find((k) => k.id === kind)?.pay !== false);
