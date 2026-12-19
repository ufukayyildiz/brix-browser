import test from 'node:test';
import assert from 'node:assert/strict';
import { favoriteUrl, filterFavorites } from '../src/favorites-ui.js';

test('favorite indicator matches saved pages without persisting queries or credentials', () => {
  assert.equal(favoriteUrl('https://example.com/page?token=secret#private'), 'https://example.com/page');
  for (const url of ['', 'http://example.com', 'javascript:alert(1)', 'file:///tmp/site', 'https://user:secret@example.com']) assert.equal(favoriteUrl(url), null);
});

test('favorite search respects Turkish casing and keeps persisted order unchanged', () => {
  const favorites = [{ title: 'İstanbul', url: 'https://example.com/a' }, { title: 'Other', url: 'https://github.com/' }];
  assert.deepEqual(filterFavorites(favorites, 'istanbul', 'tr'), [favorites[0]]);
  assert.deepEqual(filterFavorites(favorites, 'GITHUB', 'en'), [favorites[1]]);
  assert.deepEqual(filterFavorites(favorites), [favorites[1], favorites[0]]);
  assert.equal(favorites[0].title, 'İstanbul');
});
