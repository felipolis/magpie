import type { Limit } from '$lib/ipc/types';

/** A choice in a settings menu; `value` is how it is encoded in a `<select>`. */
export interface Choice {
  value: string;
  label: string;
}

/** The value a `<select>` uses for "keep clips forever". */
export const FOREVER = 'forever';

const HISTORY_LIMIT_PRESETS = [100, 500, 1_000, 5_000, 10_000];
const RETENTION_PRESETS_DAYS = [1, 7, 30, 90, 365];
const DAYS_PER_YEAR = 365;

const count = new Intl.NumberFormat('en');

/** How many clips the history keeps: presets within the limits, plus the current value. */
export function historyLimitChoices(current: number, limit: Limit): Choice[] {
  return withinLimit(HISTORY_LIMIT_PRESETS, current, limit).map((value) => ({
    value: String(value),
    label: `${count.format(value)} clips`,
  }));
}

/** How long unpinned clips are kept: presets within the limits, the current value, and forever. */
export function retentionChoices(currentDays: number | null, limit: Limit): Choice[] {
  const days = withinLimit(RETENTION_PRESETS_DAYS, currentDays, limit);
  return [
    ...days.map((value) => ({ value: String(value), label: durationLabel(value) })),
    { value: FOREVER, label: 'Forever' },
  ];
}

/** Reads a retention choice back into days, `null` meaning forever. */
export function retentionFromChoice(value: string): number | null {
  return value === FOREVER ? null : Number(value);
}

function withinLimit(presets: number[], current: number | null, limit: Limit): number[] {
  const values = presets.filter((value) => value >= limit.min && value <= limit.max);
  if (current !== null && !values.includes(current)) {
    values.push(current);
  }
  return values.sort((first, second) => first - second);
}

function durationLabel(days: number): string {
  if (days === DAYS_PER_YEAR) {
    return '1 year';
  }
  return days === 1 ? '1 day' : `${count.format(days)} days`;
}
