import { describe, expect, it } from 'vitest';

import { type KeyPress, popupAction } from './keyboard';

function press(key: string, modifiers: Partial<Omit<KeyPress, 'key'>> = {}) {
  return popupAction({ key, shiftKey: false, primaryModifier: false, ...modifiers });
}

describe('popupAction', () => {
  it('moves through the list with the arrow keys', () => {
    expect(press('ArrowDown')).toEqual({ type: 'next' });
    expect(press('ArrowUp')).toEqual({ type: 'previous' });
    expect(press('ArrowUp', { primaryModifier: true })).toEqual({ type: 'first' });
    expect(press('ArrowDown', { primaryModifier: true })).toEqual({ type: 'last' });
  });

  it('picks with Enter, the other action with the primary modifier, plain text with Shift', () => {
    expect(press('Enter')).toEqual({ type: 'pick', alternate: false, plainText: false });
    expect(press('Enter', { shiftKey: true })).toEqual({
      type: 'pick',
      alternate: false,
      plainText: true,
    });
    expect(press('Enter', { primaryModifier: true })).toEqual({
      type: 'pick',
      alternate: true,
      plainText: false,
    });
  });

  it('selects filters with the primary modifier and a digit', () => {
    expect(press('1', { primaryModifier: true })).toEqual({ type: 'filter', filter: 'all' });
    expect(press('6', { primaryModifier: true })).toEqual({ type: 'filter', filter: 'pinned' });
    expect(press('7', { primaryModifier: true })).toBeNull();
  });

  it('pins, edits, deletes and opens settings with the primary modifier', () => {
    expect(press('p', { primaryModifier: true })).toEqual({ type: 'toggle-pin' });
    expect(press('e', { primaryModifier: true })).toEqual({ type: 'edit' });
    expect(press('P', { primaryModifier: true, shiftKey: true })).toEqual({ type: 'toggle-pin' });
    expect(press('Backspace', { primaryModifier: true })).toEqual({ type: 'delete' });
    expect(press(',', { primaryModifier: true })).toEqual({ type: 'open-settings' });
  });

  it('leaves typing and text editing keys to the search field', () => {
    for (const key of ['a', 'e', 'p', '1', 'Backspace', 'Delete', 'Home', 'End', ' ']) {
      expect(press(key)).toBeNull();
    }
  });

  it('escapes with Escape', () => {
    expect(press('Escape')).toEqual({ type: 'escape' });
  });
});
