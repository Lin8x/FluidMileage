#!/usr/bin/env bash
# Put the FluidMileage icons and backup rules into the generated Android project. `tauri android init` fills
# it with Tauri's placeholder icons, and gen/ isn't committed, so this runs before every Android build.
# Safe to run again.
source "$(dirname "$0")/lib.sh"
need node
main=apps/desktop/src-tauri/gen/android/app/src/main
[ -d "$main/res" ] || die "Run 'pnpm exec tauri android init' first"
cp -R apps/desktop/src-tauri/icons/android/. "$main/res/"
MANIFEST="$main/AndroidManifest.xml" node - <<'JS'
const fs = require("fs");
const file = process.env.MANIFEST;
let xml = fs.readFileSync(file, "utf8");
const set = (k, v) => { const re = new RegExp(`(<application\\b[^>]*?)\\s+android:${k}="[^"]*"`); xml = xml.replace(re, "$1").replace(/<application\b/, `<application\n        android:${k}="${v}"`); };
set("roundIcon", "@mipmap/ic_launcher_round");
// The database key lives in this phone's key store, so a cloud copy of the database could never be opened.
set("allowBackup", "false");
// No Android TV: nobody drives a television.
xml = xml.replace(/\s*<category android:name="android.intent.category.LEANBACK_LAUNCHER" \/>/g, "").replace(/\s*<!--[^>]*TV[^>]*-->/g, "").replace(/\s*<uses-feature android:name="android.software.leanback"[^>]*\/>/g, "");
if (!xml.includes("launchMode")) throw new Error("Tauri's Android template changed");
fs.writeFileSync(file, xml);
JS
say "Android icons updated"
