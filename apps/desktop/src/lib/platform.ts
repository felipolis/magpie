/** Whether the interface runs on macOS, where shortcuts use ⌘ instead of Ctrl. */
export const isMac = navigator.userAgent.includes('Mac');

/**
 * Whether the platform's primary modifier is held: ⌘ on macOS, Ctrl
 * elsewhere.
 */
export function hasPrimaryModifier(event: KeyboardEvent | MouseEvent): boolean {
  return isMac ? event.metaKey : event.ctrlKey;
}

/** The label of the primary modifier, for keyboard hints. */
export const primaryModifierLabel = isMac ? '⌘' : 'Ctrl';
