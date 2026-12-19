import test from 'node:test';
import assert from 'node:assert/strict';
import { createFavoriteIcons } from '../src/favorite-icons.js';

test('favicons load only on visibility, share origin requests and bound parallel work', async () => {
  let observer, frame;
  const savedObserver = globalThis.IntersectionObserver, savedFrame = globalThis.requestAnimationFrame;
  globalThis.IntersectionObserver = class {
    constructor(callback) { this.callback = callback; this.observed = new Set(); observer = this; }
    observe(node) { this.observed.add(node); }
    unobserve(node) { this.observed.delete(node); }
  };
  globalThis.requestAnimationFrame = callback => { frame = callback; return 1; };
  const doc = { createElement(tag) { return { tag, isConnected: true, children: [], setAttribute() {}, replaceChildren(...nodes) { this.children = nodes; }, set src(value) { this.source = value; this.onload?.(); } }; } };
  const calls = [], releases = [];
  const data = 'data:image/png;base64,aGVsbG8=';
  const flush = () => new Promise(resolve => setImmediate(resolve));
  try {
    const icon = createFavoriteIcons(url => { calls.push(url); return new Promise(resolve => releases.push(resolve)); });
    const first = icon({ url: 'https://example.com/first' }, doc);
    const second = icon({ url: 'https://example.com/second' }, doc);
    assert.equal(calls.length, 0);
    observer.callback([{target:first,isIntersecting:true},{target:second,isIntersecting:true}]);
    await flush(); assert.equal(calls.length, 1);
    releases.shift()(data); await flush();
    assert.equal(first.children[0].source, data); assert.equal(second.children[0].source, data);
    const cached = icon({ url: 'https://example.com/third' }, doc);
    observer.callback([{target:cached,isIntersecting:true}]); await flush();
    assert.equal(calls.length, 1);
    const nodes = Array.from({length:8}, (_,i) => icon({ url: `https://site${i}.example/` }, doc));
    observer.callback(nodes.map(target=>({target,isIntersecting:true}))); await flush();
    assert.equal(releases.length, 4);
    releases.splice(0).forEach(resolve=>resolve('https://untrusted.example/icon.svg')); await flush();
    assert.equal(releases.length, 4);
    releases.splice(0).forEach(resolve=>resolve(null)); await flush();
    assert.ok(nodes.every(node=>node.children.length===0));
    const detached = icon({url:'https://detached.example/'}, doc); detached.isConnected = false;
    frame(); assert.ok(!observer.observed.has(detached));
    assert.ok(!calls.some(url=>url.includes('detached')));
  } finally {
    globalThis.IntersectionObserver = savedObserver; globalThis.requestAnimationFrame = savedFrame;
  }
});
