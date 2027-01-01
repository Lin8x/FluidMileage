// Tries the real Android app on an emulator: setup, a made-up drive through GPS, closing, and restarting.
// Run it with scripts/test-android.sh. It talks to the page through Android's web view tools.
import { execFileSync } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";

const APP = "io.github.lin8x.fluidmileage", OUT = process.env.FM_SHOTS ?? "target/android-test";
mkdirSync(OUT, { recursive: true });
const adb = (...a) => execFileSync("adb", a, { encoding: "utf8", maxBuffer: 1 << 26 }).trim();
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const ok = (v, what) => { if (!v) throw new Error(what); console.log("ok    " + what); };
const shot = (n) => {
  const f = `${OUT}/${n}.png`;
  writeFileSync(f, execFileSync("adb", ["exec-out", "screencap", "-p"], { maxBuffer: 1 << 26 }));
  // Small copies go in the log, where they can be looked at without downloading anything.
  if (process.env.CI) try { console.log(`PICTURE ${n} ${execFileSync("convert", [f, "-resize", "420x", "-quality", "70", "jpg:-"], { maxBuffer: 1 << 24 }).toString("base64")}`); } catch { /* no ImageMagick */ }
};
let ws, id = 0;
const wait = new Map();
async function page() {
  for (let i = 0; i < 60; i++) {
    try {
      const pid = adb("shell", "pidof", APP);
      adb("forward", "tcp:9333", `localabstract:webview_devtools_remote_${pid}`);
      const t = (await (await fetch("http://127.0.0.1:9333/json")).json()).find((x) => x.type === "page");
      ws = new WebSocket(t.webSocketDebuggerUrl);
      await new Promise((y, n) => { ws.onopen = y; ws.onerror = n; });
      ws.onmessage = (m) => { const d = JSON.parse(m.data); wait.get(d.id)?.(d); wait.delete(d.id); };
      if (await js("return !!window.fmOld")) return;
      if (await js("return document.querySelector('#app').innerText.length > 5")) return;
    } catch { /* still starting */ }
    await sleep(1000);
  }
  throw new Error("the page did not open");
}
async function js(body) {
  const n = ++id;
  const d = await new Promise((y, no) => { wait.set(n, y); setTimeout(() => no(new Error("no answer: " + body.slice(0, 80))), 30000); ws.send(JSON.stringify({ id: n, method: "Runtime.evaluate", params: { expression: `(async () => { ${body} })()`, awaitPromise: true, returnByValue: true } })); });
  if (d.result?.exceptionDetails) throw new Error(d.result.exceptionDetails.exception?.description ?? JSON.stringify(d.result.exceptionDetails.exception));
  return d.result?.result?.value;
}
const shell = (cmd, args = {}) => js(`return await window.__TAURI_INTERNALS__.invoke(${JSON.stringify(cmd)}, ${JSON.stringify(args)})`);
const core = async (cmd, args = {}) => { const r = JSON.parse(await shell("core", { cmd, args: JSON.stringify(args) })); if ("err" in r) throw new Error(r.err); return r.ok; };
const start = async () => { adb("shell", "am", "start", "-W", "-n", `${APP}/.MainActivity`); await page(); };
const until = async (what, f, s = 60) => { for (let i = 0; i < s; i++) { if (await f()) return ok(true, what); await sleep(1000); } throw new Error("waited for: " + what); };
const text = () => js("return document.body.innerText");
/** Puts the emulator somewhere. Speed is in knots for the emulator. */
const go = (lat, lon, mps = 0) => adb("emu", "geo", "fix", String(lon), String(lat), "10", "10", String(Math.round(mps * 1.94384)));
const note = () => adb("shell", "dumpsys", "notification", "--noredact").split("NotificationRecord").filter((x) => x.includes(APP)).join("\n");

try {
  adb("logcat", "-c");
  for (const p of ["ACCESS_FINE_LOCATION", "ACCESS_COARSE_LOCATION", "ACCESS_BACKGROUND_LOCATION", "POST_NOTIFICATIONS"]) try { adb("shell", "pm", "grant", APP, `android.permission.${p}`); } catch { /* older Android */ }
  adb("shell", "settings", "put", "secure", "location_mode", "3");
  await start();
  if (await js("return !!window.fmOld")) { // Android as old as the day it shipped, never updated
    await sleep(1000); shot("old"); ok((await text()).includes("Android System WebView"), "a web view that is too old says what to update"); process.exit(0);
  }
  ok((await text()).includes("Drive. We write it down."), "first start shows the setup");
  await sleep(1500); shot("setup");
  const a = await shell("track_access");
  ok(a.fine && a.always && a.gps, `it sees that location is allowed (${JSON.stringify(a)})`);
  ok((await shell("text_scale")) > 0.5, "it reads the phone's text size");
  await core("set", { ready: true, auto: true });
  const HOME = [41.6, -93.6];
  go(...HOME);
  await shell("track_start");
  await until("tracking runs, and says so", () => note().includes("FluidMileage") || /channel=track/.test(note()));
  const here = await shell("where_am_i").catch((e) => String(e));
  console.log("      where am I: " + JSON.stringify(here));
  // About 2.2 miles north at 45 mph, with the app in the background. Then parked.
  adb("shell", "input", "keyevent", "KEYCODE_HOME");
  const mps = 20, step = 2, n = 90;
  for (let i = 0; i <= n; i++) { go(HOME[0] + (i * step * mps) / 111320, HOME[1], i < n ? mps : 0); await sleep(step * 1000); }
  const end = HOME[0] + (n * step * mps) / 111320;
  ok(true, "drove 2.2 miles with the app closed");
  // Android may close the app. What it saved must survive.
  console.log("      waiting for the stop to count");
  for (let i = 0; i < 70; i++) { go(end, HOME[1], 0); await sleep(4000); }
  await start();
  let t;
  const now = new Date(), day = `${now.getFullYear()}-${String(now.getMonth() + 1).padStart(2, "0")}-${String(now.getDate()).padStart(2, "0")}`;
  await until("the drive was found and saved", async () => { t = await core("totals", { a: "2000-01-01", b: "2100-01-01" }); return t.all.n === 1; }, 90);
  const { rows } = await core("drives", { a: "2000-01-01", b: "2100-01-01", all: true }), mi = rows[0]?.mi;
  console.log("      " + JSON.stringify(rows));
  ok(Math.abs(mi - 2.24) < 0.35, `its miles are right (${mi}, should be about 2.24)`);
  await sleep(1500); shot("drive");
  console.log("      " + (await text()).replace(/\n+/g, " | ").slice(0, 300) + " " + day);
  // A reminder must ring with the app closed. Move the clock two hours on so it is due at once.
  // Android may still ring a reminder up to ten minutes late to save battery, so wait a little longer than that.
  adb("shell", "input", "keyevent", "KEYCODE_HOME");
  await sleep(1500);
  await shell("remind_at", { at: [Date.now() + 60000], title: "Time to send your miles", text: "Test", daily: false });
  ok(adb("shell", "dumpsys", "alarm").includes(`${APP}/`), "the reminder is set");
  ws.close();
  adb("root"); await sleep(3000); adb("wait-for-device");
  adb("shell", "settings", "put", "global", "auto_time", "0");
  adb("shell", "date", `@${Math.floor(Date.now() / 1000) + 7200}`);
  await until("a reminder rings with the app closed", () => note().includes("Time to send your miles"), 720);
  adb("shell", "am", "force-stop", APP);
  await start();
  ok((await core("totals", { a: "2000-01-01", b: "2100-01-01" })).all.n === 1, "the encrypted drives open again after a restart");
  for (const x of ["Totals", "Places", "Settings", "Days"]) { await js(`[...document.querySelectorAll("nav button")].find((b) => b.innerText.includes(${JSON.stringify(x)})).click()`); await sleep(900); shot(x.toLowerCase()); }
  ok(true, "every page opens");
  await core("sample", { today: day, drives: 200 }); adb("shell", "am", "force-stop", APP); await start(); await sleep(1500); shot("full-day");
  const crash = adb("logcat", "-d", "-b", "crash");
  ok(!crash.includes(APP), "nothing crashed");
  process.exit(0);
} catch (e) {
  console.log("FAIL  " + (e.stack ?? e));
  try { shot("fail"); writeFileSync(`${OUT}/logcat.txt`, adb("logcat", "-d")); console.log(adb("shell", "date"), adb("shell", "dumpsys", "alarm").split("\n").filter((x) => x.includes(APP)).slice(0, 12).join("\n")); console.log(adb("logcat", "-d", "-b", "crash").slice(-4000)); console.log(note().slice(0, 1500)); } catch { /* the emulator is gone */ }
  process.exit(1);
}
