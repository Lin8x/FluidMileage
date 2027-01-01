#!/usr/bin/env bash
# Unit and integration tests. Pass --e2e to also try the real screens in Chrome.
source "$(dirname "$0")/lib.sh"
need_web
say "Rust tests"
cargo test -p fluidmileage-core
if pkg-config --exists webkit2gtk-4.1 2>/dev/null || [ "$(uname -s)" != Linux ]; then
  [ -d web/dist ] || pnpm --dir web run build
  cargo test -p fluidmileage-app
fi
say "Web tests"
pnpm --dir web test
if [ "${1:-}" = --e2e ]; then
  say "The real screens in Chrome"
  pnpm --dir web run build
  cargo build --release -p fluidmileage-devserver
  pnpm --dir web run e2e
fi
say "Tests passed"
