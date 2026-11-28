import { describe, expect, it } from 'vitest';

import { acceleratorFromPress, acceleratorKeys, type ShortcutPress } from './accelerator';

function press(code: string, key: string, modifiers: Partial<ShortcutPress> = {}): ShortcutPress {
  return {
    code,
    key,
    ctrlKey: false,
    altKey: false,
    shiftKey: false,
    metaKey: false,
    ...modifiers,
  };
}

describe('acceleratorFromPress', () => {
  it('records modifiers in a fixed order before the key', () => {
    expect(acceleratorFromPress(press('KeyV', 'V', { shiftKey: true, altKey: true }))).toBe(
      'Alt+Shift+V',
    );
    expect(
      acceleratorFromPress(press('Digit1', '!', { metaKey: true, ctrlKey: true, shiftKey: true })),
    ).toBe('Super+Control+Shift+1');
  });

  it('uses the physical key, whatever the layout produces', () => {
    expect(acceleratorFromPress(press('KeyQ', 'a', { ctrlKey: true }))).toBe('Control+Q');
    expect(acceleratorFromPress(press('Space', ' ', { altKey: true }))).toBe('Alt+Space');
  });

  it('waits while only modifiers are held', () => {
    expect(acceleratorFromPress(press('ShiftLeft', 'Shift', { shiftKey: true }))).toBeNull();
    expect(acceleratorFromPress(press('AltLeft', 'Alt', { altKey: true }))).toBeNull();
  });

  it('rejects shortcuts that would capture ordinary typing', () => {
    expect(acceleratorFromPress(press('KeyV', 'v'))).toBeNull();
    expect(acceleratorFromPress(press('KeyV', 'V', { shiftKey: true }))).toBeNull();
  });
});

describe('acceleratorKeys', () => {
  it('names keys the Windows and Linux way', () => {
    expect(acceleratorKeys('Super+Control+Alt+Shift+KeyV', false)).toEqual([
      'Win',
      'Ctrl',
      'Alt',
      'Shift',
      'V',
    ]);
  });

  it('uses symbols on macOS', () => {
    expect(acceleratorKeys('CommandOrControl+Shift+V', true)).toEqual(['⌘', '⇧', 'V']);
    expect(acceleratorKeys('Alt+Digit2', true)).toEqual(['⌥', '2']);
  });

  it('keeps named keys as they are', () => {
    expect(acceleratorKeys('Alt+F5', false)).toEqual(['Alt', 'F5']);
  });
});
