// What the screens share: where you are, your settings, and the one pop-up that can be open.
import { call } from "./core";
import { add, between, h24, monthOf, say, today } from "./dates";
import { t } from "./i18n";
import type { Company, Live, Period, Scope, Settings } from "./types";

export type View = "days" | "totals" | "places" | "set";
export interface Sheet { t: string; [k: string]: unknown }

export const S = $state({
  loaded: false, failed: "",
  view: "days" as View, day: today(), now: today(), dir: "f" as "f" | "l" | "r" | "",
  per: { k: "r", n: 30, o: 0 } as Period, f: {} as Record<string, string>, group: "kind",
  pf: {} as Record<string, string>, q: "",
  set: {} as Settings, companies: [] as Company[], rate: {} as { v: number; cur: string; km: boolean; ten: number | null }, drives: 0, places: 0,
  live: null as Live | null, locOff: false, due: [] as string[], update: "",
  sheet: null as Sheet | null, setup: false,
  /** goes up after every change, so pages know to load again */
  rev: 0,
  toast: null as { text: string; undo?: string } | null,
});

let timer = 0;
export function toast(text: string, undo?: string) {
  clearTimeout(timer);
  S.toast = { text, undo };
  timer = window.setTimeout(() => (S.toast = null), undo ? 8000 : 4500);
}
export const quiet = () => { if (!S.toast?.undo) S.toast = null; };

export async function boot() {
  const r = await call("boot");
  S.set = r.set; S.companies = r.companies; S.rate = r.rate; S.drives = r.drives; S.places = r.places;
  S.loaded = true;
  S.rev++;
}
export async function save(patch: Partial<Settings>) {
  Object.assign(S.set, patch); // show it right away
  try {
    const r = await call("set", patch);
    S.set = r.set; S.rate = r.rate;
  } catch (e) { toast((e as Error).message); }
  S.rev++;
}
/** A change to drives, places or costs. Says what happened and offers Undo. */
export async function edit(cmd: string, args: Record<string, unknown>): Promise<boolean> {
  try {
    const r = await call(cmd, args);
    S.sheet = null;
    await boot();
    toast(r.msg, r.msg);
    return true;
  } catch (e) { toast((e as Error).message); return false; }
}
export async function undo() {
  const msg = S.toast?.undo;
  S.toast = null;
  if (!msg) return;
  await call("undo", { msg });
  await boot();
}
export const open = (s: Sheet) => { S.toast = null; S.sheet = s; };
export const shut = () => { S.sheet = null; };

// ---- moving around ----
export function go(v: View) {
  quiet();
  if (v === S.view && v === "days") S.day = S.now;
  S.view = v; S.dir = "f"; S.q = "";
}
export function toDay(day: string) {
  if (day > S.now) return;
  quiet();
  S.dir = day < S.day ? "r" : "l"; S.day = day; S.view = "days"; S.sheet = null;
}
export function setPer(p: Period, dir: typeof S.dir = "f") { quiet(); S.dir = dir; S.per = p; S.sheet = null; }
export function stepPer(back: number) {
  const p = S.per, dir = back > 0 ? "r" : "l";
  if (p.k === "c") {
    const n = between(p.a, p.b) + 1;
    if (back < 0 && p.b >= S.now) return;
    return setPer({ k: "c", a: add(p.a, -back * n), b: add(p.b, -back * n) }, dir);
  }
  if (p.o + back >= 0) setPer({ ...p, o: p.o + back }, dir);
}
export function dates(p: Period, now: string): { a: string; b: string; name: string } {
  if (p.k === "m") return monthOf(p.o);
  if (p.k === "c") return { a: p.a, b: p.b, name: t("Your dates") };
  const b = add(now, -p.o * p.n), a = add(b, 1 - p.n);
  return { a, b, name: p.n === 1 ? dayWord(b) : p.o ? t("{n} days", { n: p.n }) : t("Last {n} days", { n: p.n }) };
}
export const range = (): Scope => { const { a, b } = dates(S.per, S.now); return { a, b, f: $state.snapshot(S.f), group: S.group }; };
export const dayWord = (d: string) => d === S.now ? t("Today") : d === add(S.now, -1) ? t("Yesterday") : say(d, { weekday: "long" });
/** The page stays open overnight on a computer, so "today" has to move along. */
export function tickDay() {
  const d = today();
  if (d === S.now) return;
  if (S.day === S.now) S.day = d;
  S.now = d;
}
export const firstSettings = () => (S.set.h24 === h24 ? undefined : save({ h24 }));
