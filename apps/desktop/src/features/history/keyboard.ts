import type { ClipFilter } from '$lib/ipc/types';

import { FILTERS } from './filters';

/** What a key press in the popup asks for. */
export type PopupAction =
  | { type: 'next' }
  | { type: 'previous' }
  | { type: 'first' }
  | { type: 'last' }
  /** Pick the selected clip: the chosen action, or the other one with `alternate`. */
  | { type: 'pick'; alternate: boolean; plainText: boolean }
  | { type: 'toggle-pin' }
  /** Open the selected clip's text in the compose panel. */
  | { type: 'edit' }
  | { type: 'delete' }
  | { type: 'escape' }
  | { type: 'open-settings' }
  | { type: 'filter'; filter: ClipFilter };

/** The parts of a key press the popup reacts to. */
export interface KeyPress {
  key: string;
  shiftKey: boolean;
  /** ⌘ on macOS, Ctrl elsewhere. */
  primaryModifier: boolean;
}

/**
 * Maps a key press to a popup action, or `null` to let it type into the
 * search field. Shortcuts avoid keys the search field needs, such as Home,
 * End and plain Delete.
 */
export function popupAction({ key, shiftKey, primaryModifier }: KeyPress): PopupAction | null {
  if (primaryModifier) {
    const filterIndex = Number.parseInt(key, 10) - 1;
    const filter = FILTERS[filterIndex];
    if (filter) {
      return { type: 'filter', filter: filter.value };
    }
    switch (key.toLowerCase()) {
      case 'arrowup':
        return { type: 'first' };
      case 'arrowdown':
        return { type: 'last' };
      case 'enter':
        return { type: 'pick', alternate: true, plainText: shiftKey };
      case 'p':
        return { type: 'toggle-pin' };
      case 'e':
        return { type: 'edit' };
      case 'backspace':
      case 'delete':
        return { type: 'delete' };
      case ',':
        return { type: 'open-settings' };
      default:
        return null;
    }
  }
  switch (key) {
    case 'ArrowDown':
      return { type: 'next' };
    case 'ArrowUp':
      return { type: 'previous' };
    case 'Enter':
      return { type: 'pick', alternate: false, plainText: shiftKey };
    case 'Escape':
      return { type: 'escape' };
    default:
      return null;
  }
}
