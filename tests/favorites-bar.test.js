import test from 'node:test';
import assert from 'node:assert/strict';
import { fitFavorites } from '../src/favorites-bar.js';

test('favorites bar fits complete buttons and reserves the overflow control only when needed', () => {
  assert.equal(fitFavorites([], 0), 0);
  assert.equal(fitFavorites([100, 100], 206), 2);
  assert.equal(fitFavorites([100, 100], 205), 1);
  assert.equal(fitFavorites([100, 100], 135), 0);
  assert.equal(fitFavorites([100, 100], 136), 1);
  assert.equal(fitFavorites([55.25, 85.5, 71.25], 224), 3);
  assert.equal(fitFavorites([55.25, 85.5, 71.25], 223.9), 2);
  assert.equal(fitFavorites([100], 0), 0);
  assert.equal(fitFavorites([100], 100), 1);
});

test('overflow always keeps a prefix with every remaining favorite available to the list', () => {
  const widths = Array.from({length:500}, (_, index) => 50 + index % 131);
  for (const available of [32, 100, 640, 1180, 1920]) {
    const visible = fitFavorites(widths, available);
    const used = widths.slice(0, visible).reduce((sum, width) => sum + width, 0) + Math.max(0, visible - 1) * 6;
    assert.ok(used <= Math.max(0, available - 36));
    assert.equal(visible + widths.slice(visible).length, 500);
  }
});
