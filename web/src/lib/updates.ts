// In-app updates. The app shell knows how this copy was installed and checks every signature.
import { inApp, shell } from "./core";
import { S } from "./state.svelte";

export interface Update { available: boolean; current: string; version?: string; notes?: string; method: string; command?: string; error?: string }
const KEY = "fm.updates";
interface Prefs { auto: boolean; last: number }
export const prefs = (): Prefs => ({ auto: true, last: 0, ...JSON.parse(localStorage.getItem(KEY) ?? "{}") });
export const savePrefs = (p: Partial<Prefs>) => localStorage.setItem(KEY, JSON.stringify({ ...prefs(), ...p }));

export async function check(): Promise<Update> {
  savePrefs({ last: Date.now() });
  const u = await shell<Update>("update_check", { channel: "stable" });
  S.update = u.available ? u.version ?? "" : "";
  return u;
}
/** Looks once a day, unless that is turned off. */
export async function maybe() {
  const p = prefs();
  if (inApp && p.auto && Date.now() - p.last > 864e5) await check().catch(() => {});
}
export async function install(onProgress: (pct: number) => void) {
  const { listen } = await import("@tauri-apps/api/event");
  const off = await listen<number>("update-progress", (e) => onProgress(e.payload));
  try { await shell("update_install", { channel: "stable" }); } finally { off(); }
}
