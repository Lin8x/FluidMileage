// Drives the built desktop app itself (its window, encrypted database and commands) through
// tauri-driver. Run it with scripts/test-desktop.sh. Everything happens in a temporary folder.
import { spawn } from "node:child_process";
import { mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const app = resolve(process.argv[2]), driver = process.argv[3], shots = process.env.FM_SHOTS;
const data = mkdtempSync(join(tmpdir(), "fluidmileage-")), base = "http://127.0.0.1:4444";
const env = { ...process.env, FLUIDMILEAGE_DATA: data };
const srv = spawn("tauri-driver", driver ? ["--native-driver", driver] : [], { env, stdio: ["ignore", "inherit", "inherit"] });
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
let sid = "";
async function wd(method, path, body) {
  const r = await (await fetch(base + path, { method, body: body && JSON.stringify(body), headers: { "content-type": "application/json" } })).json();
  if (r.value?.error) throw new Error(`${path}: ${r.value.error} ${r.value.message}`);
  return r.value;
}
const js = (script, ...args) => wd("POST", `/session/${sid}/execute/async`, { script: `const done = arguments[arguments.length - 1]; (async (...a) => { ${script} })(...arguments).then((v) => done({ v: v ?? null }), (e) => done({ e: String(e) }));`, args }).then((r) => { if (r.e) throw new Error(r.e); return r.v; });
const core = async (cmd, args = {}) => { const r = JSON.parse(await js("return await window.__TAURI_INTERNALS__.invoke('core', { cmd: a[0], args: a[1] })", cmd, JSON.stringify(args))); if ("err" in r) throw new Error(r.err); return r.ok; };
const shell = (cmd, args = {}) => js("return await window.__TAURI_INTERNALS__.invoke(a[0], a[1])", cmd, args);
/** Why the page did not start, if its own code says so. */
const why = () => js("let e = 'its code loads'; const s = document.querySelector('script[type=module]')?.src; try { await import(s + '?again'); } catch (x) { e = [x, x.line, x.column, x.sourceURL, x.stack].join(' '); } const r = await fetch(s).then(async (r) => r.status + ' ' + r.headers.get('content-type') + ' ' + (await r.text()).length, String); return e + ' | ' + r").catch(String);
const until = async (what, script, ...args) => { for (let i = 0; i < 60; i++) { if (await js(script, ...args).catch(() => false)) return; await sleep(250); } throw new Error(`waited for ${what}; the window shows: ${await js("return [location.href, document.readyState, navigator.userAgent, document.body.innerText.slice(0, 400), document.documentElement.outerHTML.slice(0, 1500)].join(' | ')").catch(String)} ${await why()}`); };
const sees = (t) => until(`"${t}"`, "return document.body.innerText.includes(a[0])", t);
const click = async (t) => { await until(`the button "${t}"`, "const b = [...document.querySelectorAll('button')].find((b) => (b.getAttribute('aria-label') ?? b.innerText).trim() === a[0] && !b.disabled); b?.click(); return !!b", t); };
const shot = async (name) => { if (shots) writeFileSync(join(shots, `app-${name}.png`), Buffer.from(await wd("GET", `/session/${sid}/screenshot`), "base64")); };
async function open() {
  for (let i = 0; ; i++) {
    try { sid = (await wd("POST", "/session", { capabilities: { alwaysMatch: { "tauri:options": { application: app } } } })).sessionId; break; } catch (e) { if (i > 20) throw e; await sleep(500); }
  }
  await wd("POST", `/session/${sid}/timeouts`, { script: 20000 });
  await until("the page", "return !!document.querySelector('#app')?.innerText");
}
const close = async () => { await wd("DELETE", `/session/${sid}`).catch(() => {}); await sleep(1000); };
const ok = (v, what) => { if (!v) throw new Error(what); console.log("ok    " + what); };

let code = 0;
try {
  const now = new Date(), today = `${now.getFullYear()}-${String(now.getMonth() + 1).padStart(2, "0")}-${String(now.getDate()).padStart(2, "0")}`;
  await open();
  await sees("Drive. We write it down.");
  ok(true, "first start shows the setup");
  await shot("setup");
  await core("sample", { today, drives: 200 });
  await core("set", { ready: true });
  const before = (await core("boot", { today })).set;
  await close();
  await open();
  await until("the tabs", "return [...document.querySelectorAll('nav button')].length >= 4");
  const after = (await core("boot", { today })).set;
  ok(JSON.stringify(before) === JSON.stringify(after) && after.ready, "settings are still there after a restart");
  const db = readdirSync(data).find((f) => f.endsWith(".db"));
  ok(db && !readFileSync(join(data, db)).subarray(0, 16).toString("latin1").startsWith("SQLite"), "the database file is encrypted");
  for (const t of ["Totals", "Places", "Settings", "Days"]) { await until(`the tab ${t}`, "const b = [...document.querySelectorAll('nav button')].find((b) => b.innerText.includes(a[0])); b?.click(); return !!b", t); await sleep(400); await shot(t.toLowerCase()); }
  await click("Add a drive");
  await until("the pop-up", "return !!document.querySelector('[role=dialog]')");
  ok(true, "every page opens");
  const info = await shell("install_info");
  ok(/^\d+\.\d+\.\d+/.test(info.version), `it knows its version (${info.version}, ${JSON.stringify(info)})`);
  const bad = await js("try { await window.__TAURI_INTERNALS__.invoke('open_url', { url: 'https://example.com/' }); return 'opened'; } catch (e) { return 'refused'; }");
  ok(bad === "refused", "other websites are refused");
  const out = await js("try { await fetch('https://example.com/'); return 'sent'; } catch { return 'blocked'; }");
  ok(out === "blocked", "the page itself can't reach the internet");
  await close();
} catch (e) {
  code = 1;
  console.log("FAIL  " + (e.stack ?? e));
  await shot("fail").catch(() => {});
  await close();
}
srv.kill();
await sleep(500);
rmSync(data, { recursive: true, force: true, maxRetries: 10, retryDelay: 300 });
process.exit(code);
