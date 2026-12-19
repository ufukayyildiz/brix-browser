import test from 'node:test';
import assert from 'node:assert/strict';
import { attachAddressBar } from '../src/address-bar.js';

class Input extends EventTarget {
  value = '';
  selectionStart = 0;
  selectionEnd = 0;
  ownerDocument = { activeElement: null, focused: true, defaultView: new EventTarget(), hasFocus() { return this.focused; } };
  select() { this.selectionStart = 0; this.selectionEnd = this.value.length; }
  focus() {
    if (this.ownerDocument.activeElement !== this) {
      this.ownerDocument.activeElement = this;
      this.dispatchEvent(new Event('focus'));
    }
  }
  blur() { this.ownerDocument.activeElement = null; this.dispatchEvent(new Event('blur')); }
}
function event(type, extra = {}) {
  const event = new Event(type, { cancelable: true });
  for (const [key, value] of Object.entries(extra)) Object.defineProperty(event, key, { value });
  return event;
}
function click(input) {
  input.dispatchEvent(event('pointerdown', { button: 0 }));
  input.focus();
  // Native WebKit collapses focus-time selection before mouse-up.
  input.selectionStart = input.selectionEnd = input.value.length;
  input.dispatchEvent(event('mouseup'));
}

test('first mouse click selects the whole URL after native cursor placement', () => {
  const input = new Input(); const address = attachAddressBar(input);
  address.update('1', 'https://example.com/'); click(input);
  assert.equal(input.selectionStart, 0); assert.equal(input.selectionEnd, input.value.length);
  // A second click must allow caret placement to edit part of the URL.
  click(input); assert.equal(input.selectionStart, input.value.length);
});

test('page navigation and periodic state events cannot overwrite a typed draft', () => {
  const input = new Input(); const address = attachAddressBar(input);
  address.update('1', 'https://example.com/'); click(input);
  input.value = 'my unfinished search'; input.dispatchEvent(new Event('input'));
  address.update('1', 'https://example.com/redirect');
  assert.equal(input.value, 'my unfinished search');
  input.dispatchEvent(event('keydown', { key: 'Escape' }));
  assert.equal(input.value, 'https://example.com/redirect');
  assert.equal(input.selectionStart, 0);
});

test('tab switches reset drafts and native chrome focus is requested only when needed', () => {
  const input = new Input(); let focused = 0;
  const address = attachAddressBar(input, { focusChrome() { focused++; } });
  address.update('1', 'https://example.com/'); click(input);
  assert.equal(focused, 0);
  input.value = 'draft'; input.dispatchEvent(new Event('input'));
  address.update('2', 'https://example.org/'); assert.equal(input.value, 'https://example.org/');
  input.ownerDocument.focused = false; address.focusAndSelect(); assert.equal(focused, 1);
  input.blur(); address.update('2', 'https://example.org/next'); assert.equal(input.value, 'https://example.org/next');
});

test('native page focus ends editing even when the shell retains its activeElement', () => {
  const input = new Input(); const address = attachAddressBar(input);
  address.update('1', 'https://example.com/'); click(input);
  input.value = 'unfinished'; input.dispatchEvent(new Event('input'));
  input.ownerDocument.defaultView.dispatchEvent(new Event('blur'));
  assert.equal(input.ownerDocument.activeElement, input);
  address.update('1', 'https://example.com/pricing');
  assert.equal(input.value, 'https://example.com/pricing');
  click(input); assert.equal(input.selectionStart, 0);
});
