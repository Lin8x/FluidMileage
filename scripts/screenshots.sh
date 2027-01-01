#!/usr/bin/env bash
# Make the README and store pictures again, from the real screens with made-up data. Needs Chrome.
source "$(dirname "$0")/lib.sh"
need_web
pnpm --dir web run build >/dev/null
cargo build --release -p fluidmileage-devserver
node web/tests/screenshots.mjs
say "Pictures are in docs/images and fastlane/metadata"
