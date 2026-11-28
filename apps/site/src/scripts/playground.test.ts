import { describe, expect, it } from 'vitest';

import { classify, searchable, titleOf } from './playground';

describe('classify', () => {
  it.each([
    ['https://github.com/felipolis/magpie', 'link'],
    ['#6A55C9', 'color'],
    ['#fff', 'color'],
    ['Magpies are clever birds.', 'text'],
    ['see https://example.com later', 'text'],
  ] as const)('sees %s as %s', (text, kind) => {
    expect(classify(text)).toBe(kind);
  });
});

describe('titleOf', () => {
  it('folds a copy onto one line', () => {
    expect(titleOf('Launch checklist\n  Record the demo')).toBe('Launch checklist Record the demo');
  });

  it('shortens long copies with an ellipsis', () => {
    const title = titleOf('a'.repeat(200));
    expect(title).toHaveLength(90);
    expect(title.endsWith('…')).toBe(true);
  });
});

describe('searchable', () => {
  it('ignores case and accents', () => {
    expect(searchable('Pêga Rabuda')).toBe('pega rabuda');
  });
});
