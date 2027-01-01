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
    # GitHub's computers have the driver, but sometimes one version behind the web view.
    node scripts/test-desktop.mjs "$app" "${EDGEWEBDRIVER:+$EDGEWEBDRIVER\\msedgedriver.exe}" ;;
  *) die "Not available here" ;;
esac
say "The app works"
