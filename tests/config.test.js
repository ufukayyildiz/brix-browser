import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

test('remote tabs cannot inherit local-shell capabilities', () => {
  const capability = JSON.parse(readFileSync(new URL('../src-tauri/capabilities/chrome.json', import.meta.url)));
  assert.deepEqual(capability.webviews, ['main']);
  assert.equal(capability.remote, undefined);
  assert.equal(capability.windows, undefined);
  assert.equal(capability.local, true);
  assert.ok(capability.permissions.every((permission) => permission.startsWith('core:event:')));
});

test('the shell remains bundled and cannot embed remote pages', () => {
  const config = JSON.parse(readFileSync(new URL('../src-tauri/tauri.conf.json', import.meta.url)));
  assert.equal(config.build.frontendDist, '../dist');
  assert.deepEqual(config.app.windows, []);
  assert.match(config.app.security.csp, /frame-src 'none'/);
  assert.match(config.app.security.csp, /script-src 'self'/);
  assert.ok(!config.app.security.csp.includes('unsafe-eval'));
});

test('Mac package limits filesystem grants to Downloads and folders selected by the user', () => {
  const config = JSON.parse(readFileSync(new URL('../src-tauri/tauri.conf.json', import.meta.url)));
  assert.equal(config.bundle.macOS.entitlements, 'Entitlements.plist');
  const plist = readFileSync(new URL('../src-tauri/Entitlements.plist', import.meta.url), 'utf8');
  const grants = [...plist.matchAll(/<key>([^<]+)<\/key>\s*<true\s*\/>/g)].map(match => match[1]).sort();
  assert.deepEqual(grants, [
    'com.apple.security.app-sandbox',
    'com.apple.security.files.bookmarks.app-scope',
    'com.apple.security.files.downloads.read-write',
    'com.apple.security.files.user-selected.read-write',
    'com.apple.security.network.client',
  ]);
  assert.equal([...plist.matchAll(/<key>/g)].length, grants.length + 1);
  assert.match(plist, /<key>com.apple.security.temporary-exception.mach-lookup.global-name<\/key>/);
  assert.deepEqual([...plist.matchAll(/<string>([^<]+)<\/string>/g)].map(match => match[1]), ['com.brix.browser-spks','com.brix.browser-spki']);
});
