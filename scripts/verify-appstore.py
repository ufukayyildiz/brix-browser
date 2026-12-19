#!/usr/bin/env python3
"""Check the Store profile and the actual signed artifact, without launching it."""
import argparse
import datetime
import plistlib
import stat
import subprocess
import tempfile
from pathlib import Path

TEAM = '59D2753H36'
BUNDLE = 'com.brix.browser'
parser = argparse.ArgumentParser()
parser.add_argument('--profile', type=Path)
parser.add_argument('--app', type=Path)
args = parser.parse_args()
profile_path = args.profile or args.app / 'Contents/embedded.provisionprofile'
profile = plistlib.loads(subprocess.check_output(['security', 'cms', '-D', '-i', str(profile_path)]))
assert profile['TeamIdentifier'] == [TEAM], 'Unexpected profile team'
assert profile['Platform'] == ['OSX'], 'Expected a macOS profile'
assert profile['ExpirationDate'] > datetime.datetime.now(datetime.timezone.utc).replace(tzinfo=None), 'Profile expired'
assert profile['Entitlements']['com.apple.application-identifier'] == f'{TEAM}.{BUNDLE}'
assert not profile['Entitlements'].get('get-task-allow', False), 'Development profile is not allowed'
assert not profile.get('ProvisionedDevices'), 'Expected a Store distribution profile'
print(f"Valid Store profile: {profile['Name']} ({profile['UUID']})")

if args.app:
    app = args.app
    contents = app / 'Contents'
    for path in (app, *app.rglob('*')):
        mode = path.lstat().st_mode
        if stat.S_ISREG(mode):
            assert mode & stat.S_IROTH, f'Store bundle file must be readable by any user: {path.relative_to(app)}'
        if stat.S_ISDIR(mode):
            assert mode & (stat.S_IROTH | stat.S_IXOTH) == (stat.S_IROTH | stat.S_IXOTH), f'Store bundle directory must be accessible by any user: {path.relative_to(app)}'
    info = plistlib.loads((contents / 'Info.plist').read_bytes())
    assert info['CFBundleIdentifier'] == BUNDLE
    assert set(info.get('CFBundleLocalizations', [])) == {'en', 'tr'}, 'Store package must declare Turkish and English'
    assert not any(key.startswith('SU') for key in info), 'Sparkle settings in Store bundle'
    assert info.get('ITSAppUsesNonExemptEncryption') is False
    assert not list(contents.rglob('Sparkle.framework')), 'Sparkle framework in Store bundle'
    binary = contents / 'MacOS' / info['CFBundleExecutable']
    links = subprocess.check_output(['otool', '-L', str(binary)], text=True)
    assert 'Sparkle' not in links
    subprocess.run(['codesign', '--verify', '--strict', '--deep', '--verbose=2', str(app)], check=True)
    details = subprocess.run(['codesign', '-dvv', str(app)], capture_output=True, text=True, check=True).stderr
    assert f'TeamIdentifier={TEAM}' in details
    assert 'Authority=3rd Party Mac Developer Application:' in details
    ent = plistlib.loads(subprocess.check_output(
        ['codesign', '-d', '--entitlements', '-', '--xml', str(app)], stderr=subprocess.DEVNULL
    ))
    expected = {'com.apple.security.app-sandbox': True, 'com.apple.security.network.client': True,
                'com.apple.security.files.bookmarks.app-scope': True,
                'com.apple.security.files.downloads.read-write': True,
                'com.apple.security.files.user-selected.read-write': True,
                'com.apple.application-identifier': f'{TEAM}.{BUNDLE}', 'com.apple.developer.team-identifier': TEAM}
    assert ent == expected, f'Unexpected Store entitlements: {ent}'
    with tempfile.TemporaryDirectory(prefix='brix-store-cert-') as temporary:
        cert_prefix = str(Path(temporary) / 'certificate')
        subprocess.run(['codesign', '-d', '--extract-certificates=' + cert_prefix, str(app)], check=True, capture_output=True)
        assert Path(cert_prefix + '0').read_bytes() in profile['DeveloperCertificates'], 'Signing certificate is absent from profile'
    print(f"Verified Store app {info['CFBundleShortVersionString']} ({info['CFBundleVersion']}); Sandbox enabled; external updater excluded.")
