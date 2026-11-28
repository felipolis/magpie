import { describe, expect, it } from 'vitest';

import { formatBytes } from './bytes';

describe('formatBytes', () => {
  it('keeps small sizes in bytes', () => {
    expect(formatBytes(0)).toBe('0 B');
    expect(formatBytes(1023)).toBe('1,023 B');
  });

  it('moves to larger units in steps of 1024', () => {
    expect(formatBytes(1024)).toBe('1 KB');
    expect(formatBytes(12.4 * 1024)).toBe('12.4 KB');
    expect(formatBytes(3 * 1024 * 1024)).toBe('3 MB');
  });

  it('stops at gigabytes', () => {
    expect(formatBytes(5 * 1024 ** 4)).toBe('5,120 GB');
  });
});
