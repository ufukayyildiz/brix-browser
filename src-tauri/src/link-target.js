(() => {
  const restoreLater = window.setTimeout.bind(window);
  window.addEventListener('click', (event) => {
    if (!event.isTrusted || event.button !== 0 || event.metaKey || event.ctrlKey ||
        event.shiftKey || event.altKey || event.defaultPrevented) return;
    const link = event.composedPath().find((node) => node instanceof HTMLAnchorElement);
    if (!link?.hasAttribute('href') || !link.href.startsWith('https://')) return;
    const target = link.getAttribute('target');
    const effectiveTarget = target ?? document.querySelector('base[target]')?.getAttribute('target');
    if (effectiveTarget?.toLowerCase() !== '_blank') return;

    link.setAttribute('target', '_self');
    restoreLater(() => {
      if (link.getAttribute('target') !== '_self') return;
      if (target === null) link.removeAttribute('target');
      else link.setAttribute('target', target);
    }, 0);
  }, true);
})();
