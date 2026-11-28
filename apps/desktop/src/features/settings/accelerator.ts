/**
 * Global shortcuts in the accelerator syntax of Tauri's global-shortcut
 * plugin: modifiers and a key joined by "+", e.g. "Alt+Shift+V". Keys are
 * physical key codes, so a shortcut works whatever the keyboard layout.
 */

/** The parts of a key press a shortcut is recorded from. */
export type ShortcutPress = Pick<
  KeyboardEvent,
  'code' | 'key' | 'ctrlKey' | 'altKey' | 'shiftKey' | 'metaKey'
>;

const MODIFIER_KEYS = new Set(['Control', 'Shift', 'Alt', 'AltGraph', 'Meta', 'OS']);

/** Code prefixes dropped to keep shortcuts readable: "KeyV" is stored as "V". */
const CODE_PREFIXES = ['Key', 'Digit'];

/**
 * The accelerator a key press describes, or `null` while it is incomplete:
 * only modifiers so far, or no modifier besides Shift, which would steal
 * ordinary typing.
 */
export function acceleratorFromPress(press: ShortcutPress): string | null {
  if (MODIFIER_KEYS.has(press.key) || !(press.ctrlKey || press.altKey || press.metaKey)) {
    return null;
  }
  const parts: string[] = [];
  if (press.metaKey) parts.push('Super');
  if (press.ctrlKey) parts.push('Control');
  if (press.altKey) parts.push('Alt');
  if (press.shiftKey) parts.push('Shift');
  parts.push(keyName(press.code));
  return parts.join('+');
}

const MAC_SYMBOLS: Record<string, string> = {
  super: '⌘',
  command: '⌘',
  cmd: '⌘',
  commandorcontrol: '⌘',
  cmdorctrl: '⌘',
  control: '⌃',
  ctrl: '⌃',
  alt: '⌥',
  option: '⌥',
  shift: '⇧',
};

const PC_NAMES: Record<string, string> = {
  super: 'Win',
  command: 'Win',
  cmd: 'Win',
  commandorcontrol: 'Ctrl',
  cmdorctrl: 'Ctrl',
  control: 'Ctrl',
  ctrl: 'Ctrl',
  alt: 'Alt',
  option: 'Alt',
  shift: 'Shift',
};

/** The keys of an accelerator as labels for keycaps, in the platform's style. */
export function acceleratorKeys(accelerator: string, mac: boolean): string[] {
  const names = mac ? MAC_SYMBOLS : PC_NAMES;
  return accelerator
    .split('+')
    .filter((part) => part !== '')
    .map((part) => names[part.toLowerCase()] ?? keyName(part));
}

function keyName(code: string): string {
  const prefix = CODE_PREFIXES.find(
    (candidate) => code.startsWith(candidate) && code.length > candidate.length,
  );
  return prefix ? code.slice(prefix.length) : code;
}
