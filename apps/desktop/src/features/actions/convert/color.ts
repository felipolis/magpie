/** CSS colours: reading HEX, RGB and HSL, and writing each of them. */

export interface Rgba {
  /** 0–255 */
  r: number;
  g: number;
  b: number;
  /** 0–1 */
  a: number;
}

const OPAQUE = 1;
const CHANNEL_MAX = 255;
const PERCENT = 100;
const DEGREES = 360;
const HEX_BASE = 16;

/** Reads `#rgb`, `#rrggbb(aa)`, `rgb()`/`rgba()` or `hsl()`/`hsla()`. */
export function parseColor(text: string): Rgba | null {
  const value = text.trim().toLowerCase();
  if (value.startsWith('#')) {
    return parseHex(value.slice(1));
  }
  const match = /^(rgba?|hsla?)\((.*)\)$/.exec(value);
  if (!match?.[1] || match[2] === undefined) {
    return null;
  }
  const parts = match[2]
    .split(/[\s,/]+/)
    .filter((part) => part !== '')
    .map((part) => part.trim());
  if (parts.length < 3) {
    return null;
  }
  const alpha = parts[3] === undefined ? OPAQUE : fraction(parts[3]);
  return match[1].startsWith('rgb')
    ? {
        r: channel(parts[0] ?? ''),
        g: channel(parts[1] ?? ''),
        b: channel(parts[2] ?? ''),
        a: alpha,
      }
    : {
        ...hslToRgb(hue(parts[0] ?? ''), fraction(parts[1] ?? ''), fraction(parts[2] ?? '')),
        a: alpha,
      };
}

function parseHex(digits: string): Rgba | null {
  if (!/^[0-9a-f]+$/.test(digits) || ![3, 4, 6, 8].includes(digits.length)) {
    return null;
  }
  const full = digits.length <= 4 ? digits.replace(/./g, (digit) => digit + digit) : digits;
  const byte = (index: number): number => Number.parseInt(full.slice(index, index + 2), HEX_BASE);
  return {
    r: byte(0),
    g: byte(2),
    b: byte(4),
    a: full.length === 8 ? byte(6) / CHANNEL_MAX : OPAQUE,
  };
}

/** An RGB channel: `0`–`255` or a percentage. */
function channel(part: string): number {
  const value = Number.parseFloat(part);
  return Math.round(part.endsWith('%') ? (value / PERCENT) * CHANNEL_MAX : value);
}

/** A 0–1 value written as `0.5` or `50%`. */
function fraction(part: string): number {
  const value = Number.parseFloat(part);
  return part.endsWith('%') ? value / PERCENT : value;
}

function hue(part: string): number {
  return ((Number.parseFloat(part) % DEGREES) + DEGREES) % DEGREES;
}

function hslToRgb(h: number, s: number, l: number): Omit<Rgba, 'a'> {
  const chroma = (1 - Math.abs(2 * l - 1)) * s;
  const sector = h / 60;
  const x = chroma * (1 - Math.abs((sector % 2) - 1));
  const [r, g, b] =
    sector < 1
      ? [chroma, x, 0]
      : sector < 2
        ? [x, chroma, 0]
        : sector < 3
          ? [0, chroma, x]
          : sector < 4
            ? [0, x, chroma]
            : sector < 5
              ? [x, 0, chroma]
              : [chroma, 0, x];
  const lightness = l - chroma / 2;
  const scale = (value: number): number => Math.round((value + lightness) * CHANNEL_MAX);
  return { r: scale(r), g: scale(g), b: scale(b) };
}

function rounded(value: number, digits = 2): string {
  return String(Number(value.toFixed(digits)));
}

export function toHex({ r, g, b, a }: Rgba): string {
  const pair = (value: number): string => value.toString(HEX_BASE).padStart(2, '0');
  const alpha = a < OPAQUE ? pair(Math.round(a * CHANNEL_MAX)) : '';
  return `#${pair(r)}${pair(g)}${pair(b)}${alpha}`.toUpperCase();
}

export function toRgb({ r, g, b, a }: Rgba): string {
  return a < OPAQUE
    ? `rgb(${String(r)} ${String(g)} ${String(b)} / ${rounded(a)})`
    : `rgb(${String(r)} ${String(g)} ${String(b)})`;
}

export function toHsl({ r, g, b, a }: Rgba): string {
  const [red, green, blue] = [r, g, b].map((value) => value / CHANNEL_MAX) as [
    number,
    number,
    number,
  ];
  const max = Math.max(red, green, blue);
  const min = Math.min(red, green, blue);
  const lightness = (max + min) / 2;
  const delta = max - min;
  const saturation = delta === 0 ? 0 : delta / (1 - Math.abs(2 * lightness - 1));
  let h = 0;
  if (delta !== 0) {
    h =
      max === red
        ? ((green - blue) / delta) % 6
        : max === green
          ? (blue - red) / delta + 2
          : (red - green) / delta + 4;
  }
  const degrees = Math.round((h * 60 + DEGREES) % DEGREES);
  const hsl = `${String(degrees)} ${rounded(saturation * PERCENT, 0)}% ${rounded(lightness * PERCENT, 0)}%`;
  return a < OPAQUE ? `hsl(${hsl} / ${rounded(a)})` : `hsl(${hsl})`;
}
