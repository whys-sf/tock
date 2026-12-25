#!/usr/bin/env bash
# Packages Tock as a universal macOS application bundle, then packs it as a
# zip archive and a drag-to-Applications disk image. Everything lands in dist/.
#
#   scripts/package-macos.sh
#
# Needs Xcode command line tools (lipo, codesign, iconutil, hdiutil, ditto)
# and both Rust targets: aarch64-apple-darwin and x86_64-apple-darwin.

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

APP_NAME="Tock"
EXECUTABLE="tock"
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
DIST="$ROOT/dist"
APP="$DIST/$APP_NAME.app"
ZIP="$DIST/$APP_NAME-$VERSION-macOS-universal.zip"
DMG="$DIST/$APP_NAME-$VERSION-macOS-universal.dmg"

for tool in cargo rustup lipo codesign hdiutil ditto plutil; do
  command -v "$tool" >/dev/null 2>&1 || {
    echo "error: $tool is required" >&2
    exit 1
  }
done

for target in aarch64-apple-darwin x86_64-apple-darwin; do
  if ! rustup target list --installed 2>/dev/null | grep -qx "$target"; then
    echo "error: Rust target $target is missing. Run: rustup target add $target" >&2
    exit 1
  fi
done

if [[ ! -f assets/AppIcon.icns || ! -f assets/icon-256.png ]]; then
  echo "==> Icon assets missing; generating them with scripts/make_icon.py"
  python3 scripts/make_icon.py
fi

echo "==> Building release binaries (arm64 + x86_64)"
cargo build --release --target aarch64-apple-darwin
cargo build --release --target x86_64-apple-darwin

echo "==> Assembling $APP_NAME.app"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
lipo -create \
  target/aarch64-apple-darwin/release/tock \
  target/x86_64-apple-darwin/release/tock \
  -output "$APP/Contents/MacOS/$EXECUTABLE"
chmod 755 "$APP/Contents/MacOS/$EXECUTABLE"
cp assets/AppIcon.icns "$APP/Contents/Resources/AppIcon.icns"
cp packaging/macos/Info.plist "$APP/Contents/Info.plist"
/usr/libexec/PlistBuddy -c "Set :CFBundleShortVersionString $VERSION" "$APP/Contents/Info.plist"
/usr/libexec/PlistBuddy -c "Set :CFBundleVersion $VERSION" "$APP/Contents/Info.plist"
printf 'APPL????' > "$APP/Contents/PkgInfo"
plutil -lint "$APP/Contents/Info.plist"

echo "==> Signing (ad-hoc)"
codesign --force --deep --sign - "$APP"
codesign --verify --deep --strict --verbose=2 "$APP"

echo "==> Packing zip and disk image"
rm -f "$ZIP" "$DMG"
rm -f "$DIST/.DS_Store"
ditto -c -k --keepParent "$APP" "$ZIP"

STAGE="$(mktemp -d)"
cp -R "$APP" "$STAGE/"
ln -s /Applications "$STAGE/Applications"
hdiutil create -quiet -volname "$APP_NAME" -srcfolder "$STAGE" -ov -format UDZO "$DMG"
rm -rf "$STAGE"

echo
echo "Built:"
du -sh "$APP" "$ZIP" "$DMG"
lipo -info "$APP/Contents/MacOS/$EXECUTABLE"
