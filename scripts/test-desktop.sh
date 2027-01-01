#!/usr/bin/env bash
# Try the built desktop app for real: open it, fill it, restart it and look at every page.
#   scripts/test-desktop.sh [path/to/fluidmileage]   (default: the release build)
# Linux needs webkit2gtk-driver, and Xvfb when there is no screen. Windows needs Microsoft's Edge driver.
source "$(dirname "$0")/lib.sh"
need node cargo
have tauri-driver || { say "tauri-driver"; cargo install --locked tauri-driver; }
case "$(uname -s)" in
  Linux)
    app="${1:-target/release/fluidmileage}"
    have WebKitWebDriver || { [ -n "${CI:-}" ] && sudo apt-get install -y webkit2gtk-driver xvfb >/dev/null; }
    have WebKitWebDriver || die "Install webkit2gtk-driver first"
    if [ -n "${DISPLAY:-}" ]; then node scripts/test-desktop.mjs "$app" "$(command -v WebKitWebDriver)"
    else xvfb-run -a node scripts/test-desktop.mjs "$app" "$(command -v WebKitWebDriver)"; fi ;;
  MINGW* | MSYS* | CYGWIN*)
    app="${1:-target/release/fluidmileage.exe}"
    # The driver must be the same version as the web view that Windows gives to apps.
    v="$(find '/c/Program Files (x86)/Microsoft/EdgeWebView/Application' -maxdepth 1 -name '[0-9]*' -printf '%f\n' | sort -V | tail -1)"
    d="target/edgedriver-$v"
    [ -f "$d/msedgedriver.exe" ] || { mkdir -p "$d"; curl -fsSL "https://msedgedriver.microsoft.com/$v/edgedriver_win64.zip" -o "$d/d.zip"; (cd "$d" && 7z x -y d.zip >/dev/null); }
    node scripts/test-desktop.mjs "$app" "$(cygpath -w "$PWD/$d/msedgedriver.exe")" ;;
  *) die "Not available here" ;;
esac
say "The app works"
