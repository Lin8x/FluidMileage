#!/usr/bin/env node
// Collects every t("…") in the screens into web/src/locales/en.json. `--check` fails when it is out of date.
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
const src = new URL("../web/src", import.meta.url).pathname, out = join(src, "locales/en.json");
const all = new Set();
for (const f of readdirSync(src, { recursive: true })) {
  if (!/\.(ts|svelte)$/.test(f)) continue;
  const text = readFileSync(join(src, f), "utf8");
  // t("one") and t(n === 1 ? "one" : "many")
  for (const m of text.matchAll(/\bt\(([^"()]*?\?\s*)?"((?:[^"\\]|\\.)*)"(?:\s*:\s*"((?:[^"\\]|\\.)*)")?/g)) for (const s of [m[2], m[3]]) if (s) all.add(JSON.parse(`"${s}"`));
}
const text = JSON.stringify(Object.fromEntries([...all].sort((a, b) => (a < b ? -1 : 1)).map((s) => [s, s])), null, 2) + "\n";
if (process.argv.includes("--check")) {
  if (readFileSync(out, "utf8") !== text) { console.error("web/src/locales/en.json is out of date. Run: node scripts/strings.mjs"); process.exit(1); }
} else writeFileSync(out, text);
