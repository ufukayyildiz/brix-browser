import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { runInNewContext } from 'node:vm';

const script = readFileSync(new URL('../src-tauri/src/link-target.js', import.meta.url), 'utf8');

function activate({ href = 'https://www.cumhuriyet.com.tr/gundem', target = '_blank', base, event } = {}) {
  let click;
  const timers = [];
  class Anchor {
    get href() { return href; }
    hasAttribute() { return true; }
    getAttribute() { return target; }
    setAttribute(_, value) { target = value; }
    removeAttribute() { target = null; }
  }
  runInNewContext(script, {
    HTMLAnchorElement: Anchor,
    document: { querySelector: () => base == null ? null : { getAttribute: () => base } },
    window: {
      addEventListener(type, listener, capture) {
        assert.equal(type, 'click');
        assert.equal(capture, true);
        click = listener;
      },
      setTimeout(listener) { timers.push(listener); },
    },
  });
  click({ isTrusted: true, button: 0, composedPath: () => [{}, new Anchor()], ...event });
  const duringActivation = target;
  timers.forEach((listener) => listener());
  return [duringActivation, target];
}

test('a regular click on a new-window image link navigates the current tab', () => {
  assert.deepEqual(activate(), ['_self', '_blank']);
  assert.deepEqual(activate({ target: null, base: '_blank' }), ['_self', null]);
});

test('scripted, modified and cancelled clicks retain the page target', () => {
  for (const event of [{ isTrusted: false }, { metaKey: true }, { defaultPrevented: true }]) {
    assert.deepEqual(activate({ event }), ['_blank', '_blank']);
  }
  assert.deepEqual(activate({ href: 'http://example.com' }), ['_blank', '_blank']);
});
