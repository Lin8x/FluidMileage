#!/bin/sh
# FluidMileage installer for Linux. Per-user, no sudo, safe to run again.
#
#   curl -fsSL https://raw.githubusercontent.com/Lin8x/FluidMileage/main/install.sh | sh
#   sh install.sh --version 1.2.3      # a specific version
#   sh install.sh --uninstall          # remove the app (your encrypted data stays unless --purge)
#
# Every download is checked against SHA256SUMS, and SHA256SUMS is checked against the
# FluidMileage release key (OpenPGP) before anything is installed.
set -eu

REPO="Lin8x/FluidMileage"
FINGERPRINT="37579A97DCC58B6E0DFC3CEFDD375E4FA60BB18B"   # filled in by scripts/make-signing-keys.sh
APP_ID="io.github.lin8x.fluidmileage"

version=""
uninstall=0
purge=0
skip_sig=0
while [ $# -gt 0 ]; do
  case "$1" in
    --version) version="${2#v}"; shift 2 ;;
    --uninstall) uninstall=1; shift ;;
    --purge) uninstall=1; purge=1; shift ;;
    --insecure-skip-signature) skip_sig=1; shift ;;
    -h|--help) sed -n '2,10p' "$0"; exit 0 ;;
    *) echo "Unknown option: $1" >&2; exit 2 ;;
  esac
done

say() { printf '\033[1m%s\033[0m\n' "$*"; }
die() { printf 'Error: %s\n' "$*" >&2; exit 1; }
need() { command -v "$1" >/dev/null 2>&1 || die "$1 is required"; }

os="$(uname -s)"
arch="$(uname -m)"
case "$arch" in x86_64|amd64) arch=x86_64 ;; aarch64|arm64) arch=aarch64 ;; *) die "Unsupported CPU: $arch" ;; esac

data_home="${XDG_DATA_HOME:-$HOME/.local/share}"
bin_dir="$HOME/.local/bin"
app_dir="$data_home/fluidmileage"
user_data="$data_home/$APP_ID"

if [ "$uninstall" = 1 ]; then
  rm -rf "$app_dir" "$bin_dir/fluidmileage" \
    "$data_home/applications/$APP_ID.desktop" \
    "$data_home"/icons/hicolor/*/apps/"$APP_ID.png" "$data_home"/icons/hicolor/*/apps/"$APP_ID"*.svg
  if [ "$purge" = 1 ]; then
    rm -rf "$user_data"
    say "FluidMileage and its data were removed."
  else
    say "FluidMileage was removed. Your encrypted data is still in $user_data (use --purge to delete it)."
  fi
  exit 0
fi

need curl
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT INT TERM

if [ -z "$version" ]; then
  version="$(curl -fsSL "https://api.github.com/repos/$REPO/releases/latest" | sed -n 's/.*"tag_name": *"v\{0,1\}\([^"]*\)".*/\1/p' | head -n1)"
  [ -n "$version" ] || die "Couldn't find the latest release"
fi

marker="$app_dir/.version"
if [ -f "$marker" ] && [ "$(cat "$marker")" = "$version" ]; then
  say "FluidMileage $version is already installed."
  exit 0
fi

[ "$os" = Linux ] || die "Unsupported system: $os (on Windows use install.ps1)"
asset="FluidMileage-linux-$arch.tar.gz"

base="https://github.com/$REPO/releases/download/v$version"
say "Downloading FluidMileage $version..."
curl -fL --proto '=https' --tlsv1.2 -o "$tmp/$asset" "$base/$asset"
curl -fsSL --proto '=https' -o "$tmp/SHA256SUMS" "$base/SHA256SUMS"
curl -fsSL --proto '=https' -o "$tmp/SHA256SUMS.asc" "$base/SHA256SUMS.asc"

# 1. The checksum list must be signed by the release key.
if [ "$skip_sig" = 1 ]; then
  say "Warning: skipping the signature check (--insecure-skip-signature)."
elif [ "$FINGERPRINT" = "PENDING-KEY-GENERATION" ]; then
  say "Warning: this copy of install.sh has no release key yet; checking SHA-256 only."
else
  command -v gpg >/dev/null 2>&1 || die "gpg is needed to verify the download (install gnupg, or pass --insecure-skip-signature)"
  export GNUPGHOME="$tmp/gnupg"
  mkdir -m 700 "$GNUPGHOME"
  # The fingerprint above decides, not the place. The repository comes first because keys.openpgp.org
  # leaves the name off until the maintainer confirms the email, and gpg refuses a key with no name.
  curl -fsSL "https://raw.githubusercontent.com/$REPO/main/docs/release-key.asc" -o "$tmp/key.asc" \
    || curl -fsSL "https://keys.openpgp.org/vks/v1/by-fingerprint/$FINGERPRINT" -o "$tmp/key.asc"
  gpg --batch --quiet --import "$tmp/key.asc" 2>/dev/null
  gpg --batch --with-colons --fingerprint 2>/dev/null | grep -q "^fpr:::::::::$FINGERPRINT:" || die "The downloaded key doesn't match the release fingerprint"
  gpg --batch --status-fd 1 --verify "$tmp/SHA256SUMS.asc" "$tmp/SHA256SUMS" 2>/dev/null | grep -q "VALIDSIG $FINGERPRINT" \
    || die "SHA256SUMS is not signed by the FluidMileage release key. Nothing was installed."
  say "Signature OK."
fi

# 2. The file must match its line in the signed list.
want="$(grep " \*\{0,1\}$asset\$" "$tmp/SHA256SUMS" | cut -d' ' -f1)"
[ -n "$want" ] || die "$asset is not listed in SHA256SUMS"
got="$(sha256sum "$tmp/$asset" | cut -d' ' -f1)"
[ "$want" = "$got" ] || die "Checksum mismatch for $asset. Nothing was installed."
say "Checksum OK."

tar -xzf "$tmp/$asset" -C "$tmp"
mkdir -p "$data_home"   # a brand-new account may not have it yet
rm -rf "$app_dir.new"
mv "$tmp/FluidMileage" "$app_dir.new"
rm -rf "$app_dir" && mv "$app_dir.new" "$app_dir"
echo "$version" > "$app_dir/.version"
# The verified tarball carries install.sh, so in-app updates re-run a signed copy.
mkdir -p "$bin_dir" "$data_home/applications" "$data_home/icons/hicolor/256x256/apps"
ln -sf "$app_dir/fluidmileage" "$bin_dir/fluidmileage"
sed "s|^Exec=.*|Exec=$app_dir/fluidmileage|" "$app_dir/$APP_ID.desktop" > "$data_home/applications/$APP_ID.desktop"
cp "$app_dir/icon.png" "$data_home/icons/hicolor/256x256/apps/$APP_ID.png"
# Every size, plus the SVG and one-color versions.
if [ -d "$app_dir/icons/hicolor" ]; then cp -R "$app_dir/icons/hicolor" "$data_home/icons/"; fi
command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$data_home/applications" 2>/dev/null || true
say "Installed to $app_dir"
case ":$PATH:" in *":$bin_dir:"*) ;; *) echo "Add $bin_dir to your PATH to run 'fluidmileage' from a terminal." ;; esac
if command -v ldconfig >/dev/null 2>&1 && ! ldconfig -p 2>/dev/null | grep -q libwebkit2gtk-4.1; then
  echo "FluidMileage needs WebKitGTK 4.1. Install it with your package manager, for example:"
  echo "  Debian/Ubuntu: sudo apt install libwebkit2gtk-4.1-0    Fedora: sudo dnf install webkit2gtk4.1"
fi
say "FluidMileage $version is ready. Updates: open Settings > About and updates in the app, or run this script again."
