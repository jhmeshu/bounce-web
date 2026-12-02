#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")/../.." && pwd)"
DESKTOP_DIR="$ROOT_DIR/desktop"
OUT_DIR="$ROOT_DIR/dist-desktop"
APP_NAME="Bounce Zero"
BUNDLE_ID="com.bouncezero.desktop"
APP_DIR="$OUT_DIR/$APP_NAME.app"
DMG_STAGING="$OUT_DIR/dmg-staging"
DMG_PATH="$OUT_DIR/Bounce-Zero-macOS.dmg"

echo "==> Building release binary..."
cd "$DESKTOP_DIR"
cargo build --release

BIN_PATH="$DESKTOP_DIR/target/release/bounce-zero"
if [[ ! -f "$BIN_PATH" ]]; then
  echo "Error: release binary not found at $BIN_PATH"
  exit 1
fi

echo "==> Creating .app bundle at $APP_DIR..."
rm -rf "$APP_DIR" "$DMG_STAGING" "$DMG_PATH"
mkdir -p "$APP_DIR/Contents/MacOS" "$APP_DIR/Contents/Resources"

cp "$BIN_PATH" "$APP_DIR/Contents/MacOS/bounce-zero"
chmod +x "$APP_DIR/Contents/MacOS/bounce-zero"

# Generate AppIcon.icns from public/assets/bouncesplash.png if available
SRC_PNG="$ROOT_DIR/public/assets/bouncesplash.png"
if [[ -f "$SRC_PNG" ]] && command -v sips >/dev/null && command -v iconutil >/dev/null; then
  ICONSET_DIR="$OUT_DIR/AppIcon.iconset"
  rm -rf "$ICONSET_DIR"
  mkdir -p "$ICONSET_DIR"
  # Create a square 1024x1024 padded PNG first
  SQUARE_PNG="$OUT_DIR/icon_square.png"
  sips -z 1024 1024 "$SRC_PNG" --out "$SQUARE_PNG" >/dev/null 2>&1 || cp "$SRC_PNG" "$SQUARE_PNG"
  for sz in 16 32 128 256 512; do
    sips -z $sz $sz "$SQUARE_PNG" --out "$ICONSET_DIR/icon_${sz}x${sz}.png" >/dev/null 2>&1
    dbl=$((sz * 2))
    sips -z $dbl $dbl "$SQUARE_PNG" --out "$ICONSET_DIR/icon_${sz}x${sz}@2x.png" >/dev/null 2>&1
  done
  iconutil -c icns "$ICONSET_DIR" -o "$APP_DIR/Contents/Resources/AppIcon.icns" || true
  rm -rf "$ICONSET_DIR" "$SQUARE_PNG"
fi

cat > "$APP_DIR/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key>
  <string>$APP_NAME</string>
  <key>CFBundleDisplayName</key>
  <string>$APP_NAME</string>
  <key>CFBundleIdentifier</key>
  <string>$BUNDLE_ID</string>
  <key>CFBundleVersion</key>
  <string>1.0.0</string>
  <key>CFBundleShortVersionString</key>
  <string>1.0.0</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleExecutable</key>
  <string>bounce-zero</string>
  <key>CFBundleIconFile</key>
  <string>AppIcon</string>
  <key>LSMinimumSystemVersion</key>
  <string>12.0</string>
  <key>NSHighResolutionCapable</key>
  <true/>
</dict>
</plist>
EOF

echo "==> Ad-hoc code signing..."
codesign --force --deep --sign - "$APP_DIR"

echo "==> Creating DMG installer at $DMG_PATH..."
mkdir -p "$DMG_STAGING"
cp -R "$APP_DIR" "$DMG_STAGING/"
ln -s /Applications "$DMG_STAGING/Applications"

hdiutil create \
  -volname "$APP_NAME" \
  -srcfolder "$DMG_STAGING" \
  -ov \
  -format UDZO \
  "$DMG_PATH"

rm -rf "$DMG_STAGING"
echo "==> Done! Installer created at: $DMG_PATH"
