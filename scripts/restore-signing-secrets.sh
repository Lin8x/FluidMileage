#!/usr/bin/env bash
# Put the signing keys from the encrypted offline backup back into GitHub secrets
# (for a new repository, or after secrets were deleted). Nothing is written to disk unencrypted
# outside a private temp dir that's wiped on exit.
#
#   scripts/restore-signing-secrets.sh ~/Lin8x-signing-backup/fluidmileage/fluidmileage-signing-keys-*.tar.gpg
set -euo pipefail
umask 077
REPO="${FM_REPO:-Lin8x/FluidMileage}"
archive="${1:?path to the .tar.gpg backup}"
work="$(mktemp -d)"
trap 'find "$work" -type f -exec shred -u {} + 2>/dev/null || true; rm -rf "$work"' EXIT INT TERM
if [ -n "${LIN8X_SIGNING_PASSPHRASE:-}" ]; then printf '%s' "$LIN8X_SIGNING_PASSPHRASE" > "$work/pass"
else head -n1 "$HOME/.config/lin8x/signing-passphrase" | tr -d '\r\n' > "$work/pass"; fi
gpg --batch --quiet --no-symkey-cache --pinentry-mode loopback --passphrase-file "$work/pass" --decrypt "$archive" | tar -C "$work" -xf -
b="$work/backup"
set_secret() { gh secret set "$1" --repo "$REPO" < "$2" >/dev/null && echo "restored $1"; }
set_secret GPG_PRIVATE_KEY "$b/gpg-release-private.asc"
set_secret GPG_PASSPHRASE "$work/pass"
GNUPGHOME="$work/g" && mkdir -p "$GNUPGHOME" && export GNUPGHOME
gpg --batch --import "$b/gpg-release-public.asc" 2>/dev/null
gpg --batch --with-colons --list-keys | awk -F: '/^fpr:/ {printf "%s", $10; exit}' > "$work/fpr"
set_secret GPG_FINGERPRINT "$work/fpr"
base64 < "$b/fluidmileage-release.p12" | tr -d '\n' > "$work/ks"
set_secret ANDROID_KEYSTORE_B64 "$work/ks"
set_secret ANDROID_KEYSTORE_PASSWORD "$work/pass"
set_secret ANDROID_KEY_PASSWORD "$work/pass"
printf 'fluidmileage' > "$work/alias" && set_secret ANDROID_KEY_ALIAS "$work/alias"
set_secret TAURI_SIGNING_PRIVATE_KEY "$b/tauri-updater.key"
set_secret TAURI_SIGNING_PRIVATE_KEY_PASSWORD "$work/pass"
echo "All signing secrets restored to $REPO."
