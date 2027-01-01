// Calendar days are "2026-12-31" text everywhere, so a time zone can never move a drive to another day.
import { region } from "./i18n";

const p2 = (n: number) => String(n).padStart(2, "0");
export const iso = (d: Date) => `${d.getFullYear()}-${p2(d.getMonth() + 1)}-${p2(d.getDate())}`;
/** Noon, so adding days across a clock change stays on the right day. */
export const at = (day: string) => {
  const [y, m, d] = day.split("-").map(Number);
  return new Date(y, m - 1, d, 12);
};
export const today = () => iso(new Date());
export const add = (day: string, n: number) => {
  const d = at(day);
  d.setDate(d.getDate() + n);
  return iso(d);
};
export const between = (a: string, b: string) => Math.round((at(b).getTime() - at(a).getTime()) / 864e5);
export const say = (day: string, o: Intl.DateTimeFormatOptions = { month: "short", day: "numeric" }) => at(day).toLocaleDateString(region, o);
export const long = (day: string) => say(day, { weekday: "long", month: "long", day: "numeric" });
/** "08:05" the way this person writes a time. */
export const clock = (hm: string) => new Date(`2000-01-01T${hm || "00:00"}`).toLocaleTimeString(region, { hour: "numeric", minute: "2-digit" });
export const clockMs = (ms: number) => new Date(ms).toLocaleTimeString(region, { hour: "numeric", minute: "2-digit" });
export const dayMs = (ms: number) => say(iso(new Date(ms)));
export const plus = (hm: string, min: number) => {
  const [h, m] = hm.split(":").map(Number);
  const x = (h * 60 + m + min + 2880) % 1440;
  return `${p2(Math.floor(x / 60))}:${p2(x % 60)}`;
};
export const h24 = !new Intl.DateTimeFormat(region, { hour: "numeric" }).resolvedOptions().hour12;
export const monthOf = (back: number, now = new Date()) => {
  const a = new Date(now.getFullYear(), now.getMonth() - back, 1);
  const b = new Date(now.getFullYear(), now.getMonth() - back + 1, 0);
  return { a: iso(a), b: iso(b), name: a.toLocaleDateString(region, { month: "long", year: "numeric" }) };
};
