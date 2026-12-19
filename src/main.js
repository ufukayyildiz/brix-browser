import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import './style.css';
import './settings.css';
import { updateMessage, platformName } from './updates-ui.js';
import { version as previewVersion } from '../package.json';
import { attachAddressBar } from './address-bar.js';
import { filterHistory } from './history-ui.js';
import { favoriteUrl, filterFavorites } from './favorites-ui.js';
import { attachFavoritesBar } from './favorites-bar.js';
import { createFavoriteIcons } from './favorite-icons.js';
import { attachFavoriteEditor } from './favorites-editor.js';
import { attachSetup } from './setup.js';
import { applyTranslations, localizeError, preferredLanguage, translate } from './i18n.js';

const $ = (id) => document.getElementById(id);
const addressBar = attachAddressBar($('address'), {
  focusChrome: () => {
    if (window.__TAURI_INTERNALS__) invoke('focus_chrome').catch(showError);
  },
});
let state = null;
let settingsOpen = false;
let errorTimer;
let settingsTab = 'general';
let language = preferredLanguage(navigator.languages);
let appInfo = null;
let usageBusy = false;
let previewBarVisible = true;
let downloads = { folder: null, entries: [] };
let downloadRequest = 0;
let updateResult = null;
const t = (key, variables) => translate(language, key, variables);
applyTranslations(document, language);
const setup = attachSetup({ root: $('onboarding'), text: t, onLanguage: next => { language = next; applyTranslations(document, language); }, onComplete: async request => {
  await invoke('complete_setup', request); appInfo.setupRequired = false; appInfo.diagnosticsEnabled = request.diagnostics;
}, onError: error => showError(error, false) });
function reportDiagnostic(code) { if (appInfo?.diagnosticsEnabled && window.__TAURI_INTERNALS__) void invoke('report_error', { code }).catch(() => {}); }
function diagnosticCode(error) {
  if (error === 'error.downloadFolder') return 'download_folder';
  if (['error.updateClient','error.updateConnection','error.updateOrigin'].includes(error)) return 'update_failed';
  if (error === 'error.navigationFailed') return 'navigation_failed';
  return 'unexpected';
}
window.addEventListener('error', () => reportDiagnostic('interface_failed'));
window.addEventListener('unhandledrejection', () => reportDiagnostic('interface_failed'));
const createFavoriteIcon = createFavoriteIcons(url => window.__TAURI_INTERNALS__ ? invoke('favorite_icon', { url }) : null);
const favoriteEditor = attachFavoriteEditor({
  form: $('favorite-editor'), text: t, onError: showError,
  onSave: request => command('edit_favorite', request),
  onClose: original => {
    const row = [...$('favorites-list').children].find(row => row.dataset.favoriteUrl === original);
    (row?.querySelector('.edit-favorite') || $('favorites-search')).focus();
  },
});
async function editFavorite(item) {
  selectSettingsTab('favorites');
  await setSettings(true);
  if (settingsOpen) favoriteEditor.open(item);
}

const favoritesBar = attachFavoritesBar({
  bar: $('favorites-bar'), items: $('favorites-bar-items'), empty: $('favorites-bar-empty'), more: $('favorites-bar-more'),
  menu: $('favorites-overflow-menu'), list: $('favorites-overflow-list'), backdrop: $('favorites-overflow-backdrop'), all: $('favorites-overflow-all'),
  text: t, onError: showError,
  createIcon: createFavoriteIcon, onEdit: editFavorite,
  onOpen: async (url, newTab) => newTab ? command('new_tab', { url }) : navigate(url),
  onAll: () => openFavorites(),
  onMenuChange: async open => {
    if (open && settingsOpen) await setSettings(false, false);
    if (!window.__TAURI_INTERNALS__) return true;
    return (await command('set_overlay', { open: open || settingsOpen })) !== null;
  },
});

function renderFavorites() {
  const favorites = state?.favorites || [];
  const showBar = state?.settings.showFavoritesBar ?? previewBarVisible;
  document.body.dataset.favoritesBar = String(showBar);
  $('show-favorites-bar').checked = showBar;
  favoritesBar.update(filterFavorites(favorites), showBar);
  const active = state?.tabs.find(tab => tab.id === state.active);
  const url = favoriteUrl(active?.url);
  const saved = Boolean(url && favorites.some(item => item.url === url));
  const star = $('favorite-page');
  star.disabled = !url;
  star.setAttribute('aria-pressed', String(saved));
  star.title = t(saved ? 'removeFavorite' : 'addFavorite');
  star.setAttribute('aria-label', star.title);
  $('favorites-count').textContent = t('favoritesCount', { count: favorites.length });
  $('home-favorites').hidden = !favorites.length;
  $('home-favorites-list').replaceChildren(...filterFavorites(favorites).slice(0, 6).map(item => {
    const button = document.createElement('button');
    const label = document.createElement('span'); label.className = 'favorite-label'; label.textContent = item.title || new URL(item.url).hostname;
    button.append(createFavoriteIcon(item), label);
    button.title = item.url;
    button.onclick = () => navigate(item.url);
    return button;
  }));
  if (!settingsOpen || settingsTab !== 'favorites') return;
  favoriteEditor.refresh();
  const focusedUrl = document.activeElement?.closest('[data-favorite-url]')?.dataset.favoriteUrl;
  const wasRemove = document.activeElement?.classList.contains('remove-favorite');
  const wasEdit = document.activeElement?.classList.contains('edit-favorite');
  const items = filterFavorites(favorites, $('favorites-search').value, language);
  $('favorites-list').replaceChildren(...items.map(item => {
    const row = document.createElement('div'); row.className = 'favorite-entry'; row.dataset.favoriteUrl = item.url;
    const open = document.createElement('button'); open.className = 'favorite-open';
    const title = document.createElement('strong'); title.textContent = item.title || new URL(item.url).hostname;
    const url = document.createElement('small'); url.textContent = item.url;
    const label = document.createElement('span'); label.className = 'favorite-label'; label.append(title, url);
    open.append(createFavoriteIcon(item), label); open.title = item.url;
    open.onclick = async () => { await setSettings(false); await command('new_tab', { url: item.url }); };
    const remove = document.createElement('button'); remove.className = 'remove-favorite'; remove.textContent = '×';
    remove.title = t('removeFavoriteNamed', { title: title.textContent }); remove.setAttribute('aria-label', remove.title);
    remove.onclick = () => command('remove_favorite', { url: item.url });
    const edit = document.createElement('button'); edit.className = 'edit-favorite'; edit.textContent = '✎';
    edit.title = t('editFavoriteNamed', { title: title.textContent }); edit.setAttribute('aria-label', edit.title);
    edit.onclick = () => favoriteEditor.open(item);
    row.append(open, edit, remove); return row;
  }));
  if (!items.length) {
    const empty = document.createElement('p'); empty.className = 'history-empty'; empty.textContent = t(favorites.length ? 'favoritesNoMatch' : 'favoritesEmpty'); $('favorites-list').append(empty);
  }
  if (focusedUrl) {
    const row = [...$('favorites-list').children].find(item => item.dataset.favoriteUrl === focusedUrl);
    if (row) row.querySelector(wasRemove ? '.remove-favorite' : wasEdit ? '.edit-favorite' : '.favorite-open').focus();
    else $('favorites-search').focus();
  }
}

function renderHistory() {
  const history = state?.history || [];
  $('history-count').textContent = t('historyCount', { count: history.length });
  $('clear-history').disabled = !history.length;
  const items = filterHistory(history, $('history-search').value, language);
  const formatDate = new Intl.DateTimeFormat(language, { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' });
  $('history-list').replaceChildren(...items.map(visit => {
    const row = document.createElement('button'); row.className = 'history-entry';
    const text = document.createElement('span');
    const title = document.createElement('strong'); title.textContent = visit.title || new URL(visit.url).hostname;
    const url = document.createElement('small'); url.textContent = visit.url;
    const date = document.createElement('time'); date.dateTime = new Date(visit.visitedAt * 1000).toISOString(); date.textContent = formatDate.format(new Date(visit.visitedAt * 1000));
    text.append(title, url); row.append(text, date);
    row.onclick = async () => { await setSettings(false); await command('new_tab', { url: visit.url }); };
    return row;
  }));
  if (!items.length) { const empty = document.createElement('p'); empty.className = 'history-empty'; empty.textContent = t(history.length ? 'historyNoMatch' : 'historyEmpty'); $('history-list').append(empty); }
}

function renderDownloads() {
  $('download-folder').textContent = downloads.folder || t('unavailableFolder');
  $('download-folder-warning').hidden = !downloads.folderPermissionRequired;
  const active = downloads.entries.filter((entry) => entry.status === 'active').length;
  $('downloads-toggle').textContent = active ? `↓ ${active}` : '↓';
  const rows = downloads.entries.map((entry) => {
    const row = document.createElement('li');
    const name = document.createElement('strong');
    const status = document.createElement('small');
    name.textContent = entry.name;
    status.textContent = t(`download-${entry.status}`);
    row.append(name, status);
    if (entry.status === 'complete' || entry.status === 'keptPrivately') {
      const folder = document.createElement('small');
      folder.className = 'download-path';
      folder.textContent = entry.folder;
      row.append(folder);
    }
    return row;
  });
  if (!rows.length) {
    const empty = document.createElement('li');
    empty.textContent = t('emptyDownloads');
    rows.push(empty);
  }
  $('download-list').replaceChildren(...rows);
}

async function refreshDownloads() {
  if (!window.__TAURI_INTERNALS__) {
    renderDownloads();
    return;
  }
  const request = ++downloadRequest;
  const result = await invoke('download_state');
  if (request !== downloadRequest) return;
  downloads = result;
  renderDownloads();
}

async function changeDownloadFolder(reset) {
  const buttons = [$('choose-download-folder'), $('reset-download-folder')];
  buttons.forEach((button) => { button.disabled = true; });
  try {
    await invoke('set_download_folder', { reset });
    await refreshDownloads();
  } catch (error) {
    showError(error);
  } finally {
    buttons.forEach((button) => { button.disabled = false; });
  }
}

function selectSettingsTab(name) {
  settingsTab = name;
  for (const button of document.querySelectorAll('[data-settings-tab]')) {
    const selected = button.dataset.settingsTab === name;
    button.setAttribute('aria-selected', String(selected)); button.tabIndex = selected ? 0 : -1;
    $(`settings-${button.dataset.settingsTab}`).hidden = !selected;
  }
  $('history-confirm').hidden = true;
  if (name === 'history') renderHistory();
  if (name === 'favorites') renderFavorites();
  if (name === 'downloads') {
    renderDownloads();
    refreshDownloads().catch(showError);
  }
  $('downloads-toggle').setAttribute('aria-expanded', String(settingsOpen && name === 'downloads'));
  $('favorites-toggle').setAttribute('aria-expanded', String(settingsOpen && name === 'favorites'));
}

function showError(error, report = true) {
  if (report) reportDiagnostic(diagnosticCode(error));
  $('error').textContent = localizeError(language, error);
  $('error').hidden = false;
  clearTimeout(errorTimer);
  errorTimer = setTimeout(() => { $('error').hidden = true; }, 8000);
}

async function command(name, args = {}) {
  try { const result = await invoke('browser_command', { request: { action: name, ...args } });
    if (result) render(result);
    return result; }
  catch (error) { showError(error, false); return null; }
}

function render(snapshot) {
  state = snapshot;
  if (snapshot.uiLanguage) setLanguage(snapshot.uiLanguage);
  const active = state.tabs.find((tab) => tab.id === state.active);
  const focused = document.activeElement;
  const tabFocus = document.hasFocus() ? focused?.closest('[data-tab-id]')?.dataset.tabId : null;
  const wasClose = focused?.classList.contains('close-tab');
  $('tabs').replaceChildren(...state.tabs.map((tab) => {
    const row = document.createElement('div');
    row.className = `tab ${tab.id === state.active ? 'active' : ''} ${tab.live ? '' : 'sleeping'}`;
    row.dataset.tabId = tab.id;
    const button = document.createElement('button');
    button.className = 'tab-select';
    button.setAttribute('role', 'tab');
    button.setAttribute('aria-selected', String(tab.id === state.active));
    const label = tab.url ? tab.title || new URL(tab.url).hostname : t('newTab');
    button.title = `${label}${!tab.live && tab.url ? ` — ${t('asleep')}` : ''}`;
    const status = document.createElement('span');
    status.className = `tab-status ${tab.loading ? 'loading' : ''}`;
    status.textContent = tab.keepAwake ? '◉' : !tab.live && tab.url ? '☾' : tab.url ? '○' : '✳';
    const title = document.createElement('span');
    title.className = 'tab-title';
    title.textContent = label;
    button.append(status, title);
    button.onclick = () => command('activate_tab', { id: tab.id });
    button.onkeydown = (event) => {
      if (!['ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(event.key)) return;
      event.preventDefault();
      const index = state.tabs.findIndex((item) => item.id === tab.id);
      const next = event.key === 'Home' ? 0 : event.key === 'End' ? state.tabs.length - 1 : (index + (event.key === 'ArrowLeft' ? -1 : 1) + state.tabs.length) % state.tabs.length;
      command('activate_tab', { id: state.tabs[next].id });
    };
    const close = document.createElement('button');
    close.className = 'close-tab';
    close.textContent = '×';
    close.setAttribute('aria-label', t('closeTab', { title: label }));
    close.onclick = () => command('close_tab', { id: tab.id });
    row.append(button, close);
    return row;
  }));
  if (tabFocus) {
    const row = [...$('tabs').children].find((item) => item.dataset.tabId === tabFocus);
    row?.querySelector(wasClose ? '.close-tab' : '.tab-select').focus();
  }
  addressBar.update(active?.id, active?.url);
  $('blocked-popup').hidden = !active?.popupUrl;
  $('blocked-popup').title = active?.popupUrl ? t('blockedHost', { host: new URL(active.popupUrl).hostname }) : '';
  $('home').hidden = Boolean(active?.url);
  $('progress').hidden = !active?.loading;
  const loaded = state.tabs.filter((tab) => tab.live).length;
  const sleeping = state.tabs.filter((tab) => !tab.live && tab.url).length;
  $('memory-status').textContent = [t('loadedCount', { count: loaded }), sleeping ? t('sleepingCount', { count: sleeping }) : null].filter(Boolean).join(' · ');
  $('connection').textContent = active?.url.startsWith('https:') ? '◇' : '↗';
  $('connection').title = t(active?.url.startsWith('https:') ? 'secureConnection' : 'connection');
  $('keep-awake').setAttribute('aria-pressed', String(active?.keepAwake || false));
  $('keep-awake').textContent = active?.keepAwake ? '◉' : '☾';
  for (const id of ['back', 'forward', 'reload', 'keep-awake']) $(id).disabled = !active?.url;
  for (const input of document.querySelectorAll('[name="max-live"]')) input.checked = Number(input.value) === state.settings.maxLive;
  $('sleep-minutes').value = state.settings.sleepMinutes;
  $('restore-tabs').checked = state.settings.restoreTabs;
  $('record-history').checked = state.settings.recordHistory;
  $('app-language').value = state.settings.language ?? 'system';
  if (settingsOpen && settingsTab === 'history') renderHistory();
  renderFavorites();
}

async function navigate(input) {
  if (!input.trim()) return;
  if (!await favoritesBar.close()) return;
  $('address').blur();
  await command('navigate', { input });
}

async function setSettings(open, closeFavorites = true) {
  // Keep the native page covered when moving from the overflow list to settings.
  const previous = settingsOpen;
  if (open) settingsOpen = true;
  if (closeFavorites && !await favoritesBar.close()) { settingsOpen = previous; return; }
  if (window.__TAURI_INTERNALS__) {
    const result = await command('set_overlay', { open });
    if (result === null) { settingsOpen = previous; return; }
  }
  settingsOpen = open;
  $('settings').hidden = !open;
  $('settings-backdrop').hidden = !open;
  $('settings-toggle').setAttribute('aria-expanded', String(open));
  $('downloads-toggle').setAttribute('aria-expanded', String(open && settingsTab === 'downloads'));
  $('favorites-toggle').setAttribute('aria-expanded', String(open && settingsTab === 'favorites'));
  if (open && settingsTab === 'favorites') renderFavorites();
  if (open) $('settings-close').focus();
  else $(settingsTab === 'downloads' ? 'downloads-toggle' : settingsTab === 'favorites' ? 'favorites-toggle' : 'settings-toggle').focus();
}

function showAppInfo(info) {
  $('share-diagnostics').checked = info.diagnosticsEnabled === true;
  const appStore = info.distribution === 'appstore';
  $('app-version').textContent = `v${info.version}`;
  $('share-usage').checked = Boolean(info.usageEnabled);
  $('share-usage').disabled = usageBusy || !window.__TAURI_INTERNALS__ || typeof info.usageEnabled !== 'boolean';
  $('settings-version').textContent = t('versionLabel', { version: info.version });
  $('app-platform').textContent = platformName(info.platform, info.arch, language);
  $('security-update-channel').textContent = appStore ? 'Mac App Store' : t('directUpdateService');
  $('security-update-note').textContent = t(appStore ? 'storeUpdateNote' : 'directUpdateNote');
  const updateMode = appStore ? 'storeAutomatic' : info.automaticUpdates === true
    ? 'directAutomatic'
    : info.platform === 'macos' ? 'unsignedAutomatic' : 'previewAutomatic';
  $('automatic-update-state').textContent = t(updateMode);
  $('check-updates').hidden = appStore;
  $('update-status').hidden = appStore;
}

function renderUpdateStatus() {
  const status = $('update-status');
  status.textContent = status.dataset.state === 'checking'
    ? t('checkingNew')
    : updateResult ? updateMessage(updateResult, language) : t('updateInitial');
}

function setLanguage(next) {
  if (language === next) return;
  language = next;
  applyTranslations(document, language);
  renderDownloads();
  $('settings-status').textContent = '';
  $('error').hidden = true;
  if (appInfo) showAppInfo(appInfo);
  if ($('update-status').dataset.state === 'error') $('update-status').dataset.state = '';
  renderUpdateStatus();
  if ($('update-status').dataset.state === 'checking') $('check-updates').querySelector('span').textContent = t('checking');
}

async function checkUpdates() {
  const button = $('check-updates');
  button.disabled = true;
  button.classList.add('busy');
  button.querySelector('span').textContent = t('checking');
  $('update-status').dataset.state = 'checking';
  updateResult = null;
  renderUpdateStatus();
  try {
    const result = await invoke('check_for_updates');
    updateResult = result;
    $('update-status').dataset.state = result.status;
    renderUpdateStatus();
  } catch (error) {
    updateResult = null;
    $('update-status').dataset.state = 'error';
    $('update-status').textContent = localizeError(language, error);
  } finally {
    button.disabled = false;
    button.classList.remove('busy');
    button.querySelector('span').textContent = t('checkUpdates');
  }
}

$('address-form').onsubmit = (event) => { event.preventDefault(); navigate($('address').value); };
$('home-search').onsubmit = (event) => { event.preventDefault(); navigate(event.target.querySelector('input').value); };
$('new-tab').onclick = () => command('new_tab').then((result) => { if (result) addressBar.focusAndSelect(); });
$('blocked-popup').onclick = () => command('open_popup');
$('back').onclick = () => command('history', { direction: -1 });
$('forward').onclick = () => command('history', { direction: 1 });
$('reload').onclick = () => command('reload');
$('keep-awake').onclick = () => command('toggle_keep_awake');
$('favorite-page').onclick = () => command('toggle_favorite');
function openFavorites() {
  if (settingsOpen && settingsTab === 'favorites') return setSettings(false);
  selectSettingsTab('favorites');
  return setSettings(true);
}
$('favorites-toggle').onclick = openFavorites;
$('all-favorites').onclick = openFavorites;
$('favorites-search').oninput = renderFavorites;
$('settings-toggle').onclick = () => setSettings(!settingsOpen);
$('downloads-toggle').onclick = () => {
  if (settingsOpen && settingsTab === 'downloads') return setSettings(false);
  selectSettingsTab('downloads');
  return setSettings(true);
};
$('choose-download-folder').onclick = () => changeDownloadFolder(false);
$('reset-download-folder').onclick = () => changeDownloadFolder(true);
$('settings-close').onclick = () => setSettings(false);
$('settings-backdrop').onclick = () => setSettings(false);
$('sleep-now').onclick = async () => { if (await command('sleep_background')) $('settings-status').textContent = t('tabsSlept'); };
$('app-language').onchange = async (event) => {
  const select = event.currentTarget;
  if (!window.__TAURI_INTERNALS__) {
    setLanguage(select.value === 'system' ? preferredLanguage(navigator.languages) : select.value);
    $('memory-status').textContent = t('preview');
    return;
  }
  select.disabled = true;
  const changed = await command('set_language', { language: select.value });
  if (!changed) select.value = state?.settings.language ?? 'system';
  select.disabled = false;
  select.focus();
};
for (const id of ['max-live', 'sleep-minutes', 'restore-tabs', 'record-history']) $(id).onchange = () => command('update_settings', { maxLive: Number(document.querySelector('[name="max-live"]:checked').value), sleepMinutes: Number($('sleep-minutes').value), restoreTabs: $('restore-tabs').checked, recordHistory: $('record-history').checked });
$('show-favorites-bar').onchange = async event => {
  const control = event.currentTarget;
  if (!window.__TAURI_INTERNALS__) { previewBarVisible = control.checked; renderFavorites(); return; }
  control.disabled = true;
  try { await command('set_favorites_bar', { visible: control.checked }); }
  finally { control.checked = Boolean(state?.settings.showFavoritesBar); control.disabled = false; }
};
for (const button of document.querySelectorAll('[data-settings-tab]')) {
  button.onclick = () => selectSettingsTab(button.dataset.settingsTab);
  button.onkeydown = (event) => {
    if (!['ArrowLeft','ArrowRight','Home','End'].includes(event.key)) return;
    event.preventDefault(); const names = [...document.querySelectorAll('[data-settings-tab]')].map(button => button.dataset.settingsTab); const index = names.indexOf(settingsTab);
    const next = event.key === 'Home' ? 0 : event.key === 'End' ? names.length - 1 : (index + (event.key === 'ArrowRight' ? 1 : -1) + names.length) % names.length;
    selectSettingsTab(names[next]); $(`settings-tab-${names[next]}`).focus();
  };
}
$('history-search').oninput = renderHistory;
$('clear-history').onclick = () => { $('history-confirm').hidden = false; $('confirm-clear-history').focus(); };
$('cancel-clear-history').onclick = () => { $('history-confirm').hidden = true; };
$('confirm-clear-history').onclick = async () => { if (await command('clear_history')) { $('history-confirm').hidden = true; renderHistory(); } };
$('check-updates').onclick = checkUpdates;
$('share-usage').onchange = async () => {
  if (usageBusy || !appInfo) return;
  const control = $('share-usage'); usageBusy = true; control.disabled = true;
  try {
    const enabled = await invoke('set_usage', { enabled: control.checked });
    appInfo.usageEnabled = enabled; control.checked = enabled;
  } catch (error) { control.checked = Boolean(appInfo?.usageEnabled); showError(error); }
  finally { usageBusy = false; control.disabled = false; }
};
$('share-diagnostics').onchange = async event => {
  const control = event.target; control.disabled = true;
  try { appInfo.diagnosticsEnabled = await invoke('set_diagnostics', { enabled: control.checked }); }
  catch (error) { showError(error, false); }
  finally { control.checked = Boolean(appInfo?.diagnosticsEnabled); control.disabled = false; }
};
$('show-terms').onclick = async () => { await setup.open(language, { readOnly: true }); $('show-terms').focus(); };
$('privacy-policy').onclick = async () => {
  await setSettings(false);
  const privacy = 'https://brixyazilim.com/tools/brix-browser/privacy';
  await command('new_tab', { url: language === 'en' ? `${privacy}/en` : privacy });
};
for (const button of document.querySelectorAll('[data-url]')) button.onclick = () => navigate(button.dataset.url);
document.onkeydown = (event) => {
  if (!$('onboarding').hidden) return;
  if (!settingsOpen) return;
  if (event.key === 'Escape') { event.preventDefault(); setSettings(false); }
  if (event.key === 'Tab') {
    const controls = [...$('settings').querySelectorAll('button:not(:disabled), select, input')].filter((element) => element.getClientRects().length && !element.hidden && element.tabIndex !== -1 && (element.type !== 'radio' || element.checked));
    const first = controls[0], last = controls.at(-1);
    if (event.shiftKey && document.activeElement === first) { event.preventDefault(); last.focus(); }
    else if (!event.shiftKey && document.activeElement === last) { event.preventDefault(); first.focus(); }
  }
};

async function boot() {
  if (!window.__TAURI_INTERNALS__) {
    renderFavorites();
    $('memory-status').textContent = t('preview');
    appInfo = { version: previewVersion };
    showAppInfo(appInfo);
    $('check-updates').disabled = true;
    $('sleep-now').disabled = true;
    $('choose-download-folder').disabled = true;
    $('reset-download-folder').disabled = true;
    return;
  }
  appInfo = await invoke('app_info');
  if (appInfo.setupRequired) await setup.open(language);
  showAppInfo(appInfo);
  await listen('browser-state', ({ payload }) => render(payload));
  await listen('focus-address', async () => { await favoritesBar.close(); addressBar.focusAndSelect(); });
  await listen('browser-error', ({ payload }) => showError(payload, false));
  await listen('downloads-changed', () => refreshDownloads().catch(showError));
  await refreshDownloads();
  const snapshot = await command('get_state');
  if (snapshot) render(snapshot);
}
boot().catch(showError);
