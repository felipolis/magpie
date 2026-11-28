const UNITS = ['B', 'KB', 'MB', 'GB'] as const;
const STEP = 1024;
const number = new Intl.NumberFormat('en', { maximumFractionDigits: 1 });

/** A size in bytes as people read it: "820 B", "12.4 KB", "3 MB". */
export function formatBytes(bytes: number): string {
  let value = bytes;
  let unit = 0;
  while (value >= STEP && unit < UNITS.length - 1) {
    value /= STEP;
    unit += 1;
  }
  return `${number.format(value)} ${UNITS[unit] ?? 'B'}`;
}
