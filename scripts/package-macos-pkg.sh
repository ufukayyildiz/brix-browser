#!/bin/sh
# Fixed destination and non-relocatable receipt: reinstallation upgrades the
# existing /Applications/Brix Browser.app instead of creating another copy.
set -eu
project_dir=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
app_path="${1:-$project_dir/src-tauri/target/release/bundle/macos/Brix Browser.app}"
codesign --verify --deep --strict "$app_path"
version=$(/usr/libexec/PlistBuddy -c 'Print CFBundleShortVersionString' "$app_path/Contents/Info.plist")
arch=$(lipo -archs "$app_path/Contents/MacOS/brix-browser")
output_dir="$(dirname "$(dirname "$app_path")")/pkg"
stage_dir=$(mktemp -d "${TMPDIR:-/tmp}/brix-browser-pkg.XXXXXX")
trap 'rm -rf "$stage_dir"' EXIT HUP INT TERM
mkdir -p "$stage_dir/root" "$output_dir"
ditto "$app_path" "$stage_dir/root/Brix Browser.app"
pkgbuild --analyze --root "$stage_dir/root" "$stage_dir/components.plist"
python3 - "$stage_dir/components.plist" <<'PY'
import plistlib
import sys
path = sys.argv[1]
with open(path, 'rb') as source:
    components = plistlib.load(source)
if not isinstance(components, list) or len(components) != 1:
    raise SystemExit('Expected exactly one application bundle')
def fixed(component):
    component['BundleIsRelocatable'] = False
    component['BundleOverwriteAction'] = 'upgrade'
    for child in component.get('ChildBundles', []):
        fixed(child)
fixed(components[0])
with open(path, 'wb') as target:
    plistlib.dump(components, target)
PY
pkgbuild --root "$stage_dir/root" --component-plist "$stage_dir/components.plist" --install-location /Applications --identifier com.brix.browser --version "$version" "$output_dir/Brix Browser_${version}_${arch}.pkg"
echo "$output_dir/Brix Browser_${version}_${arch}.pkg"
