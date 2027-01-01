// When to remind someone to send their miles, and what to say.
import { android, call, inApp, shell } from "./core";
import { at, between, clockMs, iso, say, today } from "./dates";
import { cash, num, unit, v1 } from "./fmt";
import { region, t } from "./i18n";
import { S } from "./state.svelte";
import type { Reminders } from "./types";

export const WD = Array.from({ length: 7 }, (_, i) => new Date(2026, 1, 1 + i).toLocaleDateString(region, { weekday: "long" }));
export const OFTEN: [string, string][] = [["day", t("Every day I drive")], ["week", t("Every week")], ["two", t("Every 2 weeks")], ["month", t("Every month")], ["quarter", t("Every 3 months")], ["year", t("Every year")], ["", t("Never")]];
export const MDAY: [string, string][] = [["end", t("The last day")], ["work", t("The last work day")], ["start", t("The first day")], ...Array.from({ length: 27 }, (_, i): [string, string] => [String(i + 2), t("Day {n}", { n: i + 2 })])];
/** [words, first number] */
export const ALSO: Record<string, [string, number?]> = {
  fresh: [t("After I go somewhere new")], far: [t("After a drive longer than {n} {unit}"), 60], cost: [t("After I pay for parking or a toll")],
  miles: [t("When I reach {n} {unit}"), 300], count: [t("When I reach {n} drives"), 20], amount: [t("When I am owed {cash}"), 250], old: [t("When a drive is {n} days old and not sent"), 30], unsorted: [t("When {n} drives need an answer"), 3],
  payroll: [t("{n} days before the month ends"), 2], odo: [t("On January 1, for my dashboard number")],
};
export const GROUPS: [string, string[]][] = [[t("After a drive"), ["fresh", "far", "cost"]], [t("When it adds up"), ["miles", "count", "amount", "old", "unsorted"]], [t("Other"), ["payroll", "odo"]]];
export const alsoText = (k: string, n = S.set.rem.also[k] ?? ALSO[k][1] ?? 1) => ALSO[k][0].replace("{n}", num(n)).replace("{unit}", unit()).replace("{cash}", cash(n).replace(/[.,]00(?!\d)/, ""));

/** The next moment the main reminder goes off, or 0. `first` is the Sunday-based week the two-week rhythm counts from. */
export function next(r: Reminders, now = new Date()): number {
  const [h, m] = (r.time || "19:00").split(":").map(Number), Y = now.getFullYear(), M = now.getMonth();
  const ok = (l: Date[]) => l.map((d) => new Date(d.getFullYear(), d.getMonth(), d.getDate(), h, m).getTime()).find((x) => x > now.getTime()) ?? 0;
  const soon = Array.from({ length: 15 }, (_, i) => new Date(Y, M, now.getDate() + i));
  const week = (d: Date) => Math.floor((Date.UTC(d.getFullYear(), d.getMonth(), d.getDate()) / 864e5 + 4) / 7);
  const last = (y: number, mo: number, work = false) => { const d = new Date(y, mo + 1, 0); while (work && [0, 6].includes(d.getDay())) d.setDate(d.getDate() - 1); return d; };
  switch (r.often) {
    case "day": return ok(soon);
    case "week": return ok(soon.filter((d) => d.getDay() === r.day));
    case "two": return ok(soon.filter((d) => d.getDay() === r.day && week(d) % 2 === 0));
    case "month": return ok([0, 1, 2].map((i) => (r.mday === "end" || r.mday === "work" ? last(Y, M + i, r.mday === "work") : new Date(Y, M + i, r.mday === "start" ? 1 : +r.mday))));
    case "quarter": return ok([0, 1, 2, 3, 4, 5].map((i) => last(Y, M + i)).filter((d) => d.getMonth() % 3 === 2));
    case "year": return ok([last(Y, 11), last(Y + 1, 11)]);
    default: return 0;
  }
}
export function summary(): string {
  const r = S.set.rem, also = Object.keys(r.also), md = MDAY.find((x) => x[0] === String(r.mday))?.[1].toLowerCase() ?? "";
  const main: Record<string, string> = { day: t("Every day you drive"), week: t("Every {day}", { day: WD[r.day] }), two: t("Every other {day}", { day: WD[r.day] }), month: t("Every month, on {day}", { day: md }), quarter: t("Every 3 months"), year: t("Every year") };
  const a = main[r.often] ?? (also.length ? alsoText(also[0]) : t("No reminder set")), more = also.length - (main[r.often] ? 0 : 1);
  return more > 0 ? t("{a}, and {n} more", { a, n: more }) : a;
}
export const nextText = () => { const n = next(S.set.rem); return n ? `${say(iso(new Date(n)), { weekday: "long", month: "long", day: "numeric" })}, ${clockMs(n)}` : ""; };

interface Unsent { n: number; mi: number; amount: number; oldest: string | null; ask: number; far: number | null; fresh: number; lastDay: string | null; cost: number | null }
/** Which of the "also" reminders are true right now. */
export function dueNow(r: Reminders, u: Unsent, day: string, costSeen = 0): string[] {
  const n = (k: string) => r.also[k] ?? 0, d = at(day), left = new Date(d.getFullYear(), d.getMonth() + 1, 0).getDate() - d.getDate();
  const yes: Record<string, boolean> = {
    fresh: u.fresh > 0, far: u.lastDay === day && v1(u.far ?? 0) > n("far"), cost: (u.cost ?? 0) > costSeen && Date.now() - (u.cost ?? 0) < 864e5, miles: v1(u.mi) >= n("miles"), count: u.n >= n("count"), amount: u.amount >= n("amount"),
    old: !!u.oldest && between(u.oldest, day) >= n("old"), unsorted: u.ask >= n("unsorted"), payroll: u.n > 0 && left <= n("payroll"), odo: day.endsWith("-01-01"),
  };
  return Object.keys(r.also).filter((k) => yes[k]);
}
const SEEN = "fm.reminders";
/** Shows each reminder once a day, and hands the next main one to the phone so it rings when the app is closed. */
export async function check() {
  const u = await call<Unsent>("unsent"), day = today(), seen = JSON.parse(localStorage.getItem(SEEN) ?? "{}"), r = S.set.rem;
  const due = dueNow(r, u, day).filter((k) => seen[k] !== day);
  const main = next(r), prev = Number(seen.next ?? 0);
  const ring = prev && prev <= Date.now() && seen.rang !== prev && u.n > 0 && (r.often !== "day" || u.lastDay === day);
  S.due = [...(ring && !android ? ["main"] : []), ...due];
  if (ring && !android) tell(t("Time to send your miles"), t("{n} drives are waiting.", { n: num(u.n) }));
  localStorage.setItem(SEEN, JSON.stringify({ ...seen, next: main, rang: ring ? prev : seen.rang }));
  // The phone rings by itself, so it gets the next year's worth in case the app stays closed.
  const at: number[] = [];
  for (let n = main; n && at.length < 60; n = next(r, new Date(n))) at.push(n);
  if (android) await shell("remind_at", { at, title: t("Time to send your miles"), text: t("Open FluidMileage and tap Copy it all."), daily: r.often === "day" });
}
export function dismiss(k: string) {
  const seen = JSON.parse(localStorage.getItem(SEEN) ?? "{}");
  localStorage.setItem(SEEN, JSON.stringify({ ...seen, [k]: today() }));
  S.due = S.due.filter((x) => x !== k);
}
const tell = (title: string, body: string) => { if (inApp && document.hidden) shell("notify", { title, body }).catch(() => {}); };
export const dueText = (k: string) => (k === "main" ? t("Time to send your miles") : ({ fresh: t("You went somewhere new. Give it a name."), odo: t("It is January 1. Write down the number on your dashboard.") })[k] ?? alsoText(k));
