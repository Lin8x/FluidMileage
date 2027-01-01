#!/usr/bin/env bash
# Everything CI checks before tests. Fails on the first problem.
source "$(dirname "$0")/lib.sh"
need_web
say "rustfmt"
cargo fmt --all --check
say "clippy"
cargo clippy -p fluidmileage-core -p fluidmileage-devserver --all-targets -- -D warnings
if pkg-config --exists webkit2gtk-4.1 2>/dev/null || [ "$(uname -s)" != Linux ]; then
  [ -d web/dist ] || pnpm --dir web run build
  cargo clippy -p fluidmileage-app --all-targets -- -D warnings
fi
say "svelte-check"
pnpm --dir web run check
say "text list"
node scripts/strings.mjs --check
if have shellcheck; then
  say "shellcheck"
  shellcheck -S warning install.sh scripts/*.sh
fi
say "icons"
scripts/icons.sh --check
say "secrets scan"
# Private keys must never be committed.
if git grep -nE -- '-----BEGIN (RSA |EC |OPENSSH |PGP )?PRIVATE KEY( BLOCK)?-----' -- ':!apps/desktop/src-tauri/tests/fixtures' >/dev/null; then
  die "a private key is committed"
fi
say "Lint passed"
