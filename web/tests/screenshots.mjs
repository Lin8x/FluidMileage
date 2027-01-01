// Pictures for the README and the stores, from the real screens with made-up data. Run scripts/screenshots.sh.
import { spawn } from "node:child_process";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { chromium } from "playwright-core";

const ROOT = new URL("../..", import.meta.url).pathname, PORT = 5900, IMG = join(ROOT, "docs/images"), STORE = join(ROOT, "fastlane/metadata/android/en-US/images/phoneScreenshots");
mkdirSync(STORE, { recursive: true });
const srv = spawn(join(ROOT, "target/release/fluidmileage-devserver"), [String(PORT), join(ROOT, "web/dist")], { stdio: "ignore" });
await new Promise((r) => setTimeout(r, 400));
const browser = await chromium.launch({ channel: "chrome" }).catch(() => chromium.launch());
// A weekday in the past, so the pictures don't change with the date they were made on.
const today = "2027-01-06";
const core = async (db, cmd, args = {}) => fetch(`http://127.0.0.1:${PORT}/call`, { method: "POST", body: JSON.stringify({ db, cmd, args }) });
async function open(db, width, height, query = "", scheme = "light") {
  await core(db, "sample", { today, drives: 260 });
  await core(db, "set", { ready: true, costs: true });
  const c = await browser.newContext({ viewport: { width, height }, deviceScaleFactor: 2, reducedMotion: "reduce", colorScheme: scheme, locale: "en-US" });
  await c.clock.setFixedTime(new Date(`${today}T18:10:00`));
  const p = await c.newPage();
  await p.goto(`http://127.0.0.1:${PORT}/?db=${db}${query}`);
  p.tab = async (t) => { await p.click(`nav button:has-text("${t}")`); await p.waitForTimeout(250); };
  await p.getByText("counted").first().waitFor();
  await p.waitForTimeout(300);
  return p;
}
const snap = (p, name) => p.screenshot({ path: join(IMG, `screenshot-${name}.png`) });

const d = await open("desk", 1280, 800);
await snap(d, "days");
await d.tab("Totals"); await snap(d, "totals");
await d.tab("Places"); await snap(d, "places");
const m = await open("phone", 400, 820, "&phone");
const store = (n) => m.screenshot({ path: join(STORE, `${n}.png`) });
await snap(m, "phone-days"); await store(1);
await m.tab("Totals"); await snap(m, "phone-totals"); await store(2);
await m.getByRole("button", { name: "Export as file" }).first().click(); await m.waitForTimeout(250); await snap(m, "phone-export"); await store(3); await m.keyboard.press("Escape");
await m.tab("Places"); await store(4);
const k = await open("dark", 400, 820, "&phone", "dark");
await snap(k, "phone-dark");
await browser.close();
srv.kill();
