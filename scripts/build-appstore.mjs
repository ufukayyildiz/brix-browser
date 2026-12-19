import { execFileSync } from 'node:child_process';
import { chmodSync, mkdtempSync, readFileSync, writeFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

if (process.platform !== 'darwin') throw new Error('App Store packaging requires macOS.');
const root = fileURLToPath(new URL('../', import.meta.url));
const profile = process.env.BRIX_APPSTORE_PROFILE;
if (!profile) throw new Error('Set BRIX_APPSTORE_PROFILE to the Mac App Store provisioning profile.');
const { version } = JSON.parse(readFileSync(join(root, 'src-tauri/tauri.conf.json'), 'utf8'));
const config = JSON.parse(readFileSync(join(root, 'src-tauri/tauri.appstore.conf.json'), 'utf8'));
const scratch = mkdtempSync(join(tmpdir(), 'brix-appstore-'));
const app = join(root, 'src-tauri/target/release/bundle/macos/Brix Browser.app');
const output = resolve(process.env.BRIX_APPSTORE_OUTPUT || join(root, 'src-tauri/target/release/bundle/appstore'));
const env = { ...process.env, BRIX_DISTRIBUTION: 'appstore' };
const run = (command, args) => execFileSync(command, args, { cwd: root, env, stdio: 'inherit' });
try {
  const embeddedProfile = join(scratch, 'embedded.provisionprofile');
  writeFileSync(embeddedProfile, readFileSync(resolve(profile)));
  chmodSync(embeddedProfile, 0o644);
  config.bundle.macOS.files = { 'embedded.provisionprofile': embeddedProfile };
  const path = join(scratch, 'appstore.json');
  writeFileSync(path, JSON.stringify(config), { mode: 0o600 });
  // Validate the profile before requesting a potentially slow signed build.
  run('python3', [join(root, 'scripts/verify-appstore.py'), '--profile', embeddedProfile]);
  run(process.execPath, [join(root, 'node_modules/@tauri-apps/cli/tauri.js'), 'build',
    '--bundles', 'app', '--config', path, '--', '--locked', '--no-default-features']);
  run('python3', [join(root, 'scripts/verify-appstore.py'), '--app', app]);
  run('mkdir', ['-p', output]);
  const pkg = join(output, `Brix-Browser-${version}-${config.bundle.macOS.bundleVersion}-arm64-AppStore.pkg`);
  run('xcrun', ['productbuild', '--sign',
    '3rd Party Mac Developer Installer: UFUK AYYILDIZ (59D2753H36)',
    '--component', app, '/Applications', pkg]);
  run('pkgutil', ['--check-signature', pkg]);
  console.log(`App Store package: ${pkg}`);
} finally {
  rmSync(scratch, { recursive: true, force: true });
}
