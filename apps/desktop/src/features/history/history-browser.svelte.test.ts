import { describe, expect, it, vi } from 'vitest';

import type { ClipDetail, ClipId, ClipQuery, ClipSummary } from '$lib/ipc/types';

import { HistoryBrowser, PAGE_SIZE } from './history-browser.svelte';

function clip(id: ClipId, summary = `clip ${String(id)}`): ClipSummary {
  return {
    id,
    kind: 'text',
    summary,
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
    sizeBytes: summary.length,
  };
}

function detail(summary: ClipSummary): ClipDetail {
  return {
    ...summary,
    text: summary.summary,
    textTruncated: false,
    html: null,
    files: [],
    imageText: null,
    imageDescription: null,
  };
}

/** An in-memory history answering queries like the Rust side does. */
function fakeApi(clips: ClipSummary[]) {
  const api = {
    clips,
    listClips: vi.fn((query: ClipQuery) =>
      Promise.resolve(
        api.clips
          .filter((candidate) => candidate.summary.includes(query.search))
          .slice(query.offset, query.offset + query.limit),
      ),
    ),
    getClip: vi.fn((id: ClipId) => {
      const found = api.clips.find((candidate) => candidate.id === id);
      return found ? Promise.resolve(detail(found)) : Promise.reject(new Error('not found'));
    }),
    copyClip: vi.fn(() => Promise.resolve()),
    pasteClip: vi.fn(() => Promise.resolve()),
    copyText: vi.fn(() => Promise.resolve()),
    pasteText: vi.fn(() => Promise.resolve()),
    translated: [] as ClipSummary[],
    related: [] as ClipSummary[],
    searchByMeaning: vi.fn(() =>
      Promise.resolve({ translated: api.translated, related: api.related }),
    ),
    setClipPinned: vi.fn(() => Promise.resolve()),
    deleteClip: vi.fn((id: ClipId) => {
      api.clips = api.clips.filter((candidate) => candidate.id !== id);
      return Promise.resolve();
    }),
  };
  return api;
}

function ids(count: number): ClipSummary[] {
  return Array.from({ length: count }, (_, index) => clip(index + 1));
}

describe('HistoryBrowser', () => {
  it('selects and previews the first clip after loading', async () => {
    const browser = new HistoryBrowser(fakeApi(ids(3)));

    await browser.reload();

    expect(browser.clips).toHaveLength(3);
    expect(browser.selectedId).toBe(1);
    expect(browser.detail?.text).toBe('clip 1');
  });

  it('is loaded only once a list has arrived', async () => {
    const browser = new HistoryBrowser(fakeApi([]));
    expect(browser.loaded).toBe(false);

    await browser.reload();

    expect(browser.loaded).toBe(true);
    expect(browser.clips).toEqual([]);
  });

  it('keeps the selection across reloads while the clip is listed', async () => {
    const browser = new HistoryBrowser(fakeApi(ids(3)));
    await browser.reload();
    await browser.select(3);

    await browser.reload();

    expect(browser.selectedId).toBe(3);
  });

  it('moves the selection within the bounds of the list', async () => {
    const browser = new HistoryBrowser(fakeApi(ids(3)));
    await browser.reload();

    await browser.move(1);
    expect(browser.selectedId).toBe(2);
    await browser.move(10);
    expect(browser.selectedId).toBe(3);
    await browser.move(-10);
    expect(browser.selectedId).toBe(1);
  });

  it('loads the next page when the selection reaches the end', async () => {
    const browser = new HistoryBrowser(fakeApi(ids(PAGE_SIZE + 5)));
    await browser.reload();
    expect(browser.hasMore).toBe(true);

    await browser.selectLast();
    await browser.move(1);

    expect(browser.clips).toHaveLength(PAGE_SIZE + 5);
    expect(browser.hasMore).toBe(false);
  });

  it('ignores answers to searches that were replaced by newer ones', async () => {
    const api = fakeApi([clip(1, 'apple'), clip(2, 'banana')]);
    let releaseSlow: () => void = () => undefined;
    api.listClips.mockImplementationOnce(
      (query: ClipQuery) =>
        new Promise((resolve) => {
          releaseSlow = () => {
            resolve(api.clips.filter((candidate) => candidate.summary.includes(query.search)));
          };
        }),
    );
    const browser = new HistoryBrowser(api);

    const slow = browser.setSearch('a');
    await browser.setSearch('banana');
    releaseSlow();
    await slow;

    expect(browser.clips.map((candidate) => candidate.summary)).toEqual(['banana']);
  });

  it('selects the next clip after deleting the selected one', async () => {
    const api = fakeApi(ids(3));
    const browser = new HistoryBrowser(api);
    await browser.reload();
    await browser.select(2);

    await browser.deleteSelected();

    expect(api.deleteClip).toHaveBeenCalledWith(2);
    expect(browser.clips.map((candidate) => candidate.id)).toEqual([1, 3]);
    expect(browser.selectedId).toBe(3);
  });

  it('selects the previous clip after deleting the last one', async () => {
    const browser = new HistoryBrowser(fakeApi(ids(2)));
    await browser.reload();
    await browser.select(2);

    await browser.deleteSelected();

    expect(browser.selectedId).toBe(1);
  });

  it('pastes or copies the selected clip as asked', async () => {
    const api = fakeApi(ids(1));
    const browser = new HistoryBrowser(api);
    await browser.reload();

    await browser.pickSelected('paste', false);
    await browser.pickSelected('copy', true);

    expect(api.pasteClip).toHaveBeenCalledWith(1, false);
    expect(api.copyClip).toHaveBeenCalledWith(1, true);
  });

  it('pastes or copies a prepared text as asked', async () => {
    const api = fakeApi(ids(1));
    const browser = new HistoryBrowser(api);

    await browser.pickText('paste', 'edited');
    await browser.pickText('copy', 'converted');

    expect(api.pasteText).toHaveBeenCalledWith('edited');
    expect(api.copyText).toHaveBeenCalledWith('converted');
  });

  it('merges the clips related by meaning into one list, and selects its top', async () => {
    const api = fakeApi([clip(1, 'apple pie'), clip(2, 'apple cider'), clip(4, 'banana bread')]);
    api.related = [clip(2, 'apple cider'), clip(3, 'cherry tart')];
    const browser = new HistoryBrowser(api, { meaningDelayMs: 0 });
    browser.meaningReady = true;

    await browser.setSearch('apple');

    expect(browser.clips.map((summary) => summary.id)).toEqual([2, 1, 3]);
    expect(browser.selectedId).toBe(2);
    expect(api.searchByMeaning).toHaveBeenCalledWith('apple', 'all');
  });

  it('lists the clips found through the translation of a search', async () => {
    const api = fakeApi([clip(1, 'navio pirata'), clip(2, 'a ship at sea')]);
    api.translated = [clip(2, 'a ship at sea')];
    api.related = [clip(2, 'a ship at sea'), clip(3, 'a fishing boat')];
    const browser = new HistoryBrowser(api, { meaningDelayMs: 0 });
    browser.meaningReady = true;

    await browser.setSearch('navio');

    expect(browser.clips.map((summary) => summary.id)).toEqual([2, 1, 3]);
    expect(browser.selectedId).toBe(2);
  });

  it('keeps a moved selection when the clips related by meaning arrive', async () => {
    const api = fakeApi([clip(1, 'apple pie'), clip(2, 'apple cider')]);
    let release: () => void = () => undefined;
    api.searchByMeaning.mockImplementationOnce(
      () =>
        new Promise((resolve) => {
          release = () => {
            resolve({ translated: [], related: [clip(3, 'cherry tart')] });
          };
        }),
    );
    const browser = new HistoryBrowser(api, { meaningDelayMs: 0 });
    browser.meaningReady = true;

    const searching = browser.setSearch('apple');
    await vi.waitFor(() => {
      expect(api.searchByMeaning).toHaveBeenCalled();
    });
    await browser.select(2);
    release();
    await searching;

    expect(browser.clips.map((summary) => summary.id)).toEqual([1, 3, 2]);
    expect(browser.selectedId).toBe(2);
  });

  it('lists a clip once when a later page matches what meaning already found', async () => {
    const api = fakeApi(ids(PAGE_SIZE + 5));
    api.related = [clip(PAGE_SIZE + 3)];
    const browser = new HistoryBrowser(api, { meaningDelayMs: 0 });
    browser.meaningReady = true;
    await browser.setSearch('clip');
    expect(browser.clips[1]?.id).toBe(PAGE_SIZE + 3);

    await browser.loadMore();

    expect(browser.clips).toHaveLength(PAGE_SIZE + 5);
    expect(browser.hasMore).toBe(false);
  });

  it('says it is still searching until the search by meaning answers', async () => {
    const api = fakeApi([clip(1, 'apple pie')]);
    let release: () => void = () => undefined;
    api.searchByMeaning.mockImplementationOnce(
      () =>
        new Promise((resolve) => {
          release = () => {
            resolve({ translated: [], related: [clip(3, 'cherry tart')] });
          };
        }),
    );
    const browser = new HistoryBrowser(api, { meaningDelayMs: 0 });
    browser.meaningReady = true;

    const searching = browser.setSearch('cherry');
    await vi.waitFor(() => {
      expect(api.searchByMeaning).toHaveBeenCalled();
    });
    expect(browser.searchingFurther).toBe(true);
    expect(browser.clips).toEqual([]);

    release();
    await searching;
    expect(browser.searchingFurther).toBe(false);
    expect(browser.clips.map((summary) => summary.id)).toEqual([3]);

    await browser.reload();
    expect(browser.searchingFurther).toBe(false);
  });

  it('looks up nothing by meaning when it is off or the search is short', async () => {
    const api = fakeApi([clip(1, 'apple pie')]);
    api.related = [clip(3, 'cherry tart')];
    const browser = new HistoryBrowser(api, { meaningDelayMs: 0 });

    await browser.setSearch('apple');
    browser.meaningReady = true;
    await browser.setSearch('ap');

    expect(api.searchByMeaning).not.toHaveBeenCalled();
    expect(browser.clips.map((summary) => summary.id)).toEqual([1]);
    expect(browser.searchingFurther).toBe(false);
  });

  it('pins the selected clip', async () => {
    const api = fakeApi(ids(1));
    const browser = new HistoryBrowser(api);
    await browser.reload();

    await browser.togglePinSelected();

    expect(api.setClipPinned).toHaveBeenCalledWith(1, true);
  });

  it('keeps the pages already loaded, and the selection, when the history changes', async () => {
    const api = fakeApi(ids(PAGE_SIZE + 5));
    const browser = new HistoryBrowser(api);
    await browser.reload();
    await browser.loadMore();
    await browser.select(PAGE_SIZE + 3);

    await browser.reload();

    expect(browser.clips).toHaveLength(PAGE_SIZE + 5);
    expect(browser.selectedId).toBe(PAGE_SIZE + 3);
  });

  it('adds no page while a reload is on its way', async () => {
    const api = fakeApi(ids(PAGE_SIZE + 5));
    const browser = new HistoryBrowser(api);
    await browser.reload();
    let release: () => void = () => undefined;
    api.listClips.mockImplementationOnce(
      () =>
        new Promise((resolve) => {
          release = () => {
            resolve([clip(1, 'apple')]);
          };
        }),
    );

    const reloading = browser.setSearch('apple');
    await browser.loadMore();
    release();
    await reloading;

    expect(browser.clips.map((summary) => summary.summary)).toEqual(['apple']);
  });

  it('stops searching further when the list cannot be loaded', async () => {
    const api = fakeApi([clip(1, 'apple pie')]);
    api.listClips.mockRejectedValueOnce('the history could not be read');
    const browser = new HistoryBrowser(api, { meaningDelayMs: 0 });
    browser.meaningReady = true;

    await browser.setSearch('apple');

    expect(browser.searchingFurther).toBe(false);
    expect(browser.error).toBe('the history could not be read');
  });

  it('shows command failures as an error message', async () => {
    const api = fakeApi(ids(1));
    api.copyClip.mockRejectedValueOnce('the clipboard could not be accessed');
    const browser = new HistoryBrowser(api);
    await browser.reload();

    await browser.pickSelected('copy', false);

    expect(browser.error).toBe('the clipboard could not be accessed');
  });

  it('starts over with an empty search when reset', async () => {
    const browser = new HistoryBrowser(fakeApi(ids(2)));
    await browser.setSearch('clip 2');
    await browser.setFilter('text');

    await browser.reset();

    expect(browser.search).toBe('');
    expect(browser.filter).toBe('all');
    expect(browser.clips).toHaveLength(2);
  });
});
