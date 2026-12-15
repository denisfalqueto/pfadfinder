#!/bin/bash
set -eu
cd "$(dirname "$0")"
signing_identity=-
if [[ -f .native-signing-identity ]]; then
  signing_identity=$(cat .native-signing-identity)
fi
signing_identity=${PFADFINDER_SIGNING_IDENTITY:-$signing_identity}
(cd native && cargo build --release --locked --target-dir ../target)
binary=pfadfinder-native
product="Pfadfinder Native"
identifier=de.nick-friedrich.pfadfinder.native
bundle="target/$product.app/Contents"
mkdir -p "$bundle/MacOS" "$bundle/Resources" target/Pfadfinder.iconset
cp "target/release/$binary" "$bundle/MacOS/Pfadfinder"
for size in 16 32 128 256 512; do
  sips -z "$size" "$size" icons/icon.png --out "target/Pfadfinder.iconset/icon_${size}x${size}.png" >/dev/null
  sips -z "$((size*2))" "$((size*2))" icons/icon.png --out "target/Pfadfinder.iconset/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns target/Pfadfinder.iconset -o "$bundle/Resources/Compass.icns"
cat > "$bundle/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>Pfadfinder</string>
<key>CFBundleIconFile</key><string>Compass.icns</string>
<key>CFBundleIdentifier</key><string>$identifier</string>
<key>CFBundleName</key><string>$product</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleVersion</key><string>2</string>
<key>NSDownloadsFolderUsageDescription</key><string>Pfadfinder needs access to show and search files in Downloads.</string>
<key>CFBundleShortVersionString</key><string>0.1.0</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
codesign --force --timestamp=none --sign "$signing_identity" "target/$product.app"
codesign --verify --strict "target/$product.app"
touch "target/$product.app"
