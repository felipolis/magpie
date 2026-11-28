import type { Theme } from './ipc/types';

const DARK_SCHEME_QUERY = '(prefers-color-scheme: dark)';

let chosen: Theme = 'system';

/** Applies the user's theme choice to the document. */
export function applyTheme(theme: Theme): void {
  chosen = theme;
  render();
}

/**
 * Keeps the "system" theme in sync with the operating system's light or dark
 * mode. Returns a function that stops following it.
 */
export function followSystemTheme(): () => void {
  const query = window.matchMedia(DARK_SCHEME_QUERY);
  query.addEventListener('change', render);
  return () => {
    query.removeEventListener('change', render);
  };
}

function render(): void {
  const dark =
    chosen === 'dark' || (chosen === 'system' && window.matchMedia(DARK_SCHEME_QUERY).matches);
  document.documentElement.dataset.theme = dark ? 'dark' : 'light';
}
