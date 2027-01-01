#!/usr/bin/env bash
# Build release files into dist/ with their final (stable) names.
#   scripts/build.sh [desktop|android|all]
# TAURI_ARGS and TAURI_TARGET (for example x86_64-pc-windows-gnu) are passed on to Tauri.
source "$(dirname "$0")/lib.sh"
need cargo
mkdir -p dist
os="$(uname -s)"; arch="$(uname -m)"; [ "$arch" = arm64 ] && arch=aarch64

desktop() {
  say "Desktop ($os $arch)"
  # shellcheck disable=SC2086
  tauri build ${TAURI_TARGET:+--target $TAURI_TARGET} ${TAURI_ARGS:-}
  rel=target/${TAURI_TARGET:+$TAURI_TARGET/}release
  b=$rel/bundle
  case "$os" in
    Linux)
      deb_arch=$([ "$arch" = x86_64 ] && echo amd64 || echo arm64)
      cp "$b"/deb/*.deb "dist/FluidMileage-linux-$deb_arch.deb"
      cp "$b"/rpm/*.rpm "dist/FluidMileage-linux-$arch.rpm"
      cp "$b"/appimage/*.AppImage "dist/FluidMileage-linux-$arch.AppImage"
      for s in "$b"/appimage/*.AppImage.sig; do [ -f "$s" ] && cp "$s" "dist/FluidMileage-linux-$arch.AppImage.sig"; done
      # Plain tarball for install.sh, COPR and anyone who wants no package manager.
      t="$(mktemp -d)/FluidMileage"; mkdir -p "$t"
      cp "$rel/fluidmileage" "$t/"
      cp packaging/linux/io.github.lin8x.fluidmileage.desktop packaging/linux/io.github.lin8x.fluidmileage.metainfo.xml install.sh LICENSE "$t/"
      sed -i "s/@VERSION@/$VERSION/; s/@DATE@/$(date +%F)/" "$t/io.github.lin8x.fluidmileage.metainfo.xml"
      cp apps/desktop/src-tauri/icons/128x128@2x.png "$t/icon.png"
      cp -R packaging/linux/icons "$t/"
      tar -C "$(dirname "$t")" -czf "dist/FluidMileage-linux-$arch.tar.gz" FluidMileage
      ;;
    MINGW* | MSYS* | CYGWIN*)
      cp "$b"/nsis/*-setup.exe dist/FluidMileage-windows-x64-setup.exe
      for s in "$b"/nsis/*-setup.exe.sig; do [ -f "$s" ] && cp "$s" dist/FluidMileage-windows-x64-setup.exe.sig; done
      cp "$b"/msi/*.msi dist/FluidMileage-windows-x64.msi
      t="$(mktemp -d)"; cp "$rel/fluidmileage.exe" "$t/FluidMileage.exe"; cp LICENSE "$t/"
      echo "This file makes FluidMileage portable: it updates itself in place." > "$t/portable.txt"
      rm -f dist/FluidMileage-windows-x64-portable.zip
      (cd "$t" && 7z a -tzip "$ROOT/dist/FluidMileage-windows-x64-portable.zip" . >/dev/null)
      ;;
    *) die "There is no $os build yet (see the README)" ;;
  esac
}

android() {
  say "Android"
  [ -d apps/desktop/src-tauri/gen/android ] || tauri android init --ci
  scripts/android-icons.sh
  scripts/android-signing.sh
  tauri android build --apk
  apk="$(ls apps/desktop/src-tauri/gen/android/app/build/outputs/apk/universal/release/*.apk | head -1)"
  cp "$apk" dist/FluidMileage.apk
  # Android refuses an update whose number didn't go up, so make sure the version got in.
  aapt="$(ls "$ANDROID_HOME"/build-tools/*/aapt2 | sort -V | tail -1)"
  "$aapt" dump badging dist/FluidMileage.apk | grep -q "versionName='$VERSION'" || die "The APK doesn't have version $VERSION in it"
}

case "${1:-all}" in
  desktop) desktop ;; android) android ;; all) desktop; android ;;
  -h | --help) sed -n '2,4p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
  *) die "unknown platform $1" ;;
esac
ls -la dist
