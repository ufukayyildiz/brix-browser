export function favoriteUrl(input) {
  try {
    const url = new URL(input);
    if (url.protocol !== 'https:' || !url.hostname || url.username || url.password) return null;
    url.search = ''; url.hash = '';
    return url.href;
  } catch { return null; }
}

export function filterFavorites(favorites, query = '', language = 'tr') {
  const needle = query.trim().toLocaleLowerCase(language);
  return [...favorites].reverse().filter(item => !needle || `${item.title} ${item.url}`.toLocaleLowerCase(language).includes(needle));
}
