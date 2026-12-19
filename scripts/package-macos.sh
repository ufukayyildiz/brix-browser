#!/bin/sh
# Package an already-built .app without mounting a temporary writable image.
# Useful when Finder or a running app keeps Tauri's DMG staging volume busy.
set -eu
project_dir=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
app_path="${1:-$project_dir/src-tauri/target/release/bundle/macos/Brix Browser.app}"
[ -d "$app_path" ] || { echo 'Build the Mac app first: npm run app:build -- --bundles app' >&2; exit 1; }
version=$(/usr/libexec/PlistBuddy -c 'Print CFBundleShortVersionString' "$app_path/Contents/Info.plist")
arch=$(lipo -archs "$app_path/Contents/MacOS/brix-browser")
output_path="$(dirname "$(dirname "$app_path")")/dmg/Brix Browser_${version}_${arch}.dmg"
codesign --verify --deep --strict "$app_path"
stage_dir=$(mktemp -d "${TMPDIR:-/tmp}/brix-browser-dmg.XXXXXX")
trap 'rm -rf "$stage_dir"' EXIT HUP INT TERM
ditto "$app_path" "$stage_dir/Brix Browser.app"
ln -s /Applications "$stage_dir/Applications"
mkdir -p "$(dirname "$output_path")"
hdiutil create -volname 'Brix Browser' -srcfolder "$stage_dir" -ov -format UDZO "$output_path"
identity=${APPLE_SIGNING_IDENTITY:--}
if [ "$identity" != '-' ]; then
    codesign --display --verbose=4 "$app_path" 2>&1 | grep -q '^Authority=Developer ID Application:' || {
        echo 'The disk image must contain a Developer ID Application build.' >&2
        exit 1
    }
    codesign --force --sign "$identity" --timestamp "$output_path"
    codesign --verify --strict "$output_path"
fi
hdiutil verify "$output_path"
echo "$output_path"
