// Drives the real screens and the real core in Chrome. `node tests/e2e.mjs [name]`; needs `pnpm build` first.
import { spawn } from "node:child_process";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { chromium } from "playwright-core";

const ROOT = new URL("../..", import.meta.url).pathname, PORT = 5300 + (process.pid % 500), OUT = process.env.FM_SHOTS ?? join(ROOT, "web/tests/out");
const only = process.argv[2];
mkdirSync(OUT, { recursive: true });
const srv = spawn(process.env.FM_DEVSERVER ?? join(ROOT, "target/release/fluidmileage-devserver"), [String(PORT), join(ROOT, "web/dist")], { stdio: "ignore" });
await new Promise((r) => setTimeout(r, 400));
const browser = await chromium.launch({ channel: process.env.FM_CHROME_CHANNEL ?? "chrome" }).catch(() => chromium.launch());
const SIZES = { small: [320, 568], phone: [412, 892], side: [892, 412], fold: [720, 840], tablet: [1024, 768], desk: [1440, 900], wide: [2200, 1000], short: [900, 260] };
let failed = 0, n = 0;
const ok = (v, what) => { if (!v) throw new Error(what); };
const iso = (d) => `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
const today = iso(new Date());

async function core(db, cmd, args = {}) {
  const r = await (await fetch(`http://127.0.0.1:${PORT}/call`, { method: "POST", body: JSON.stringify({ db, cmd, args }) })).json();
  if ("err" in r) throw new Error(r.err);
  return r.ok;
}
async function page(db, { size = "phone", drives = 120, ready = true, query = "", ...ctx } = {}) {
  if (drives) await core(db, "sample", { today, drives });
  if (ready) await core(db, "set", { ready: true });
  const c = await browser.newContext({ viewport: { width: SIZES[size][0], height: SIZES[size][1] }, reducedMotion: "reduce", permissions: ["clipboard-read", "clipboard-write"], ...ctx });
  const p = await c.newPage();
  p.errors = [];
  p.on("pageerror", (e) => p.errors.push(e.message));
  p.on("console", (m) => { if (m.type() === "error") p.errors.push(m.text()); });
  await p.goto(`http://127.0.0.1:${PORT}/?db=${db}${query}`);
  p.tab = (t) => p.click(`nav button:has-text("${t}")`);
  p.b = (t) => p.getByRole("button", { name: t, exact: true });
  p.has = (t) => p.getByText(t).first().waitFor({ timeout: 4000 });
  p.clip = () => p.evaluate(() => navigator.clipboard.readText());
  return p;
}
/** Nothing may stick out sideways, and every button must be big enough to tap and have a name. */
const layout = (p) => p.evaluate(() => {
  const bad = [], W = innerWidth, root = document.querySelector("[role=dialog]") ?? document.querySelector("#app");
  const scrolls = (e) => { for (let x = e.parentElement; x; x = x.parentElement) if (/auto|scroll|hidden/.test(getComputedStyle(x).overflowX) && x.id !== "app" && x !== document.body) return x.scrollWidth <= x.clientWidth + 1; return true; };
  for (const e of root.querySelectorAll("*")) {
    const r = e.getBoundingClientRect();
    if (!r.width || !r.height || e.closest("svg,[hidden],.vh")) continue;
    if ((r.right > W + 1.5 || r.left < -1.5) && !e.closest(".leave")) bad.push(`sticks out: ${e.tagName}.${e.className} "${(e.textContent ?? "").slice(0, 30)}"`);
    if (e.tagName === "BUTTON") {
      if (!(e.getAttribute("aria-label") || e.textContent.trim())) bad.push("no name: " + e.outerHTML.slice(0, 80));
      if (r.height < 24 || r.width < 24) bad.push(`tiny: "${e.textContent.trim()}" ${r.width | 0}x${r.height | 0}`);
    }
  }
  for (const e of root.querySelectorAll("main,.bo,.mid")) if (e.scrollWidth > e.clientWidth + 1) bad.push(`scrolls sideways: ${e.className || e.id}`);
  void scrolls;
  return [...new Set(bad)].slice(0, 8);
});

const T = {
  async setup() {
    const p = await page("setup", { drives: 0, ready: false, query: "&phone", geolocation: { latitude: 41.6, longitude: -93.6 } });
    await p.has("Drive. We write it down.");
    await p.b("Start").click();
    await p.has("even when the app is closed");
    await p.b("Yes, count my drives").click();
    await p.has("You can type the other one").catch(() => p.has("Location is blocked"));
    await p.fill("#f-home", "12 alder");
    await p.click("#f-home-l [role=option]");
    await p.fill("#f-work", "40 foundry");
    await p.click("#f-work-l [role=option]");
    await p.b("Next").click();
    await p.getByRole("switch", { name: "Work to home" }).click();
    await p.b("Next").click();
    await p.b("Show me a guess").click();
    await p.has("get back about");
    await p.b("Next").click();
    await p.b("Every week").click();
    await p.b("Finish").click();
    await p.locator(".tour").waitFor({ state: "detached" });
    await p.has("No drives yet today");
    const s = (await core("setup", "boot"));
    ok(s.set.ready && s.set.toHome && !s.set.toWork && s.set.pay && s.set.rem.often === "week" && s.places === 2, "setup answers were not saved: " + JSON.stringify([s.set.ready, s.set.toHome, s.set.toWork, s.set.pay, s.set.rem.often, s.places]));
    await p.reload();
    await p.has("No drives yet today");
    return p;
  },
  async add_drive() {
    const p = await page("add", { drives: 0 });
    await p.b("Add a drive").click();
    ok(await p.b("Save").isDisabled(), "Save should wait for answers");
    await p.fill("#f-from", "12 alder");
    await p.click("[role=option]:has-text('Alder Court')");
    await p.fill("#f-to", "40 foundry");
    await p.click("[role=option]:has-text('Foundry Road')");
    await p.has("This is a rough guess");
    await p.getByLabel("How many miles?").fill("14,5");
    await p.has("You typed this");
    await p.getByRole("switch", { name: "I drove back too" }).click();
    await p.b("Save").click();
    await p.has("Drive there and back added");
    await p.has("29.0");
    await p.click("#toast button");
    await p.has("No drives yet today");
    return p;
  },
  async days() {
    const p = await page("days");
    await p.has("counted");
    for (let i = 0; i < 8 && !(await p.b("Copy").count()); i++) { await p.b("Go back one day").click(); await p.waitForTimeout(150); }
    await p.b("Copy").first().click();
    await p.has("Now paste it anywhere");
    const c = await p.clip();
    ok(/Total: [\d.]+ miles/.test(c), "copied text has no total: " + c);
    await p.locator(".road .dr .drive").first().click();
    await p.has("This drive");
    await p.getByLabel("How many miles?").fill("99.9");
    await p.b("Save").click();
    await p.has("Drive changed");
    await p.has("99.9");
    await p.click("#toast button");
    await p.waitForTimeout(300);
    ok(!(await p.getByText("99.9").count()), "undo did not bring the miles back");
    return p;
  },
  async totals() {
    const p = await page("totals");
    await p.tab("Totals");
    await p.has("Not counted");
    await p.b("Copy it all").click();
    await p.has("Now paste it anywhere");
    ok((await p.clip()).includes("Total:"), "no total in the copy");
    await p.locator(".tb .grp > .li").first().click();
    await p.locator(".tb .in .li").first().waitFor();
    await p.locator(".tb .in .b", { hasText: "Copy" }).first().click();
    await p.b("By company").click();
    await p.b("Filter").click();
    await p.getByLabel("Counted or not").selectOption("no");
    await p.getByRole("button", { name: /^Show \d+ drives?$/ }).click();
    await p.has("Showing only");
    await p.b("Show everything").click();
    await p.b("7 days").click();
    await p.has("Last 7 days");
    await p.b("Go back in time").click();
    await p.b("Other dates").click();
    await p.b("Last 90 days").click();
    await p.has("Last 90 days");
    await p.b("Show money").click();
    await p.b("Show me a guess").click();
    await p.b("Done").click();
    await p.has("Money amounts are a guess");
    await p.getByRole("button", { name: /I sent these/ }).click();
    await p.has("as sent");
    return p;
  },
  async export() {
    const p = await page("export");
    await p.tab("Totals");
    await p.b("Export as file").first().click();
    for (const [name, head] of [["Excel", "PK"], ["CSV", ""], ["OpenDocument", "PK"]]) {
      const [d] = await Promise.all([p.waitForEvent("download"), p.getByRole("button", { name: new RegExp("^" + name) }).click()]);
      const b = (await import("node:fs")).readFileSync(await d.path());
      ok(b.length > 200 && b.toString("latin1").startsWith(head), name + " file is broken");
      await p.b("Export as file").first().click();
    }
    await p.b("Or copy it for a spreadsheet").click();
    await p.has("paste it into your spreadsheet");
    ok((await p.clip()).split("\n")[0].includes("\t"), "the table is not in columns");
    return p;
  },
  async places() {
    const p = await page("places");
    await p.tab("Places");
    await p.b("Paste a list").click();
    await p.b("Show me an example").click();
    await p.getByRole("button", { name: /^Add \d new places/ }).click().catch(async () => { await p.b("Close").click(); });
    await p.b("Add a place").click();
    await p.getByLabel("Name", { exact: true }).fill("Test Yard");
    await p.fill("#f-co", "Zebra Works");
    await p.getByText("Use “Zebra Works”").click();
    await p.b("Save").click();
    await p.has("Place saved");
    await p.getByPlaceholder("Name, number or company").fill("zebra");
    await p.has("ZEB-01");
    await p.b("Copy Test Yard").click();
    await p.has("Now paste it anywhere");
    ok((await p.clip()).startsWith("Test Yard"), "place was not copied");
    await p.b("Change Zebra Works").click();
    await p.getByLabel("Company name").fill("Zebra Group");
    await p.b("Save").click();
    await p.has("Company changed");
    await p.evaluate(() => { const d = new DataTransfer(); d.setData("text", "Brand New Spot: 9 Quarry Road, Larkfield"); document.dispatchEvent(new ClipboardEvent("paste", { clipboardData: d, bubbles: true })); });
    await p.has("We found 1 new place");
    await p.b("Add 1 new place").click();
    await p.has("Added 1 place");
    return p;
  },
  async old_drives() {
    const p = await page("old", { drives: 0 });
    await p.tab("Settings");
    await p.getByRole("button", { name: /^Bring in old drives/ }).click();
    await p.setInputFiles("input[type=file]", { name: "old.csv", mimeType: "text/csv", buffer: Buffer.from("Date;From;To;Distance (km)\n2026-12-01;A;B;12,5\n2026-12-02;B;C;8\nbad;;;\n") });
    await p.has("We found 2 drives");
    await p.has("We could not read 1 line");
    await p.b("Add 2 drives").click();
    await p.has("Added 2 drives");
    return p;
  },
  async backup() {
    const p = await page("backup", { drives: 40 });
    await p.tab("Settings");
    await p.getByRole("button", { name: /^Make a backup/ }).click();
    await p.getByLabel("Password", { exact: true }).fill("blue horse");
    await p.getByLabel("Type it again").fill("blue horse");
    const [d] = await Promise.all([p.waitForEvent("download"), p.b("Save the backup").click()]);
    const file = await d.path(), before = (await core("backup", "boot")).drives;
    await core("backup", "erase");
    await core("backup", "set", { ready: true });
    await p.reload();
    await p.tab("Settings");
    await p.getByRole("button", { name: /^Bring back a backup/ }).click();
    await p.setInputFiles("input[type=file]", file);
    await p.getByLabel(/^Password/).fill("wrong");
    await p.b("Bring it back").click();
    await p.getByRole("alert").waitFor();
    await p.getByLabel(/^Password/).fill("blue horse");
    await p.b("Bring it back").click();
    await p.has("Your drives are back");
    ok((await core("backup", "boot")).drives === before, "drives are missing after the backup came back");
    return p;
  },
  async settings() {
    const p = await page("settings", { query: "&phone" });
    await p.tab("Settings");
    await p.b("Kilometers").click();
    await p.b("Dark").click();
    await p.waitForFunction(() => document.documentElement.dataset.theme === "dark");
    await p.getByRole("button", { name: /^Reminders/ }).click();
    await p.b("Every 2 weeks").click();
    await p.has("Next reminder");
    await p.locator(".also select").selectOption("miles");
    await p.locator(".also .li", { hasText: "When I reach 300 km" }).waitFor();
    await p.b("Done").click();
    await p.getByRole("button", { name: /^Reasons for driving/ }).click();
    await p.getByLabel("Add your own").fill("Training");
    await p.b("Add").click();
    await p.b("Do not count Training").click();
    await p.b("Done").click();
    for (const x of ["Your name and car", "Company rules and safety", "Help", "About and updates"]) { await p.getByRole("button", { name: new RegExp("^" + x) }).click(); await p.getByRole("dialog", { name: x }).waitFor(); await p.keyboard.press("Escape"); }
    await p.getByRole("button", { name: /^Company rules/ }).click();
    await p.getByRole("button", { name: /^See every change/ }).click();
    await p.has("Every change");
    const s = (await core("settings", "boot")).set;
    ok(s.units === "km" && s.theme === "dark" && s.kinds.some((k) => k.name === "Training" && !k.pay) && s.rem.also.miles === 300, "settings were not saved");
    return p;
  },
};
/** Every page and pop-up, at every size, in big text and dark, checked for things that stick out. */
async function looks(size, big) {
  const db = `look-${size}-${big}`, p = await page(db, { size, colorScheme: big ? "dark" : "light", drives: 150, query: big ? "&phone&text=1.9" : "&phone" }), bad = [];
  await core(db, "set", { costs: true, pay: true });
  await p.reload();
  const shot = async (name) => { await p.waitForTimeout(120); for (const b of await layout(p)) bad.push(`${name}: ${b}`); await p.screenshot({ path: join(OUT, `${size}${big ? "-big" : ""}-${name}.png`) }); };
  await p.has("counted");
  for (let i = 0; i < 4; i++) await p.keyboard.press("ArrowLeft");
  await shot("days");
  await p.keyboard.press("ArrowLeft");
  await p.b("Add a drive").click(); await shot("drive"); await p.keyboard.press("Escape");
  await p.locator(".step .mid").click(); await shot("calendar"); await p.keyboard.press("Escape");
  await p.tab("Totals"); await p.has("Not counted"); await shot("totals");
  await p.locator(".tb .grp > .li").first().click(); await p.locator(".tb .in .li").first().waitFor(); await shot("open");
  await p.b("Export as file").first().click(); await shot("export"); await p.keyboard.press("Escape");
  await p.b("Other dates").click(); await shot("dates"); await p.keyboard.press("Escape");
  await p.tab("Places"); await p.locator(".place-r").first().waitFor(); await shot("places");
  await p.b("Add a place").click(); await shot("place"); await p.keyboard.press("Escape");
  await p.tab("Settings"); await shot("settings");
  await p.getByRole("button", { name: /^Reminders/ }).click(); await shot("remind"); await p.keyboard.press("Escape");
  await p.getByRole("button", { name: /^Do the setup again/ }).click(); await shot("setup0");
  for (let i = 1; i < 6; i++) { await p.locator(".tour footer .o").click(); await p.waitForTimeout(60); await shot("setup" + i); }
  if (bad.length) throw new Error("\n    " + bad.join("\n    "));
  return p;
}
for (const s of Object.keys(SIZES)) T[`look_${s}`] = () => looks(s, false);
for (const s of ["phone", "small", "desk"]) T[`look_${s}_big_text`] = () => looks(s, true);

const todo = Object.entries(T).filter(([k]) => !only || k.includes(only));
await Promise.all(Array.from({ length: 4 }, async () => {
  for (let x; (x = todo.shift()); ) {
    const t0 = Date.now();
    n++;
    let p;
    try {
      p = await x[1]();
      if (p.errors.length) throw new Error("page errors: " + p.errors.join(" | "));
      console.log(`ok    ${x[0]} (${Date.now() - t0} ms)`);
    } catch (e) { failed++; console.log(`FAIL  ${x[0]}: ${String(e.message).split("\n").slice(0, 10).join("\n")}`); }
    await p?.context().close();
  }
}));
await browser.close();
srv.kill();
console.log(failed ? `${failed} of ${n} failed` : `All ${n} passed`);
process.exit(failed ? 1 : 0);
