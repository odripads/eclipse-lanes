#!/bin/sh
# Builds Eclipse.app (a double-click launcher for the Godot client) onto the Desktop.
# The icon is a crop of the title key art (godot/assets/game/art/menu.jpg) with the game's
# name; needs rsvg-convert (Homebrew librsvg). Usage: sh tools/launcher/make.sh
# NOTE: every rebuild is a new ad-hoc signature, so macOS forgets the launcher's Screen
# Recording permission (Settings still shows "Eclipse" on, for the old build). After a
# rebuild run: tccutil reset ScreenCapture com.odripads.eclipse-launcher, then approve the
# prompt once and relaunch the game.
set -e
here=$(cd "$(dirname "$0")" && pwd)
tmp=$(mktemp -d)
sips -c 320 320 --cropOffset 0 730 "$here/../../godot/assets/game/art/menu.jpg" --out "$tmp/crop.jpg" >/dev/null
sed "s|crop.jpg|$tmp/crop.jpg|" "$here/icon.svg" > "$tmp/icon.svg"
rsvg-convert -w 1024 -h 1024 "$tmp/icon.svg" -o "$tmp/icon.png"
mkdir -p "$tmp/Eclipse.iconset"
for s in 16 32 128 256 512; do
	sips -z $s $s "$tmp/icon.png" --out "$tmp/Eclipse.iconset/icon_${s}x${s}.png" >/dev/null
	d=$((s * 2)); sips -z $d $d "$tmp/icon.png" --out "$tmp/Eclipse.iconset/icon_${s}x${s}@2x.png" >/dev/null
done
iconutil -c icns "$tmp/Eclipse.iconset" -o "$tmp/Eclipse.icns"
osacompile -o "$tmp/Eclipse.app" "$here/eclipse.applescript"
cp "$tmp/Eclipse.icns" "$tmp/Eclipse.app/Contents/Resources/applet.icns"
/usr/libexec/PlistBuddy -c "Set :CFBundleIdentifier com.odripads.eclipse-launcher" "$tmp/Eclipse.app/Contents/Info.plist" 2>/dev/null \
	|| /usr/libexec/PlistBuddy -c "Add :CFBundleIdentifier string com.odripads.eclipse-launcher" "$tmp/Eclipse.app/Contents/Info.plist"
/usr/libexec/PlistBuddy -c "Add :LSUIElement bool true" "$tmp/Eclipse.app/Contents/Info.plist"
# osacompile's applet names a default icon in Assets.car, which wins over applet.icns
/usr/libexec/PlistBuddy -c "Delete :CFBundleIconName" "$tmp/Eclipse.app/Contents/Info.plist" 2>/dev/null || true
rm -f "$tmp/Eclipse.app/Contents/Resources/Assets.car"
codesign --force --deep -s - "$tmp/Eclipse.app"
rm -rf "$HOME/Desktop/Eclipse.app"
cp -R "$tmp/Eclipse.app" "$HOME/Desktop/"
rm -rf "$tmp"
touch "$HOME/Desktop/Eclipse.app"
/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister -f "$HOME/Desktop/Eclipse.app"
echo "Eclipse.app is on the Desktop"
