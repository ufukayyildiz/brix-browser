#!/bin/sh
# Complete notarization with a local notarytool Keychain profile or CI credentials.
set -eu
artifact=$1
case "$artifact" in
    *.app) upload=$(mktemp -d "${TMPDIR:-/tmp}/brix-notary.XXXXXX") ;;
    *.dmg) upload= ;;
    *) echo 'Expected a signed .app or .dmg' >&2; exit 1 ;;
esac
trap '[ -z "$upload" ] || rm -rf "$upload"' EXIT
if [ -n "$upload" ]; then
    ditto -c -k --sequesterRsrc --keepParent "$artifact" "$upload/BrixBrowser.zip"
    submission="$upload/BrixBrowser.zip"
else
    submission=$artifact
fi
if [ -n "${BRIX_NOTARY_PROFILE:-}" ]; then
    xcrun notarytool submit "$submission" --keychain-profile "$BRIX_NOTARY_PROFILE" --wait
elif [ -n "${APPLE_ID:-}" ] && [ -n "${APPLE_PASSWORD:-}" ] && [ -n "${APPLE_TEAM_ID:-}" ]; then
    xcrun notarytool submit "$submission" --apple-id "$APPLE_ID" --password "$APPLE_PASSWORD" --team-id "$APPLE_TEAM_ID" --wait
else
    echo 'Set BRIX_NOTARY_PROFILE to an authorized notarytool Keychain profile.' >&2
    exit 1
fi
xcrun stapler staple "$artifact"
xcrun stapler validate "$artifact"
