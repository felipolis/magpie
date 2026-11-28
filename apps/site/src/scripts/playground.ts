/**
 * The "Copy something" section: a miniature Magpie that collects whatever
 * the visitor copies on this page. It listens to the page's own copy events,
 * so it never reads the clipboard, and keeps the clips in memory only.
 */
import { collect } from './magpie';

/** Clips the miniature keeps, like a tiny history limit. */
const HISTORY_LIMIT = 6;
/** Longest title shown, in characters. */
const TITLE_LENGTH = 90;
/** How long a clip copied back says so, in milliseconds. */
const COPIED_FEEDBACK = 1600;

const URL_PATTERN = /^https?:\/\/\S+$/i;
const COLOR_PATTERN = /^#(?:[0-9a-f]{3}){1,2}$/i;

export type PlaygroundKind = 'text' | 'link' | 'color';

/** How the miniature presents a copy, like the app's classification. */
export function classify(text: string): PlaygroundKind {
  if (URL_PATTERN.test(text)) {
    return 'link';
  }
  return COLOR_PATTERN.test(text) ? 'color' : 'text';
}

/** The one-line title of a clip. */
export function titleOf(text: string): string {
  const line = text.replace(/\s+/g, ' ').trim();
  return line.length > TITLE_LENGTH ? `${line.slice(0, TITLE_LENGTH - 1)}…` : line;
}

/** Text folded for searching: no case, no accents. */
export function searchable(text: string): string {
  return text
    .normalize('NFD')
    .replace(/\p{Diacritic}/gu, '')
    .toLowerCase();
}

/** What the visitor copied: the selection, or the selected part of a field. */
function copiedText(event: ClipboardEvent): string {
  const target = event.target;
  if (target instanceof HTMLInputElement || target instanceof HTMLTextAreaElement) {
    return target.value.slice(target.selectionStart ?? 0, target.selectionEnd ?? 0).trim();
  }
  return document.getSelection()?.toString().trim() ?? '';
}

export function runPlayground(): void {
  const miniature = document.querySelector<HTMLElement>('[data-playground]');
  const list = miniature?.querySelector<HTMLOListElement>('[data-playground-list]');
  const search = miniature?.querySelector<HTMLInputElement>('[data-playground-search]');
  const count = miniature?.querySelector('[data-playground-count]');
  const empty = miniature?.querySelector<HTMLElement>('[data-playground-empty]');
  if (!miniature || !list || !search || !count || !empty) {
    return;
  }

  const rows = (): HTMLButtonElement[] => [...list.querySelectorAll<HTMLButtonElement>('.row')];

  const filter = (): void => {
    const query = searchable(search.value.trim());
    let shown = 0;
    for (const row of rows()) {
      const matches = searchable(row.dataset.text ?? '').includes(query);
      row.parentElement?.toggleAttribute('hidden', !matches);
      shown += matches ? 1 : 0;
    }
    empty.hidden = shown > 0;
    const total = rows().length;
    count.textContent = total === 1 ? '1 clip' : `${String(total)} clips`;
  };

  const newItem = (text: string): HTMLLIElement | undefined => {
    const kind = classify(text);
    const template = document.querySelector<HTMLTemplateElement>(`[data-clip-template="${kind}"]`);
    const item = template?.content.firstElementChild?.cloneNode(true);
    if (!(item instanceof HTMLLIElement)) {
      return undefined;
    }
    const row = item.querySelector<HTMLButtonElement>('.row');
    const title = item.querySelector('[data-clip-title]');
    if (!row || !title) {
      return undefined;
    }
    row.dataset.text = text;
    title.textContent = titleOf(text);
    if (kind === 'color') {
      item.style.setProperty('--clip-color', text);
    }
    return item;
  };

  const add = (text: string): void => {
    if (!text) {
      return;
    }
    // Copying something again brings it back to the top, as in the app.
    rows()
      .find((row) => row.dataset.text === text)
      ?.parentElement?.remove();
    const item = newItem(text);
    if (!item) {
      return;
    }
    item.classList.add('arriving');
    list.prepend(item);
    for (const extra of [...list.children].slice(HISTORY_LIMIT)) {
      extra.remove();
    }
    filter();
    collect();
  };

  document.addEventListener('copy', (event) => {
    add(copiedText(event));
  });

  for (const specimen of document.querySelectorAll<HTMLButtonElement>('[data-specimen]')) {
    specimen.addEventListener('click', () => {
      const text = specimen.dataset.specimen ?? '';
      // Writing to the clipboard fires no copy event, so the clip is added here.
      void navigator.clipboard.writeText(text).catch(() => undefined);
      add(text);
    });
  }

  list.addEventListener('click', (event) => {
    const row = (event.target as Element).closest<HTMLButtonElement>('.row');
    const text = row?.dataset.text;
    if (!row || text === undefined) {
      return;
    }
    void navigator.clipboard.writeText(text).then(() => {
      row.classList.add('copied');
      setTimeout(() => {
        row.classList.remove('copied');
      }, COPIED_FEEDBACK);
    });
  });

  search.addEventListener('input', filter);
}
