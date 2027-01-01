// Where am I, and what address is that? Address search uses Photon (OpenStreetMap data) through
// the app shell, which sends only the text or the spot, never who is asking.
import { call, inApp, shell } from "./core";
import { t } from "./i18n";

export interface Spot { addr: string; lat: number; lng: number }
const known = new Map<string, Spot>();
const key = (a: string) => a.trim().toLowerCase();
const remember = (s: Spot) => { known.set(key(s.addr), s); return s; };
/** The exact spot of an address that was picked from the list or found by GPS. */
export const at = (a: string) => known.get(key(a ?? "")) ?? null;
let here: { lat: number; lng: number } | null = null;

export const WHY: Record<string, string> = {
  blocked: t("Location is blocked. You can turn it on in your settings, or type your address."),
  slow: t("We could not find you in time."),
  off: t("This device could not find where you are."),
};

/** One line from a Photon result: name, street, town. */
export function line(p: Record<string, string>): string {
  const road = [p.housenumber, p.street].filter(Boolean).join(" ") || (p.osm_key === "highway" ? p.name : "");
  const name = p.name && p.name !== road && p.osm_key !== "highway" ? p.name : "";
  const area = [p.city || p.town || p.village || p.district || p.county, [p.state, p.postcode].filter(Boolean).join(" ")];
  return [...new Set([name, road, ...area].filter(Boolean))].join(", ");
}
function read(text: string): Spot[] {
  const l = (JSON.parse(text).features ?? []).map((f: { properties: Record<string, string>; geometry: { coordinates: [number, number] } }) => ({ addr: line(f.properties), lng: f.geometry.coordinates[0], lat: f.geometry.coordinates[1] })) as Spot[];
  return l.filter((x, i) => x.addr && l.findIndex((y) => y.addr === x.addr) === i).map(remember);
}
// Made-up addresses for work on the screens outside the app.
const FAKE = ["Alder Court", "Birch Row", "Chapel Street", "Copper Lane", "Foundry Road", "Harbor Walk", "Kiln Street", "Market Street", "Orchard Avenue", "Quarry Road", "Station Road", "Weaver Lane"];
const fake = (q: string) => {
  const [, n, w] = /^(\d+)?\s*([^,]*)/.exec(q) ?? [];
  return FAKE.filter((s) => s.toLowerCase().includes((w ?? "").trim().toLowerCase())).slice(0, 5).map((s, i) => remember({ addr: `${n || 10 + i * 7} ${s}, Larkfield`, lat: 41.75 + s.length / 100, lng: -93.9 + i / 20 + s.length / 200 }));
};

export async function find(q: string): Promise<Spot[]> {
  if (q.trim().length < 3) return [];
  if (!inApp) return fake(q);
  return read(await shell<string>("geocode", { q: q.trim(), lat: here?.lat ?? null, lng: here?.lng ?? null }));
}
export async function address(lat: number, lng: number): Promise<string> {
  if (!inApp) return `Near ${Math.round(Math.abs(lng * 100) % 90)} Copper Lane, Larkfield`;
  return read(await shell<string>("reverse", { lat, lng }))[0]?.addr ?? "";
}
/** Throws "blocked", "slow" or "off". */
export async function where(): Promise<Spot & { acc: number }> {
  const p = inApp && /Android/i.test(navigator.userAgent)
    ? await shell<{ lat: number; lng: number; acc: number }>("where_am_i").catch((e) => { throw String(e) in WHY ? String(e) : "off"; })
    : await new Promise<{ lat: number; lng: number; acc: number }>((ok, no) => {
        if (!navigator.geolocation) return no("off");
        // Some systems never answer at all, so do not wait for them forever.
        const late = setTimeout(() => no("slow"), 20_000);
        const end = (f: () => void) => { clearTimeout(late); f(); };
        navigator.geolocation.getCurrentPosition(
          (q) => end(() => ok({ lat: q.coords.latitude, lng: q.coords.longitude, acc: q.coords.accuracy })),
          (e) => end(() => no(e.code === 1 ? "blocked" : e.code === 3 ? "slow" : "off")),
          { enableHighAccuracy: true, timeout: 15_000, maximumAge: 60_000 },
        );
      });
  here = { lat: +p.lat.toFixed(2), lng: +p.lng.toFixed(2) };
  const addr = (await address(p.lat, p.lng).catch(() => "")) || `${p.lat.toFixed(5)}, ${p.lng.toFixed(5)}`;
  return { ...remember({ addr, lat: p.lat, lng: p.lng }), acc: p.acc };
}
/** Gives an address to new places the phone found. Waits quietly for internet. */
export async function fillAddresses(): Promise<boolean> {
  const l = await call<{ id: number; lat: number; lng: number }[]>("no_address");
  let any = false;
  for (const p of l) {
    try {
      const addr = await address(p.lat, p.lng);
      if (addr) { await call("set_address", { id: p.id, addr }); any = true; }
    } catch { break; }
  }
  return any;
}

// ---- links to Google Maps: by address, so it shows the real place and not only a pin ----
type P = { name?: string; addr?: string; lat?: number | null; lng?: number | null };
const pin = (p: P) => (p.lat != null && p.lng != null ? `${p.lat},${p.lng}` : "");
const q = (p: P) => encodeURIComponent(p.addr || pin(p) || p.name || "");
export const mapPlace = (p: P, exact = false) => { const v = exact ? encodeURIComponent(pin(p)) : q(p); return v ? `https://www.google.com/maps/search/?api=1&query=${v}` : ""; };
export const mapDrive = (a: P, b: P) => (q(a) && q(b) ? `https://www.google.com/maps/dir/?api=1&origin=${q(a)}&destination=${q(b)}&travelmode=driving` : "");
