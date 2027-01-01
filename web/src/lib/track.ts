// Gets the location points that the phone's tracking service saved, and hands them to the core.
import { android, call, shell } from "./core";
import { fillAddresses } from "./geo";
import { boot, S } from "./state.svelte";

export interface Access { fine: boolean; always: boolean; notify: boolean; battery: boolean; on: boolean; gps: boolean }
export const access = () => shell<Access>("track_access");

let busy = false, looked = 0;
export async function pull(stop = false) {
  if (!android || busy) return;
  busy = true;
  try {
    const points = await shell<number[][]>("track_points");
    const r = await call("track", { points, now: Date.now(), stop });
    // Only forget the phone's copy after the core has it.
    await shell("track_done", { upTo: points.length ? points[points.length - 1][0] : 0 });
    S.live = r.live;
    if (r.saved) await boot();
    if (Date.now() - looked > 60_000) {
      looked = Date.now();
      if (await fillAddresses()) S.rev++;
    }
  } finally { busy = false; }
}
/** Turns tracking on or off to match the setting, and checks that the phone allows it. */
export async function sync() {
  if (!android) return;
  if (!S.set.auto) { S.locOff = false; await shell("track_stop"); return; }
  const a = await access();
  S.locOff = !(a.fine && a.always && a.gps);
  if (a.fine) await shell("track_start");
}
/** Asks for location, then for location all the time. Android shows these as two separate questions. */
export async function ask() {
  await shell("track_ask");
  await sync();
  return !S.locOff;
}
