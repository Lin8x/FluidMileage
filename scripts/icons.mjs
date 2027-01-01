// Exports the icons (see scripts/icons.sh and design/icons/README.md). One browser page draws each
// SVG at its exact size, so nothing is ever resized from a bigger picture.
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = fileURLToPath(new URL("..", import.meta.url));
const SRC = join(ROOT, "design/icons");
const STAMP = join(SRC, "exported.json");
const ID = "io.github.lin8x.fluidmileage";
const read = (p) => readFileSync(join(SRC, p), "utf8");
const list = (d) => readdirSync(join(SRC, d)).filter((f) => f.endsWith(".svg")).sort();
const sha = (b) => createHash("sha256").update(b).digest("hex");

// ---- are the exports current? ----
const sources = list("app").map((f) => `app/${f}`);
const sourceHash = sha(sources.map((f) => f + "\n" + read(f).replaceAll("\r\n", "\n")).join("\n") + readFileSync(fileURLToPath(import.meta.url), "utf8").replaceAll("\r\n", "\n"));
if (process.argv.includes("--check")) {
  const stamp = existsSync(STAMP) ? JSON.parse(readFileSync(STAMP, "utf8")) : { files: [] };
  const missing = stamp.files.filter((f) => !existsSync(join(ROOT, f)));
  if (stamp.source !== sourceHash || missing.length) {
    console.error(missing.length ? `Missing icon exports:\n  ${missing.join("\n  ")}` : "design/icons changed since the icons were exported.");
    console.error("Run scripts/icons.sh and commit the result.");
    process.exit(1);
  }
  console.log(`Icons are current (${stamp.files.length} files)`);
  process.exit(0);
}

// ---- composing ----
const BG = ["#4b525e", "#15181d"];
const inner = (svg) => svg.replace(/^[\s\S]*?<svg[^>]*>/, "").replace(/<\/svg>\s*$/, "");
const ART = { big: inner(read("app/dial.svg")), small: inner(read("app/dial-small.svg")), mono: inner(read("app/dial-mono.svg")) };

// The Big Sur grid: an 824 px rounded square with continuous corners, centered on a 1024 px canvas.
const BODY = (() => {
  const x = 100, w = 824, r = 185.4, R = x + w, n = (v) => +v.toFixed(2);
  const c = [[1.52866483, 0], [1.08849323, 0], [0.86840689, 0], [0.631494, 0.074911], [0.372824, 0.169059], [0.169059, 0.372824], [0.074911, 0.631494], [0, 0.868407], [0, 1.088493], [0, 1.52866483]].map(([a, b]) => [a * r, b * r]);
  const rev = [...c].reverse();
  const corner = (p) => { const s = p.map(([a, b]) => `${n(a)} ${n(b)}`); return `L${s[0]}C${s[1]} ${s[2]} ${s[3]}C${s[4]} ${s[5]} ${s[6]}C${s[7]} ${s[8]} ${s[9]}`; };
  return `M${n(x + 1.52866483 * r)} ${x}` + corner(c.map(([a, b]) => [R - a, x + b])) + corner(rev.map(([a, b]) => [R - a, R - b])) + corner(c.map(([a, b]) => [x + a, R - b])) + corner(rev.map(([a, b]) => [x + a, x + b])) + "Z";
})();
const stops = (id, [a, b]) => `<linearGradient id="${id}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${a}"/><stop offset="1" stop-color="${b}"/></linearGradient>`;
const GLOW = 0.16;
const svgOpen = (box, w, h) => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${box}" width="${w}" height="${h}">`;
const backdrop = () => stops("bg", BG) + `<radialGradient id="glow" cx=".5" cy="0" r=".75"><stop offset="0" stop-color="#fff" stop-opacity="${GLOW}"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></radialGradient>`;

const object = (small) => (small ? ART.small : ART.big);
/** The framed icon: shadow, rounded square, object, edge light. */
function framed(px, small = px <= 32) {
  return svgOpen(small ? "72 72 880 880" : "0 0 1024 1024", px, px) +
    `<defs>${backdrop()}<linearGradient id="edge" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fff" stop-opacity=".8"/><stop offset=".35" stop-color="#fff" stop-opacity=".05"/><stop offset=".8" stop-opacity="0"/><stop offset="1" stop-opacity=".22"/></linearGradient><filter id="soft" x="-15%" y="-15%" width="130%" height="135%"><feGaussianBlur stdDeviation="14"/></filter><clipPath id="body"><path d="${BODY}"/></clipPath></defs>` +
    (small ? "" : `<g id="shadow"><path d="${BODY}" transform="translate(0 14)" opacity=".32" filter="url(#soft)"/></g>`) +
    `<g clip-path="url(#body)"><g id="background"><path d="${BODY}" fill="url(#bg)"/><rect x="100" y="100" width="824" height="620" fill="url(#glow)"/></g><g id="object">${object(small)}</g></g>` +
    `<g id="edge-light" clip-path="url(#body)"><path d="${BODY}" fill="none" stroke="url(#edge)" stroke-width="${small ? 20 : 12}"/></g></svg>`;
}
/** Edge to edge, for platforms that cut their own shape. span: how much of the canvas shows (824 = the body). */
function bleed(w, h = w, span = 824, small = false) {
  const wide = (span * w) / h, x = 512 - wide / 2, y = 512 - span / 2;
  return svgOpen(`${x} ${y} ${wide} ${span}`, w, h) + `<defs>${backdrop()}</defs><rect x="${x}" y="${y}" width="${wide}" height="${span}" fill="url(#bg)"/><rect x="${x}" y="${y}" width="${wide}" height="${span * 0.75}" fill="url(#glow)"/>${object(small)}</svg>`;
}
/** Only the object, on nothing. */
const bare = (px, span = 824) => svgOpen(`${512 - span / 2} ${512 - span / 2} ${span} ${span}`, px, px) + object(false) + "</svg>";
const mono = (px, color, span, bg = "") => svgOpen(`${512 - span / 2} ${512 - span / 2} ${span} ${span}`, px, px) + (bg ? `<rect width="1024" height="1024" fill="${bg}"/>` : "") + `<defs>${stops("m", Array.isArray(color) ? color : [color, color])}</defs><g fill="url(#m)">${ART.mono}</g></svg>`;
/** Round legacy launcher icon. */
const round = (px) => svgOpen("0 0 1024 1024", px, px) + `<clipPath id="c"><circle cx="512" cy="512" r="470"/></clipPath><g clip-path="url(#c)">${bleed(1024, 1024, 940).replace("<svg ", '<svg x="0" y="0" ')}</g></svg>`;
/** A banner with the name beside the dial: TV, store and social pictures. */
function banner(w, h, name, line = "") {
  const s = h / 500, box = 400 * s, x = (line ? 70 : 30) * s, tx = x + box + 20 * s, size = (line ? 66 : 80) * s;
  const text = name.map((t, i) => `<text x="${tx}" y="${h / 2 + (i - (name.length - 1) / 2) * size * 1.12 + size * 0.34 - (line ? 26 * s : 0)}" font-size="${size}" font-weight="700" letter-spacing="${-size * 0.02}">${t}</text>`).join("");
  return svgOpen(`0 0 ${w} ${h}`, w, h) + `<defs>${backdrop()}</defs><rect width="${w}" height="${h}" fill="url(#bg)"/>${framed(1024).replace(/^<svg [^>]*>/, `<svg x="${x}" y="${(h - box) / 2}" width="${box}" height="${box}" viewBox="0 0 1024 1024">`).replaceAll(/id="(bg|glow|ring|face|needle|hub)"/g, 'id="i-$1"').replaceAll(/url\(#(bg|glow|ring|face|needle|hub)\)/g, "url(#i-$1)")}` +
    `<g fill="#ffffff" font-family="Overpass, 'Segoe UI', Roboto, sans-serif">${text}${line ? `<text x="${tx}" y="${h / 2 + 62 * s}" font-size="${32 * s}" fill="#c3c9d2">${line}</text>` : ""}</g></svg>`;
}

// ---- drawing ----
const { chromium } = createRequire(join(ROOT, "web/package.json"))("playwright-core");
const browser = await chromium.launch({ channel: process.env.FM_CHROME_CHANNEL ?? "chrome" }).catch(() => chromium.launch());
const page = await browser.newPage();
/** Draws an SVG at its own width and height: { png, rgba }. */
async function draw(svg, opaque = false) {
  const r = await page.evaluate(async ([svg, opaque]) => {
    const img = new Image();
    img.src = "data:image/svg+xml," + encodeURIComponent(svg);
    await img.decode();
    const c = document.createElement("canvas");
    c.width = img.width; c.height = img.height;
    const x = c.getContext("2d", { alpha: !opaque });
    x.drawImage(img, 0, 0);
    const d = c.width <= 256 ? x.getImageData(0, 0, c.width, c.height).data : [];
    let s = "";
    for (const b of d) s += String.fromCharCode(b);
    return { png: c.toDataURL("image/png").split(",")[1], rgba: btoa(s), w: c.width };
  }, [svg, opaque]);
  return { png: Buffer.from(r.png, "base64"), rgba: Buffer.from(r.rgba, "base64"), w: r.w };
}
const written = [];
function put(path, data) {
  mkdirSync(dirname(join(ROOT, path)), { recursive: true });
  writeFileSync(join(ROOT, path), data);
  written.push(path);
}
const png = async (path, svg, opaque) => put(path, (await draw(svg, opaque)).png);

// ---- container formats ----
/** .ico: 32-bit bitmaps below 256 px (older Windows parts can't read small PNGs), PNG at 256. */
async function ico(sizes) {
  const pics = [];
  for (const s of sizes) {
    const d = await draw(framed(s));
    if (s >= 256) { pics.push(d.png); continue; }
    const h = Buffer.alloc(40), mask = Buffer.alloc(Math.ceil(s / 32) * 4 * s), px = Buffer.alloc(s * s * 4);
    h.writeUInt32LE(40, 0); h.writeInt32LE(s, 4); h.writeInt32LE(s * 2, 8); h.writeUInt16LE(1, 12); h.writeUInt16LE(32, 14); h.writeUInt32LE(px.length + mask.length, 20);
    for (let y = 0; y < s; y++) for (let x = 0; x < s; x++) {
      const a = ((s - 1 - y) * s + x) * 4, b = (y * s + x) * 4;
      px[b] = d.rgba[a + 2]; px[b + 1] = d.rgba[a + 1]; px[b + 2] = d.rgba[a]; px[b + 3] = d.rgba[a + 3];
    }
    pics.push(Buffer.concat([h, px, mask]));
  }
  const head = Buffer.alloc(6 + 16 * pics.length);
  head.writeUInt16LE(1, 2); head.writeUInt16LE(pics.length, 4);
  let at = head.length;
  pics.forEach((p, i) => {
    const o = 6 + i * 16;
    head[o] = head[o + 1] = sizes[i] % 256;
    head.writeUInt16LE(1, o + 4); head.writeUInt16LE(32, o + 6); head.writeUInt32LE(p.length, o + 8); head.writeUInt32LE(at, o + 12);
    at += p.length;
  });
  return Buffer.concat([head, ...pics]);
}
// Start clean, so a renamed file leaves nothing behind.
if (existsSync(STAMP)) for (const f of JSON.parse(readFileSync(STAMP, "utf8")).files) rmSync(join(ROOT, f), { force: true });

// ---- the page ----
put("web/public/icon.svg", framed(128, false));

// ---- desktop (Tauri): Windows, Linux ----
const DESK = "apps/desktop/src-tauri/icons";
for (const s of [32, 64, 128]) await png(`${DESK}/${s}x${s}.png`, framed(s));
await png(`${DESK}/128x128@2x.png`, framed(256));
await png(`${DESK}/icon.png`, framed(512));
put(`${DESK}/icon.ico`, await ico([16, 20, 24, 32, 40, 48, 64, 96, 128, 256]));
for (const s of [30, 44, 71, 89, 107, 142, 150, 284, 310]) await png(`${DESK}/Square${s}x${s}Logo.png`, framed(s));
await png(`${DESK}/Wide310x150Logo.png`, bleed(310, 150, 1100), true);
await png(`${DESK}/StoreLogo.png`, framed(50));

// ---- Linux icon theme ----
const HICOLOR = "packaging/linux/icons/hicolor";
for (const s of [16, 22, 24, 32, 48, 64, 128, 256, 512]) await png(`${HICOLOR}/${s}x${s}/apps/${ID}.png`, framed(s));
put(`${HICOLOR}/scalable/apps/${ID}.svg`, framed(128, false));
put(`${HICOLOR}/symbolic/apps/${ID}-symbolic.svg`, svgOpen("150 155 724 724", 16, 16) + ART.mono.replace(/<!--[\s\S]*?-->\s*/, "") + "</svg>\n");

// ---- Android ----
// Adaptive layers are 108 dp and launchers show the middle 72 dp, so 824 units of our grid = 72 dp.
const AND = `${DESK}/android`, LAYER = (824 * 108) / 72;
for (const [d, k] of [["mdpi", 1], ["hdpi", 1.5], ["xhdpi", 2], ["xxhdpi", 3], ["xxxhdpi", 4]]) {
  const m = `${AND}/mipmap-${d}`;
  await png(`${m}/ic_launcher.png`, framed(48 * k, false));
  await png(`${m}/ic_launcher_round.png`, round(48 * k));
  await png(`${m}/ic_launcher_foreground.png`, bare(108 * k, LAYER));
  await png(`${m}/ic_launcher_monochrome.png`, mono(108 * k, "#000000", LAYER * 1.16));
}
put(`${AND}/drawable/ic_app_background.xml`, `<?xml version="1.0" encoding="utf-8"?>
<shape xmlns:android="http://schemas.android.com/apk/res/android" android:shape="rectangle"><gradient android:angle="270" android:startColor="${BG[0]}" android:endColor="${BG[1]}"/></shape>
`);
const adaptive = `<?xml version="1.0" encoding="utf-8"?>
<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
  <background android:drawable="@drawable/ic_app_background"/>
  <foreground android:drawable="@mipmap/ic_launcher_foreground"/>
  <monochrome android:drawable="@mipmap/ic_launcher_monochrome"/>
</adaptive-icon>
`;
put(`${AND}/mipmap-anydpi-v26/ic_launcher.xml`, adaptive);
put(`${AND}/mipmap-anydpi-v26/ic_launcher_round.xml`, adaptive);
// The small picture in the status bar while tracking.
for (const [d, k] of [["mdpi", 1], ["hdpi", 1.5], ["xhdpi", 2], ["xxhdpi", 3], ["xxxhdpi", 4]]) await png(`apps/desktop/plugins/fmnative/android/src/main/res/drawable-${d}/ic_stat_dial.png`, mono(24 * k, "#ffffff", 640));

// ---- stores, README, social ----
const LINE = "Free mileage log for work";
await png("fastlane/metadata/android/en-US/images/icon.png", bleed(512), true);
await png("fastlane/metadata/android/en-US/images/featureGraphic.png", banner(1024, 500, ["FluidMileage"], LINE), true);
put("docs/images/logo.svg", framed(512, false));
await png("docs/images/logo.png", framed(512));
await png("docs/images/social-preview.png", banner(1280, 640, ["FluidMileage"], LINE), true);

await browser.close();
writeFileSync(STAMP, JSON.stringify({ _comment: "Written by scripts/icons.sh. Do not edit.", source: sourceHash, files: written.sort() }, null, 2) + "\n");
console.log(`Exported ${written.length} files`);
