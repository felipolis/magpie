import { describe, expect, it } from 'vitest';

import type { ClipId, ClipSummary } from '$lib/ipc/types';

import { fuseResults } from './fuse-results';

function clip(id: ClipId): ClipSummary {
  return {
    id,
    kind: 'text',
    summary: `clip ${String(id)}`,
    hasFormatting: false,
    image: null,
    fileCount: 0,
    source: null,
    pinned: false,
    createdAt: 0,
    copiedAt: 0,
    copyCount: 1,
    contentType: null,
    sensitive: null,
    sizeBytes: 6,
  };
}

function fused(...lists: ClipId[][]): ClipId[] {
  return fuseResults(...lists.map((ids) => ids.map(clip))).map((summary) => summary.id);
}

describe('fuseResults', () => {
  it('keeps the literal matches when nothing is related by meaning', () => {
    expect(fused([3, 1, 2], [])).toEqual([3, 1, 2]);
  });

  it('lists the clips related by meaning when nothing matches literally', () => {
    expect(fused([], [7, 8])).toEqual([7, 8]);
  });

  it('puts a clip found both ways first', () => {
    expect(fused([1, 2, 3], [3, 9])).toEqual([3, 1, 2, 9]);
  });

  it('takes turns otherwise, a literal match first, each list in its own order', () => {
    expect(fused([1, 2, 3], [7, 8])).toEqual([1, 7, 2, 8, 3]);
  });

  it('ranks a clip found by meaning and by the translation above a literal match', () => {
    expect(fused([1, 2], [6, 9], [5, 6])).toEqual([6, 1, 5, 2, 9]);
  });

  it('breaks a tie by the earlier list: meaning before a recent translated match', () => {
    expect(fused([], [7, 8], [8, 7])).toEqual([7, 8]);
  });
});
