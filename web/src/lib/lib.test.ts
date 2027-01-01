import { known } from "./i18n";
import { beforeEach, expect, test, vi } from "vitest";
vi.hoisted(() => { Object.assign(globalThis, { window: globalThis, location: { search: "" }, localStorage: { getItem: () => null, setItem: () => {} } }); });
import { add, between, plus } from "./dates";
import { val } from "./fmt";
import { line, mapDrive, mapPlace } from "./geo";
import { t } from "./i18n";
import { fit, unpack } from "./map";
import { dueNow, next } from "./remind";
import { S } from "./state.svelte";

const r = { often: "month", day: 5, mday: "end", time: "19:00", also: {} };
const on = (now: string, p = {}) => { const d = next({ ...r, ...p }, new Date(now)); return d ? new Date(d).toLocaleString("sv").slice(0, 16) : ""; };
beforeEach(() => { S.set = { units: "mi", cur: "USD", kinds: [] } as never; });

test("days across a clock change and a year", () => {
  expect(add("2026-03-07", 1)).toBe("2026-03-08");
  expect(add("2026-12-31", 1)).toBe("2027-01-01");
  expect(between("2026-10-31", "2026-11-02")).toBe(2);
  expect(plus("23:30", 45)).toBe("00:15");
});
test("numbers the way people type them", () => {
  expect([val("14,5"), val("1,234.5"), val("1,234"), val(" 7 "), val(""), val("abc")]).toEqual([14.5, 1234.5, 1234, 7, 0, 0]);
});
test("the next reminder", () => {
  expect(on("2027-01-01T10:00")).toBe("2027-01-31 19:00");
  expect(on("2027-01-31T19:00")).toBe("2027-02-28 19:00");
  expect(on("2027-01-01T10:00", { mday: "work" })).toBe("2027-01-29 19:00");
  expect(on("2027-01-01T20:00", { mday: "start" })).toBe("2027-02-01 19:00");
  expect(on("2027-01-01T10:00", { mday: "15" })).toBe("2027-01-15 19:00");
  expect(on("2027-01-01T20:00", { often: "day" })).toBe("2027-01-02 19:00");
  expect(on("2027-01-01T10:00", { often: "week", day: 5 })).toBe("2027-01-01 19:00");
  expect(on("2027-01-01T10:00", { often: "quarter" })).toBe("2027-03-31 19:00");
  expect(on("2027-01-01T10:00", { often: "year" })).toBe("2027-12-31 19:00");
  expect(on("2027-01-01T10:00", { often: "" })).toBe("");
  // every two weeks stays on the same rhythm
  const a = next({ ...r, often: "two" } as never, new Date("2027-01-01T20:00")), b = next({ ...r, often: "two" } as never, new Date(a));
  expect((b - a) / 864e5).toBe(14);
});
test("the extra reminders", () => {
  const u = { n: 12, mi: 310, amount: 0, oldest: "2026-11-20", ask: 0, far: 20, fresh: 0, lastDay: "2026-12-30", cost: null };
  expect(dueNow({ ...r, also: { miles: 300, count: 20, old: 30, payroll: 2 } } as never, u, "2026-12-30")).toEqual(["miles", "old", "payroll"]);
});
test("addresses and map links", () => {
  expect(line({ housenumber: "120", street: "Orchard Avenue", city: "Larkfield", state: "Iowa", postcode: "50000", osm_key: "building", name: "Ashdown School" })).toBe("Ashdown School, 120 Orchard Avenue, Larkfield, Iowa 50000");
  expect(line({ osm_key: "highway", name: "Kiln Street", city: "Larkfield" })).toBe("Kiln Street, Larkfield");
  expect(mapPlace({ name: "A", addr: "1 B St", lat: 1, lng: 2 })).toContain("query=1%20B%20St");
  expect(mapPlace({ name: "A", addr: "1 B St", lat: 1, lng: 2 }, true)).toContain("query=1%2C2");
  expect(mapDrive({ addr: "" }, { addr: "x" })).toBe("");
});
test("words with blanks", () => {
  expect(t("{a} to {b}", { a: "x", b: "{a}" })).toBe("x to {a}");
  expect(t("After {n} days")).toBe("After {n} days");
});
test("drawing a route", () => {
  const p = unpack("38.5,-120.2;40.7,-120.95\n43.252,-126.453");
  expect(p.map((x) => x.map((n) => +n.toFixed(3)))).toEqual([[38.5, -120.2], [40.7, -120.95], [43.252, -126.453]]);
  const v = fit(p, 400, 300)!;
  for (const q of p) { expect(v.x(q)).toBeGreaterThanOrEqual(0); expect(v.x(q)).toBeLessThanOrEqual(400); expect(v.y(q)).toBeGreaterThanOrEqual(0); expect(v.y(q)).toBeLessThanOrEqual(300); }
});
test("a computer with no language set still gets dates", () => {
  expect([known("C"), known(""), known("POSIX"), known("de-DE")]).toEqual(["en-US", "en-US", "en-US", "de-DE"]);
});
