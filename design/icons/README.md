# Icons

The sources of the FluidMileage icon, a dashboard dial with an orange needle. `scripts/icons.sh` exports
every size and format from here; nothing is resized or edited by hand. Change a source, run the script, and
commit both. `scripts/icons.sh --check` (part of `scripts/lint.sh`) fails when the exports are out of date.

| Source | What it is |
|---|---|
| `app/dial.svg` | The app icon's object, layered (`dial`, `ticks`, `pointer`) |
| `app/dial-small.svg` | The same dial for 32 px and below, without fine detail |
| `app/dial-mono.svg` | One color: Android themed icons, the status bar, the Linux symbolic icon |

## The look (shared by all Fluid apps)

* Canvas 1024 px. The icon is an 824 px rounded square with continuous corners (radius 185.4),
  centered, with a soft shadow below and a thin light edge on top. The script draws this frame.
* One front-facing object, lit from the top, with a soft drop shadow (`#07122b`, 34%, 20 px down).
* No text. Store and social banners do carry the app's name, because those stores ask for it.

## What gets exported

| Platform | Files |
|---|---|
| The page | `web/public/icon.svg` |
| Windows | `icon.ico` (16 to 256 px) and the `Square*Logo` tiles, in `apps/desktop/src-tauri/icons/` |
| Linux | `packaging/linux/icons/hicolor/` (16 to 512 px, SVG, symbolic) |
| Android | `apps/desktop/src-tauri/icons/android/` (adaptive, monochrome, round, status bar) |
| Stores, README | `fastlane/metadata/`, `docs/images/logo.*`, `docs/images/social-preview.png` |
