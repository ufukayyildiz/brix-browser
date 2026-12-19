// Keep a typed address separate from navigation updates coming from the page.
export function attachAddressBar(input, { focusChrome = () => {} } = {}) {
  let tabId = null;
  let committedUrl = '';
  let editing = false;
  let selectOnMouseUp = false;
  const doc = input.ownerDocument;

  function focusAndSelect() {
    editing = true;
    if (!doc.hasFocus()) focusChrome();
    input.focus();
    input.select();
  }

  input.addEventListener('pointerdown', (event) => {
    if (event.button !== 0) return;
    selectOnMouseUp = !editing || doc.activeElement !== input || !doc.hasFocus();
    editing = true;
    if (!doc.hasFocus()) focusChrome();
  });
  input.addEventListener('focus', () => { editing = true; input.select(); });
  input.addEventListener('mouseup', (event) => {
    if (!selectOnMouseUp) return;
    // WebKit's default mouse-up collapses the selection made in `focus`.
    event.preventDefault();
    selectOnMouseUp = false;
    input.select();
  });
  input.addEventListener('input', () => { editing = true; });
  function endEditing() {
    editing = false;
    selectOnMouseUp = false;
    input.value = committedUrl;
  }
  input.addEventListener('blur', endEditing);
  // A sibling native WebView can take keyboard focus while this document's
  // activeElement still points at the input (without firing input.blur).
  doc.defaultView?.addEventListener('blur', endEditing);
  input.addEventListener('keydown', (event) => {
    if (event.key !== 'Escape') return;
    event.preventDefault();
    input.value = committedUrl;
    input.select();
  });

  return {
    focusAndSelect,
    update(id, url) {
      const changedTab = id !== tabId;
      tabId = id;
      committedUrl = url || '';
      if (changedTab) editing = false;
      if (!editing) input.value = committedUrl;
    },
  };
}
