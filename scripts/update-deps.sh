#!/usr/bin/env bash
# Update the Rust and web dependencies within their allowed ranges, then run the checks.
#   scripts/update-deps.sh [--no-test]
source "$(dirname "$0")/lib.sh"
need cargo pnpm
say "Rust"; cargo update
say "Web"; pnpm --dir web update
if [ "${1:-}" != --no-test ]; then scripts/lint.sh; scripts/test.sh --e2e; fi
git --no-pager diff --stat -- Cargo.lock web/package.json web/pnpm-lock.yaml
