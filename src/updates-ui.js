import { translate } from './i18n.js';

export function updateMessage(result, language = 'tr') {
  switch (result.status) {
    case 'available': return translate(language, 'updateAvailable', { version: result.version });
    case 'native': return translate(language, 'updateInApp');
    case 'inProgress': return translate(language, 'updateInProgress');
    case 'current': return translate(language, 'updateCurrent');
    case 'unavailable': return translate(language, 'updateUnavailable');
    case 'store': return translate(language, 'updateStore');
    default: throw new Error('updateInvalid');
  }
}

export function platformName(platform, arch, language = 'tr') {
  if (platform === 'macos') return `macOS · ${arch === 'aarch64' ? 'Apple Silicon' : 'Intel'}`;
  if (platform === 'windows') return 'Windows · 64 bit';
  if (platform === 'linux') return 'Linux · 64 bit';
  return translate(language, 'desktopApp');
}
