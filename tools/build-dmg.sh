#!/usr/bin/env bash
# Builds the macOS installer (.dmg) of cupcraft from an already compiled macOS
# binary: cupcraft.app + a shortcut to /Applications to drag it into.
# Run from the repository root, on macOS (uses sips, iconutil and hdiutil).
#
# Usage: tools/build-dmg.sh <version> <binary> <output.dmg>
#   e.g. tools/build-dmg.sh 0.4.12.4 out/cupcraft-macos-aarch64 out/cupcraft-macos-aarch64.dmg
set -euo pipefail

if [ "$#" -ne 3 ]; then
  echo "usage: $0 <version> <binary> <output.dmg>" >&2
  exit 2
fi
version="$1"
bin="$2"
out="$3"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
app="$work/dmg/cupcraft.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"

install -m755 "$bin" "$app/Contents/MacOS/cupcraft"

# Bundled static FFmpeg next to the executable (cupcraft looks there first).
# Architecture comes from the output name (…-macos-aarch64.dmg / …-macos-x86_64.dmg).
case "$out" in
  *aarch64*) ffplat=macos-aarch64 ;;
  *) ffplat=macos-x86_64 ;;
esac
bash tools/fetch-ffmpeg.sh "$ffplat" "$app/Contents/MacOS"

# Icon: .icns generated from the 256x256 logo.
logo="rust/crates/cupcraft-app/src/logo.png"
iconset="$work/cupcraft.iconset"
mkdir -p "$iconset"
for s in 16 32 128 256; do
  sips -z $s $s "$logo" --out "$iconset/icon_${s}x${s}.png" >/dev/null
  sips -z $((s * 2)) $((s * 2)) "$logo" --out "$iconset/icon_${s}x${s}@2x.png" >/dev/null
done
iconutil -c icns "$iconset" -o "$app/Contents/Resources/cupcraft.icns"

cat > "$app/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>cupcraft</string>
  <key>CFBundleDisplayName</key><string>cupcraft</string>
  <key>CFBundleIdentifier</key><string>com.aitor2010.cupcraft</string>
  <key>CFBundleExecutable</key><string>cupcraft</string>
  <key>CFBundleIconFile</key><string>cupcraft</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>CFBundleVersion</key><string>$version</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.video</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSMicrophoneUsageDescription</key><string>cupcraft usa el microfono para grabar locuciones.</string>
</dict>
</plist>
EOF

# Ad-hoc signature: without any signature Apple Silicon refuses to launch it.
codesign --force --deep --sign - "$app"

ln -s /Applications "$work/dmg/Applications"
rm -f "$out"
# hdiutil sometimes fails on GitHub's macOS runners ("Resource busy") because
# another process is still holding the disk image: wait and try again.
for attempt in 1 2 3 4 5; do
  if hdiutil create -volname "cupcraft" -srcfolder "$work/dmg" -ov -format UDZO "$out"; then
    break
  fi
  if [ "$attempt" -eq 5 ]; then
    echo "hdiutil create failed after $attempt attempts" >&2
    exit 1
  fi
  echo "hdiutil create failed (attempt $attempt), retrying in $((attempt * 10)) s..." >&2
  rm -f "$out"
  # Unmount any cupcraft volume left mounted by the failed attempt.
  hdiutil detach "/Volumes/cupcraft" -force >/dev/null 2>&1 || true
  sleep $((attempt * 10))
done
echo "built $out"
