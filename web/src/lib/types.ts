export type Bit = 0 | 1;
export interface Kind { id: string; name: string; pay: boolean }
export interface Reminders { often: string; day: number; mday: string; time: string; also: Record<string, number> }
export interface Settings {
  units: "mi" | "km"; cur: string; rate: string; own: number; pay: boolean; costs: boolean; toWork: boolean; toHome: boolean; auto: boolean;
  theme: "system" | "light" | "dark"; odo: boolean; streets: boolean; needT: boolean; lock: boolean; keep: number; wh: boolean; wa: string; wb: string; wd: string;
  fold: boolean; hide: boolean; unc: boolean; h24: boolean; ready: boolean; rem: Reminders; me: { n: string; e: string; c1: string; c2: string }; kinds: Kind[];
}
export interface Company { id: number; name: string; code: string; acct: string; park: Bit; n: number }
export interface Trip {
  id: number; num: string; start: number; dur: number; day: string; hm: string; pfrom: number; pto: number; kind: string | null; mi: number; gps: number; src: string; edited: Bit; off: Bit;
  car: string; purpose: string; ticket: string; parking: number; tolls: number; pcur: string; odo1: number | null; odo2: number | null; made: number; sent: number | null; why: string; gk: string;
  pay: number; cost: number; co: number | null; coName: string | null; coCode: string | null; park: Bit;
  fromName: string; fromHide: Bit; fromUnknown: Bit; fromNum: string; fromType: string; fromAddr: string; toName: string; toHide: Bit; toUnknown: Bit; toNum: string; toType: string; toAddr: string;
  hist?: [number, string][]; prev?: number | null; path?: string; fromLat?: number; fromLng?: number; toLat?: number; toLng?: number; toCo: number | null; fromCo: number | null;
}
export interface Place { id: number; num: string; name: string; type: string; addr: string; lat: number | null; lng: number | null; note: string; co: number | null; hide: Bit; skip: Bit; unknown: Bit; visits: number; last: number; coName: string | null; coCode: string | null }
export interface Sum { key: string; label?: string; n: number; mi: number; pay: number; cost: number }
export interface Cost { id: number; day: string; cat: string; amt: number; cur: string; note: string }
export interface Live { start: number; hm: string; mi: number; fromName?: string; fromHide?: Bit; fromUnknown?: Bit }
/** Which drives a list, a copy or a file is about. See `scope` in crates/core/src/totals.rs. */
export interface Scope { day?: string; a?: string; b?: string; f?: Record<string, string>; group?: string; key?: string; not?: boolean; from?: number; to?: number; all?: boolean; places?: boolean; q?: string }
export type Period = { k: "r"; n: number; o: number } | { k: "m"; o: number } | { k: "c"; a: string; b: string };
