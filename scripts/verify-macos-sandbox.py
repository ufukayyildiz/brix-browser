"""Read-only check of the running Mac app's kernel sandbox policy.

Uses the system diagnostic API externally; no private API is shipped in the app.
No probe files are created. Existing paths supply both positive/negative controls.
"""
import ctypes
import json
import pathlib
import subprocess
import sys

if sys.platform != 'darwin':
    raise SystemExit('This check requires macOS and a running installed app.')
executable = '/Applications/Brix Browser.app/Contents/MacOS/brix-browser'
rows = subprocess.check_output(['ps', '-axo', 'pid=,comm='], text=True).splitlines()
pids = [int(row.strip().split(None, 1)[0]) for row in rows if row.strip().split(None, 1)[-1] == executable]
assert len(pids) == 1, f'Expected one installed instance; found {len(pids)}'
library = ctypes.CDLL('/usr/lib/libsandbox.1.dylib')
check = library.sandbox_check
check.argtypes = [ctypes.c_int, ctypes.c_char_p, ctypes.c_int]
check.restype = ctypes.c_int
no_report = ctypes.c_int.in_dll(library, 'SANDBOX_CHECK_NO_REPORT').value
home = pathlib.Path.home()
root = home / 'Library/Containers/com.brix.browser/Data/Library/Application Support/com.brix.browser'
allowed = root / 'session.json'
assert allowed.is_file(), 'No sandbox session exists yet'
outside = {
    'Desktop': home / 'Desktop', 'Documents': home / 'Documents',
    'Home': home,
    'Application bundle': pathlib.Path('/Applications/Brix Browser.app/Contents/Info.plist'),
    'Shared temporary directory': pathlib.Path('/private/tmp'),
}
def permission(path):
    assert path.exists(), f'Policy probe must exist: {path}'
    result = check(pids[0], b'file-write-data', 1 | no_report, ctypes.c_char_p(str(path.resolve()).encode()))
    assert result in (0, 1), f'System policy query failed: {result}'
    return result == 0

result = {
    'sandboxed': check(pids[0], None, 0) == 1,
    'ownSessionWritable': permission(allowed),
    'downloadsWritable': permission(home / 'Downloads'),
    'outsideWritable': {label: permission(path) for label, path in outside.items()},
}
print(json.dumps(result, indent=2))
assert result['sandboxed'] and result['ownSessionWritable'] and result['downloadsWritable']
assert not any(result['outsideWritable'].values()), 'Unexpected external write permission'
