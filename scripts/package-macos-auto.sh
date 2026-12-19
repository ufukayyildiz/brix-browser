#!/bin/sh
# Sparkle installs this verified application archive through its XPC helper.
set -eu
project_dir=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
app_path="${1:-$project_dir/src-tauri/target/release/bundle/macos/Brix Browser.app}"
codesign --verify --deep --strict "$app_path"
version=$(/usr/libexec/PlistBuddy -c 'Print CFBundleShortVersionString' "$app_path/Contents/Info.plist")
arch=$(lipo -archs "$app_path/Contents/MacOS/brix-browser")
output_dir="$(dirname "$(dirname "$app_path")")/updater"
mkdir -p "$output_dir"
archive="$output_dir/Brix Browser_${version}_${arch}.app.zip"
ditto -c -k --sequesterRsrc --keepParent "$app_path" "$archive"
unzip -tq "$archive"
echo "$archive"
