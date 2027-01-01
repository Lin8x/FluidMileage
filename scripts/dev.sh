#!/usr/bin/env bash
# Run the app with live reload.
#   scripts/dev.sh [web|desktop|android]   (default: web, with made-up data at http://localhost:5173)
source "$(dirname "$0")/lib.sh"
need_web
case "${1:-web}" in
  web)
    cargo build -p fluidmileage-devserver
    target/debug/fluidmileage-devserver 5174 & trap 'kill %1' EXIT
    pnpm --dir web run dev ;;
  desktop) tauri dev ;;
  android)
    [ -d apps/desktop/src-tauri/gen/android ] || tauri android init --ci
    scripts/android-icons.sh; tauri android dev ;;
  *) die "unknown target $1" ;;
esac
