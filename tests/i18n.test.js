import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { preferredLanguage, translate } from '../src/i18n.js';
import { updateMessage } from '../src/updates-ui.js';

test('browser chrome and known native errors have both translations', () => {
  const markup = readFileSync(new URL('../index.html', import.meta.url), 'utf8');
  const keys = [...markup.matchAll(/data-i18n(?:-(?:aria-label|title|placeholder))?="([^"]+)"/g)].map(match => match[1]);
  const nativeModules = ['main', 'storage', 'transport', 'updates', 'favorites', 'usage'];
  for (const module of nativeModules) {
    const code = readFileSync(new URL(`../src-tauri/src/${module}.rs`, import.meta.url), 'utf8');
    keys.push(...[...code.matchAll(/"(error\.[a-zA-Z]+)"/g)].map(match => match[1]));
  }
  for (const key of keys) {
    assert.ok(translate('tr', key), key);
    assert.ok(translate('en', key), key);
  }
  assert.equal(translate('en', 'settings'), 'Settings');
  assert.equal(translate('tr', 'settings'), 'Ayarlar');
});

test('system preferences follow the first supported language and messages retain values', () => {
  assert.equal(preferredLanguage(['fr-FR', 'tr-TR', 'en-GB']), 'tr');
  assert.equal(preferredLanguage(['en-GB', 'tr-TR']), 'en');
  assert.equal(preferredLanguage(['fr-FR']), 'en');
  assert.equal(updateMessage({ status: 'available', version: '1.0.0' }, 'en'), 'Version 1.0.0 has been published.');
});
