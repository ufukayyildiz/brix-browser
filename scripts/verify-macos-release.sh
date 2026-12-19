#!/bin/sh
# Verify Gatekeeper artifacts and ensure the manual and automatic releases
# contain the same application before the release service publishes them.
set -eu
dmg=$1
archive=$2
version=$3
case "$4" in aarch64) architecture=arm64 ;; x86_64) architecture=x86_64 ;; *) exit 1 ;; esac
tmp=$(mktemp -d "${TMPDIR:-/tmp}/brix-release-check.XXXXXX")
mounted=
cleanup() {
    if [ -n "$mounted" ]; then
        hdiutil detach "$tmp/image" >/dev/null || return 1
    fi
    rm -rf "$tmp"
}
trap cleanup EXIT

signature() {
    codesign --display --verbose=4 "$1" 2>&1
}
assert_developer_id() {
    details=$(signature "$1")
    printf '%s\n' "$details" | grep -q '^Authority=Developer ID Application:'
}
assert_app() {
    app=$1
    codesign --verify --deep --strict "$app"
    assert_developer_id "$app"
    xcrun stapler validate "$app"
    info="$app/Contents/Info.plist"
    [ "$(/usr/libexec/PlistBuddy -c 'Print CFBundleIdentifier' "$info")" = com.brix.browser ]
    [ "$(/usr/libexec/PlistBuddy -c 'Print CFBundleVersion' "$info")" = "$version" ]
    [ "$(/usr/libexec/PlistBuddy -c 'Print CFBundleShortVersionString' "$info")" = "$version" ]
    [ "$(lipo -archs "$app/Contents/MacOS/brix-browser")" = "$architecture" ]
}
codesign --verify --strict "$dmg"
assert_developer_id "$dmg"
xcrun stapler validate "$dmg"
spctl --assess --type open --context context:primary-signature --verbose "$dmg"
mkdir "$tmp/image" "$tmp/update"
ditto -x -k "$archive" "$tmp/update"
hdiutil attach "$dmg" -readonly -nobrowse -mountpoint "$tmp/image" >/dev/null
mounted=yes
[ "$(readlink "$tmp/image/Applications")" = /Applications ]
manual="$tmp/image/Brix Browser.app"
automatic="$tmp/update/Brix Browser.app"
assert_app "$manual"
assert_app "$automatic"
[ "$(signature "$manual" | awk -F= '$1=="CDHash" {print $2}')" = "$(signature "$automatic" | awk -F= '$1=="CDHash" {print $2}')" ]
printf '%s\n' 'Verified matching Developer ID and notarized Mac release artifacts.'
