#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
cargo build --release --locked
mkdir -p dist
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
app="$stage/Eclipse.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp -X target/release/eclipse-lanes "$app/Contents/MacOS/Eclipse"
cp -X assets/*.txt LICENSE "$app/Contents/Resources/"
cp -X assets/Eclipse.icns "$app/Contents/Resources/"
cat > "$app/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>Eclipse</string>
<key>CFBundleIdentifier</key><string>io.github.odripads.eclipse-lanes</string>
<key>CFBundleName</key><string>Eclipse</string>
<key>CFBundleIconFile</key><string>Eclipse</string>
<key>CFBundleShortVersionString</key><string>0.1.0</string>
<key>CFBundleVersion</key><string>1</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>NSHighResolutionCapable</key><false/>
</dict></plist>
PLIST
codesign --force --sign - "$app"
codesign --verify --strict "$app"
ditto -c -k --keepParent --norsrc "$app" dist/Eclipse-macOS.zip
ditto --norsrc --noextattr "$app" dist/Eclipse.app
find dist/Eclipse.app -name '._*' -delete
codesign --verify --strict dist/Eclipse.app
