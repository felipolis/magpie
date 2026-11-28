import { describe, expect, it } from 'vitest';

import { formatRelativeTime } from './relative-time';

const NOW = new Date(2026, 10, 27, 12, 0, 0).getTime();
const MINUTE = 60_000;
const HOUR = 60 * MINUTE;
const DAY = 24 * HOUR;

describe('formatRelativeTime', () => {
  it('reads very recent changes as now', () => {
    expect(formatRelativeTime(NOW - 10_000, NOW)).toBe('just now');
  });

  it('counts minutes, hours and days', () => {
    expect(formatRelativeTime(NOW - 5 * MINUTE, NOW)).toBe('5 min. ago');
    expect(formatRelativeTime(NOW - 3 * HOUR, NOW)).toBe('3 hr. ago');
    expect(formatRelativeTime(NOW - DAY, NOW)).toBe('yesterday');
    expect(formatRelativeTime(NOW - 4 * DAY, NOW)).toBe('4 days ago');
  });

  it('shows a date after a week, with the year only when it differs', () => {
    expect(formatRelativeTime(new Date(2026, 10, 3).getTime(), NOW)).toBe('Nov 3');
    expect(formatRelativeTime(new Date(2025, 0, 9).getTime(), NOW)).toBe('Jan 9, 2025');
  });

  it('treats times in the future as now', () => {
    expect(formatRelativeTime(NOW + MINUTE, NOW)).toBe('just now');
  });
});
