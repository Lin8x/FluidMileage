#!/usr/bin/env bash
# Try the Android app on a running emulator or a connected phone: setup, a made-up drive, a
# reminder and a restart. Takes about ten minutes, because the app waits to be sure a drive ended.
#   scripts/test-android.sh [--no-build]   (Needs an emulator; a real phone can't be told where it is.)
source "$(dirname "$0")/lib.sh"
need node keytool
apk=target/FluidMileage-test.apk
if [ "${1:-}" != --no-build ]; then
  [ -d apps/desktop/src-tauri/gen/android ] || tauri android init --ci
  scripts/android-icons.sh
  # The same code and shrinking as a release. Only the page's inspection tools are added.
  tauri android build --apk --target "${ANDROID_TEST_TARGET:-x86_64}" --features tauri/devtools
  tools="$(ls -d "$ANDROID_HOME"/build-tools/* | sort -V | tail -1)"
  ks="$(mktemp -d)/test.p12"
  keytool -genkeypair -keystore "$ks" -storetype PKCS12 -alias test -keyalg RSA -keysize 2048 -validity 30 -dname "CN=Test" -storepass testtest >/dev/null 2>&1
  "$tools/zipalign" -f -p 4 "$(ls apps/desktop/src-tauri/gen/android/app/build/outputs/apk/universal/release/*unsigned.apk | head -1)" "$apk"
  "$tools/apksigner" sign --ks "$ks" --ks-pass pass:testtest "$apk"
fi
if [ "${1:-}" = --build-only ]; then say "Built $apk"; exit 0; fi
need adb
adb uninstall io.github.lin8x.fluidmileage >/dev/null 2>&1 || true
adb install "$apk"
node scripts/test-android.mjs
say "The Android app works"
