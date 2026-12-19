import { favoriteUrl } from './favorites-ui.js';

export function attachFavoriteEditor({ form, text, onSave, onClose, onError }) {
  const doc = form.ownerDocument;
  let original = null, busy = false;
  const heading = doc.createElement('h4');
  const nameLabel = doc.createElement('label'), urlLabel = doc.createElement('label');
  const name = doc.createElement('input'), url = doc.createElement('input');
  name.name = 'title'; name.maxLength = 240; name.autocomplete = 'off';
  url.name = 'url'; url.type = 'url'; url.required = true; url.autocomplete = 'off'; url.spellcheck = false;
  const nameText = doc.createElement('span'), urlText = doc.createElement('span');
  nameLabel.append(nameText, name); urlLabel.append(urlText, url);
  const hint = doc.createElement('p'), error = doc.createElement('p');
  error.className = 'favorite-edit-error'; error.setAttribute('role', 'alert');
  const actions = doc.createElement('div'); actions.className = 'favorite-edit-actions';
  const save = doc.createElement('button'), cancel = doc.createElement('button');
  save.type = 'submit'; cancel.type = 'button';
  actions.append(cancel, save); form.replaceChildren(heading, nameLabel, urlLabel, hint, error, actions);
  function labels() {
    heading.textContent = text('editFavorite'); nameText.textContent = text('favoriteName'); urlText.textContent = text('favoriteAddress');
    save.textContent = text('save'); cancel.textContent = text('cancel'); hint.textContent = text('favoritesPrivacy');
  }
  function close() {
    if (busy) return;
    const previous = original; original = null; form.hidden = true;
    onClose(previous);
  }
  cancel.onclick = close;
  form.onkeydown = event => {
    if (event.key === 'Escape') { event.preventDefault(); event.stopPropagation(); close(); }
  };
  form.onsubmit = async event => {
    event.preventDefault(); if (busy || !original) return;
    if (!favoriteUrl(url.value.trim())) { error.textContent = text('error.favoriteEditUrl'); url.focus(); return; }
    busy = true; save.disabled = cancel.disabled = name.disabled = url.disabled = true; error.textContent = '';
    let saved = false;
    try { saved = Boolean(await onSave({ original, url: url.value.trim(), title: name.value })); }
    catch (failure) { onError(failure); }
    finally { busy = false; save.disabled = cancel.disabled = name.disabled = url.disabled = false; }
    if (saved) close();
  };
  return {
    open(item) {
      if (busy) return;
      labels(); original = item.url; name.value = item.title; url.value = item.url; error.textContent = '';
      form.hidden = false; form.scrollIntoView({ block: 'nearest' }); name.focus(); name.select();
    },
    refresh: labels,
  };
}
