#!/bin/sh
set -eu
project=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
build=$(mktemp -d "${TMPDIR:-/tmp}/brix-download-tests.XXXXXX")
if [ "$#" = 0 ]; then
    trap 'rm -rf "$build"' EXIT
    xcrun clang -Werror -fobjc-arc -mmacosx-version-min=12.0 -framework AppKit -framework WebKit "$project/tests/native/download-guard.m" -o "$build/check"
    "$build/check"
    exit
fi
app="$build/Brix Download Check.app"
mkdir -p "$app/Contents/MacOS"
xcrun clang -Werror -fobjc-arc -mmacosx-version-min=12.0 -framework AppKit -framework WebKit "$project/tests/native/download-guard.m" -o "$app/Contents/MacOS/check"
python3 - "$app" "$build/entitlements.plist" <<'PY'
import pathlib,plistlib,sys
app=pathlib.Path(sys.argv[1]); (app/'Contents/Info.plist').write_bytes(plistlib.dumps({'CFBundleIdentifier':'com.brix.browser.downloadcheck','CFBundleExecutable':'check','CFBundleName':'Brix Download Check','CFBundlePackageType':'APPL','NSAppTransportSecurity':{'NSAllowsArbitraryLoads':False,'NSAllowsArbitraryLoadsInWebContent':False,'NSAllowsLocalNetworking':False}}))
pathlib.Path(sys.argv[2]).write_bytes(plistlib.dumps({'com.apple.security.app-sandbox':True,'com.apple.security.network.client':True}))
PY
codesign --force --sign "${APPLE_SIGNING_IDENTITY:--}" --options runtime --entitlements "$build/entitlements.plist" "$app"
codesign --verify --deep --strict "$app"
open -W -n --stdout "$build/stdout.log" --stderr "$build/stderr.log" "$app" --args "$1"
cat "$build/stdout.log" "$build/stderr.log"
python3 - "$build/stdout.log" <<'PY'
import json,pathlib,sys
lines=pathlib.Path(sys.argv[1]).read_text().splitlines(); payload=next(line.split('=',1)[1] for line in lines if line.startswith('BRIX_DOWNLOAD_RESULTS=')); data=json.loads(payload); cases=[row for row in data if 'case' in row]; assert len(cases)==4 and all(row['passed'] for row in cases); print(json.dumps(data,indent=2))
PY
printf '%s\n' "Native runtime test app: $app"
