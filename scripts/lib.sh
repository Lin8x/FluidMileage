# shellcheck shell=bash
# Shared helpers for scripts/*.sh
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 1
say() { printf '\033[1m==> %s\033[0m\n' "$*"; }
warn() { printf '\033[33mwarning:\033[0m %s\n' "$*" >&2; }
die() { printf '\033[31merror:\033[0m %s\n' "$*" >&2; exit 1; }
have() { command -v "$1" >/dev/null 2>&1; }
# Find tools installed per user (setup.sh, rustup, pnpm, cargo install) even before a new shell picks them up.
export PNPM_HOME="${PNPM_HOME:-$HOME/.local/share/pnpm}"
for d in "$HOME/.cargo/bin" "$PNPM_HOME" "$HOME/.local/bin" "$HOME/.volta/bin" "$HOME/.bun/bin"; do
  case ":$PATH:" in *":$d:"*) ;; *) [ -d "$d" ] && PATH="$d:$PATH" ;; esac
done
export PATH
export VERSION
VERSION="$(sed -n '/^\[workspace.package\]/,/^\[/ s/^version *= *"\(.*\)"/\1/p' Cargo.toml)"
# Tauri CLI from web/node_modules, run where it can find src-tauri/tauri.conf.json.
tauri() { need_web; (cd "$ROOT/apps/desktop" && "$ROOT/web/node_modules/.bin/tauri" "$@"); }
# Fail early with a fix when a development tool is missing.
need() {
  local t
  for t in "$@"; do
    have "$t" && continue
    case "$t" in
      pnpm) die "pnpm is not installed. Run scripts/setup.sh, which installs it (or: corepack enable pnpm)." ;;
      cargo | rustup) die "Rust is not installed. Install it from https://rustup.rs, open a new terminal, then run scripts/setup.sh." ;;
      node) die "Node.js 20+ is not installed. See https://nodejs.org (Ubuntu's apt package is often too old), then run scripts/setup.sh." ;;
      *) die "$t is not installed. Run scripts/doctor.sh to see what is missing." ;;
    esac
  done
}
need_web() {
  [ -d "$ROOT/web/node_modules" ] || die "Web dependencies are not installed. Run scripts/setup.sh."
}
# OpenSSL (inside the database) needs to be told where the Android NDK keeps this tool.
if [ -n "${NDK_HOME:-}" ]; then
  for d in "$NDK_HOME"/toolchains/llvm/prebuilt/*/bin; do
    for t in aarch64_linux_android armv7_linux_androideabi i686_linux_android x86_64_linux_android; do export "RANLIB_$t=$d/llvm-ranlib"; done
  done
fi
