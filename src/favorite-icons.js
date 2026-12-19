// Visible icons only; the native command returns bounded first-party raster data.
export function createFavoriteIcons(load) {
  const cache = new Map(), pending = new Map(), waiting = new WeakMap();
  let active = 0;
  const queue = [];
  const observed = new Set();
  let pruneFrame = 0;
  function pump() {
    while (active < 4 && queue.length) {
      const task = queue.shift(); active++;
      Promise.resolve().then(() => load(task.url)).catch(() => null).then(data => {
        cache.set(task.key, data);
        if (cache.size > 64) cache.delete(cache.keys().next().value);
        pending.delete(task.key); task.resolve(data);
      }).finally(() => { active--; pump(); });
    }
  }
  function get(url) {
    const key = new URL(url).origin;
    if (cache.has(key)) return Promise.resolve(cache.get(key));
    if (!pending.has(key)) {
      pending.set(key, new Promise(resolve => queue.push({ key, url, resolve })));
      pump();
    }
    return pending.get(key);
  }
  const observer = new IntersectionObserver(entries => {
    for (const entry of entries) if (entry.isIntersecting) {
      observer.unobserve(entry.target);
      observed.delete(entry.target);
      const { item, doc } = waiting.get(entry.target);
      waiting.delete(entry.target);
      void get(item.url).then(data => {
        if (!entry.target.isConnected || typeof data !== 'string' || !/^data:image\/(?:png|x-icon);base64,[A-Za-z0-9+/=]+$/.test(data) || data.length > 88000) return;
        const image = doc.createElement('img'); image.alt = ''; image.width = 16; image.height = 16;
        image.onload = () => entry.target.replaceChildren(image);
        image.src = data;
      });
    }
  });
  return (item, doc = document) => {
    const element = doc.createElement('span'); element.className = 'favorite-icon'; element.setAttribute('aria-hidden', 'true');
    element.textContent = new URL(item.url).hostname.replace(/^www\./, '').slice(0, 1).toLocaleUpperCase();
    waiting.set(element, { item, doc }); observer.observe(element); observed.add(element);
    if (!pruneFrame) pruneFrame = requestAnimationFrame(() => {
      pruneFrame = 0;
      for (const node of observed) if (!node.isConnected) { observer.unobserve(node); observed.delete(node); }
    });
    return element;
  };
}
