import { describe, expect, it } from 'vitest';

import { FOREVER, historyLimitChoices, retentionChoices, retentionFromChoice } from './choices';

const WIDE = { min: 1, max: 10_000 };

describe('historyLimitChoices', () => {
  it('offers the presets in ascending order', () => {
    expect(historyLimitChoices(1_000, WIDE).map((choice) => choice.label)).toEqual([
      '100 clips',
      '500 clips',
      '1,000 clips',
      '5,000 clips',
      '10,000 clips',
    ]);
  });

  it('keeps a custom current value and drops presets out of range', () => {
    expect(
      historyLimitChoices(250, { min: 200, max: 1_000 }).map((choice) => choice.value),
    ).toEqual(['250', '500', '1000']);
  });
});

describe('retentionChoices', () => {
  it('ends with forever', () => {
    const choices = retentionChoices(30, WIDE);
    expect(choices.map((choice) => choice.label)).toEqual([
      '1 day',
      '7 days',
      '30 days',
      '90 days',
      '1 year',
      'Forever',
    ]);
  });

  it('adds a custom number of days', () => {
    expect(retentionChoices(14, WIDE).map((choice) => choice.value)).toContain('14');
  });
});

describe('retentionFromChoice', () => {
  it('reads days and forever', () => {
    expect(retentionFromChoice('30')).toBe(30);
    expect(retentionFromChoice(FOREVER)).toBeNull();
  });
});
