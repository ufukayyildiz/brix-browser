#!/bin/sh
# Tauri applies the host entitlements to nested XPC services. Sparkle's installer
# must be signed separately, then the framework and host sealed inside-out.
set -eu
app_path=$1
project_dir=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
identity=${APPLE_SIGNING_IDENTITY:--}
framework="$app_path/Contents/Frameworks/Sparkle.framework"
[ -d "$framework" ] || { echo 'Sparkle framework is missing' >&2; exit 1; }
temporary=$(mktemp -d "${TMPDIR:-/tmp}/brix-final-sign.XXXXXX")
trap 'rm -rf "$temporary"' EXIT HUP INT TERM
python3 - "$project_dir/src-tauri/Entitlements.plist" "$app_path/Contents/Info.plist" "$temporary" <<'PY'
import plistlib,sys,pathlib
source,info,target=map(pathlib.Path,sys.argv[1:])
d=plistlib.loads(source.read_bytes());identifier=plistlib.loads(info.read_bytes())['CFBundleIdentifier']
d['com.apple.security.temporary-exception.mach-lookup.global-name']=[identifier+'-spks',identifier+'-spki']
(target/'host.plist').write_bytes(plistlib.dumps(d))
(target/'helper.plist').write_bytes(plistlib.dumps({}))
PY
# The host already has network access; the optional downloader service is unused.
rm -rf "$framework/Versions/B/XPCServices/Downloader.xpc"
sign() {
    if [ "$identity" != '-' ]; then
        set -- --timestamp "$@"
    fi
    codesign --force --sign "$identity" --options runtime "$@"
}
sign --entitlements "$temporary/helper.plist" "$framework/Versions/B/XPCServices/Installer.xpc"
sign --entitlements "$temporary/helper.plist" "$framework/Versions/B/Autoupdate"
sign --entitlements "$temporary/helper.plist" "$framework/Versions/B/Updater.app"
sign "$framework"
sign --entitlements "$temporary/host.plist" "$app_path"
codesign --verify --deep --strict "$app_path"
