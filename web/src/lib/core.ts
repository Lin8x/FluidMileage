// The only door to the Rust core. Inside the app it is a Tauri command; for work on the
// screens and browser tests it is the local devserver with a made-up, in-memory database.
import { invoke } from "@tauri-apps/api/core";

export const inApp = "__TAURI_INTERNALS__" in window;
export const android = inApp && /Android/i.test(navigator.userAgent);

/** Only phones can find drives by themselves. `?phone` shows those screens in a browser. */
export const phone = android || (!inApp && new URLSearchParams(location.search).has("phone"));

const db = new URLSearchParams(location.search).get("db") ?? "";
// eslint-disable-next-line @typescript-eslint/no-explicit-any
export type Json = any;

export async function call<T = Json>(cmd: string, args: Record<string, unknown> = {}): Promise<T> {
  const text = inApp
    ? await invoke<string>("core", { cmd, args: JSON.stringify(args) })
    : await (await fetch("/call", { method: "POST", body: JSON.stringify({ db, cmd, args }) })).text();
  const r = JSON.parse(text);
  if ("err" in r) throw new Error(r.err);
  return r.ok as T;
}
/** A command of the app shell (files, network, phone features), not of the core. */
export const shell = <T = Json>(cmd: string, args: Record<string, unknown> = {}) => invoke<T>(cmd, args);
