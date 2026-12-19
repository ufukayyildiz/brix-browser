// Fit complete buttons; reserve the right-hand list button only when needed.
export function fitFavorites(widths, available, moreWidth = 30, gap = 6) {
  const used = widths.reduce((sum, width) => sum + width, 0) + Math.max(0, widths.length - 1) * gap;
  if (used <= available) return widths.length;
  const budget = Math.max(0, available - moreWidth - gap);
  let count = 0, total = 0;
  for (const width of widths) {
    const next = total + (count ? gap : 0) + width;
    if (next > budget) break;
    total = next; count++;
  }
  return count;
}

export function attachFavoritesBar({ bar, items, empty, more, menu, list, backdrop, all, text, onOpen, onMenuChange, onAll, onError, onEdit, createIcon }) {
  let favorites = [], buttons = [], signature = '', enabled = true;
  let open = false, desired = false, generation = 0, frame = 0, visibleCount = 0;
  const doc = bar.ownerDocument;
  const openItem = (item, event) => {
    if (event.type === 'auxclick' && event.button !== 1) return;
    event.preventDefault();
    void setOpen(false).then(ok => { if (ok) return onOpen(item.url, event.metaKey || event.ctrlKey || event.button === 1); }).catch(onError);
  };
  function button(item, overflow = false) {
    const element = doc.createElement('button');
    element.type = 'button'; element.className = overflow ? 'favorites-overflow-item' : 'favorites-bar-link';
    element.dataset.favoriteUrl = item.url;
    const title = item.title || new URL(item.url).hostname;
    element.title = `${title}\n${item.url}`;
    if (createIcon) element.append(createIcon(item, doc));
    const label = doc.createElement('span'); label.className = 'favorite-label';
    if (overflow) {
      element.setAttribute('role', 'menuitem'); element.tabIndex = -1;
      const name = doc.createElement('strong'), url = doc.createElement('small');
      name.textContent = title; url.textContent = item.url;
      label.append(name, url);
    } else label.textContent = title;
    element.append(label);
    if (onEdit) element.oncontextmenu = event => {
      event.preventDefault();
      void setOpen(false).then(ok => { if (ok) return onEdit(item); }).catch(onError);
    };
    element.onclick = event => openItem(item, event);
    element.onauxclick = event => openItem(item, event);
    return element;
  }
  function renderList() {
    const focused = doc.activeElement?.dataset.favoriteUrl;
    const wasInList = list.contains(doc.activeElement);
    list.replaceChildren(...favorites.slice(visibleCount).map(item => button(item, true)));
    if (wasInList) ([...list.children].find(item => item.dataset.favoriteUrl === focused) || list.firstElementChild || all).focus();
  }
  async function setOpen(next, focus = false) {
    next = Boolean(next && enabled && visibleCount < favorites.length);
    if (next === desired && next === open) {
      if (next) (list.firstElementChild || all).focus();
      return true;
    }
    desired = next;
    const ticket = ++generation;
    try {
      const allowed = await onMenuChange(next);
      if (ticket !== generation) return false;
      if (allowed === false) { desired = open; return false; }
      open = next; menu.hidden = !open; backdrop.hidden = !open;
      more.setAttribute('aria-expanded', String(open));
      if (open) { renderList(); (list.firstElementChild || all).focus(); }
      else if (focus && !more.hidden && !bar.hidden) more.focus();
      return true;
    } catch (error) {
      if (ticket === generation) desired = open;
      onError(error); return false;
    }
  }
  function layout() {
    frame = 0;
    if (!enabled || !bar.isConnected) return;
    const focused = doc.activeElement?.dataset.favoriteUrl;
    const wasInBar = items.contains(doc.activeElement);
    for (const item of buttons) item.hidden = false;
    more.hidden = false;
    const moreWidth = more.getBoundingClientRect().width;
    more.hidden = true;
    const widths = buttons.map(item => item.getBoundingClientRect().width);
    visibleCount = fitFavorites(widths, items.getBoundingClientRect().width, moreWidth);
    for (let index = 0; index < buttons.length; index++) buttons[index].hidden = index >= visibleCount;
    more.hidden = visibleCount === favorites.length;
    more.setAttribute('aria-label', text('moreFavorites', { count: favorites.length - visibleCount }));
    more.title = more.getAttribute('aria-label');
    if (wasInBar && !buttons.some(item => !item.hidden && item.dataset.favoriteUrl === focused)) more.focus();
    if (more.hidden) void setOpen(false);
    else if (open) renderList();
  }
  function schedule() { if (!frame) frame = requestAnimationFrame(layout); }
  const observer = new ResizeObserver(schedule);
  observer.observe(bar);
  doc.fonts?.ready.then(schedule);
  more.onclick = () => void setOpen(!desired);
  more.onkeydown = event => {
    if (['ArrowDown', 'ArrowUp'].includes(event.key)) { event.preventDefault(); void setOpen(true); }
  };
  menu.onkeydown = event => {
    if (event.key === 'Escape') { event.preventDefault(); event.stopPropagation(); void setOpen(false, true); return; }
    if (!['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(event.key)) return;
    event.preventDefault();
    const entries = [...menu.querySelectorAll('[role="menuitem"]')];
    const index = entries.indexOf(doc.activeElement);
    const next = event.key === 'Home' ? 0 : event.key === 'End' ? entries.length - 1 : (index + (event.key === 'ArrowUp' ? -1 : 1) + entries.length) % entries.length;
    entries[next]?.focus();
  };
  menu.onfocusout = event => { if (event.relatedTarget && !menu.contains(event.relatedTarget) && event.relatedTarget !== more) void setOpen(false); };
  const outside = event => { if ((open || desired) && !menu.contains(event.target) && !more.contains(event.target)) void setOpen(false); };
  doc.addEventListener('pointerdown', outside);
  all.onclick = () => void onAll();
  return {
    close: (focus = false) => setOpen(false, focus),
    update(next, visible) {
      enabled = visible;
      bar.hidden = !visible;
      if (!visible) void setOpen(false);
      const nextSignature = JSON.stringify(next.map(item => [item.url, item.title]));
      if (signature !== nextSignature) {
        signature = nextSignature; favorites = next;
        buttons = favorites.map(item => button(item)); items.replaceChildren(...buttons);
      }
      empty.hidden = favorites.length > 0;
      empty.textContent = text('favoritesBarEmpty');
      all.textContent = text('allFavorites');
      schedule();
    },
    destroy() { observer.disconnect(); cancelAnimationFrame(frame); doc.removeEventListener('pointerdown', outside); },
  };
}
