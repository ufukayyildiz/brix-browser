export function filterHistory(history, query, language = 'tr') {
  const needle = query.trim().toLocaleLowerCase(language);
  return [...history].reverse().filter(visit => !needle || `${visit.title} ${visit.url}`.toLocaleLowerCase(language).includes(needle));
}
