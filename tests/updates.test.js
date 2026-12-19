import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { translate } from '../src/i18n.js';
import { updateMessage, platformName } from '../src/updates-ui.js';

test('an unavailable release is never described as up to date', () => {
  assert.match(updateMessage({ status: 'unavailable' }), /kararlı bir güncelleme yok/);
  assert.doesNotMatch(updateMessage({ status: 'unavailable' }), /En güncel/);
  assert.match(updateMessage({ status: 'current' }), /En güncel/);
  assert.match(updateMessage({ status: 'available', version: '0.2.0' }), /0\.2\.0/);
  assert.throws(() => updateMessage({ status: 'unknown' }));
});

test('version details identify the Mac package architecture', () => {
  assert.equal(platformName('macos', 'aarch64'), 'macOS · Apple Silicon');
  assert.equal(platformName('macos', 'x86_64'), 'macOS · Intel');
});

test('native update states have in-app status messages', () => {
  assert.match(updateMessage({ status: 'native' }), /uygulama içinde/);
  assert.match(updateMessage({ status: 'inProgress' }, 'en'), /in progress/);
});

test('the Mac updater uses the release service and a 12-hour automatic schedule', () => {
  const plist = readFileSync(new URL('../src-tauri/Info-Direct.plist', import.meta.url), 'utf8');
  const { origin } = JSON.parse(readFileSync(new URL('../src/update-service.json', import.meta.url), 'utf8'));
  assert.equal(plist.match(/<key>SUFeedURL<\/key>\s*<string>([^<]+)<\/string>/)?.[1], `${origin}/appcast.xml`);
  assert.match(plist, /<key>SUEnableAutomaticChecks<\/key>\s*<true\/>/);
  assert.match(plist, /<key>SUAutomaticallyUpdate<\/key>\s*<true\/>/);
  assert.match(plist, /<key>SUScheduledCheckInterval<\/key>\s*<integer>43200<\/integer>/);
  assert.match(translate('tr', 'directAutomatic'), /12 saatte/);
  assert.match(translate('en', 'directAutomatic'), /12 hours/);
});
