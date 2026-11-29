import type {
  ClipDetail,
  ClipFilter,
  ClipId,
  ClipQuery,
  ClipSummary,
  MeaningMatches,
  PickAction,
} from '$lib/ipc/types';

import { fuseResults } from './fuse-results';

/** The commands the browser needs; the real ones come from `$lib/ipc`. */
export interface HistoryApi {
  listClips(query: ClipQuery): Promise<ClipSummary[]>;
  getClip(id: ClipId): Promise<ClipDetail>;
  copyClip(id: ClipId, plainText: boolean): Promise<void>;
  pasteClip(id: ClipId, plainText: boolean): Promise<void>;
  copyText(text: string): Promise<void>;
  pasteText(text: string): Promise<void>;
  searchByMeaning(search: string, filter: ClipFilter): Promise<MeaningMatches>;
  setClipPinned(id: ClipId, pinned: boolean): Promise<void>;
  deleteClip(id: ClipId): Promise<void>;
}

/** Searches shorter than this are not looked up by meaning. */
const MIN_MEANING_CHARS = 3;
/**
 * Typing pauses this long before a search is looked up by meaning (and
 * translated to English).
 */
const MEANING_DELAY_MS = 300;

/** Nothing found beyond the words of a search. */
const NO_MATCHES: MeaningMatches = { translated: [], related: [] };

/** How many clips each request loads; more arrive as the list scrolls. */
export const PAGE_SIZE = 100;

/**
 * The state of the popup: the clips matching the search and filter, the
 * selected clip and its preview. Responses that arrive after a newer request
 * are ignored, so typing fast never shows stale results.
 */
export class HistoryBrowser {
  clips = $state<ClipSummary[]>([]);
  search = $state('');
  filter = $state<ClipFilter>('all');
  selectedId = $state<ClipId | null>(null);
  detail = $state<ClipDetail | null>(null);
  hasMore = $state(false);
  /** Whether a list has arrived yet, so an empty one means an empty history. */
  loaded = $state(false);
  error = $state<string | null>(null);
  /** Whether search by meaning is ready to add related clips. */
  meaningReady = $state(false);
  /** Whether the search is still being looked up by meaning. */
  searchingFurther = $state(false);

  readonly selected = $derived(this.clips.find((clip) => clip.id === this.selectedId) ?? null);

  readonly #api: HistoryApi;
  readonly #meaningDelayMs: number;
  #listRequest = 0;
  #pageRequest = 0;
  #detailRequest = 0;
  /** Counts searches, so a late page or answer by meaning is dropped. */
  #searchRequest = 0;
  /** Whether a reload is on its way: no page is added meanwhile. */
  #reloading = false;
  /**
   * The clips that match word for word, newest first, as loaded: where the
   * next page starts. Clips found only by meaning are not among them.
   */
  #literal: readonly ClipSummary[] = [];
  /** The search and filter the loaded pages are for. */
  #loadedKey = '';
  /** What the last search found beyond its words, and what it was. */
  #further: { key: string; matches: MeaningMatches } = { key: '', matches: NO_MATCHES };

  constructor(api: HistoryApi, { meaningDelayMs = MEANING_DELAY_MS } = {}) {
    this.#api = api;
    this.#meaningDelayMs = meaningDelayMs;
  }

  /**
   * Reloads the list, keeping the selection when it is still listed. The
   * same search keeps the pages already loaded and, meanwhile, what it found
   * beyond its words, so the list neither shrinks nor jumps as the history
   * changes.
   */
  async reload(): Promise<void> {
    const request = ++this.#listRequest;
    const searchRequest = ++this.#searchRequest;
    const key = this.#searchKey();
    const sameSearch = key === this.#loadedKey;
    const limit = sameSearch ? Math.max(PAGE_SIZE, this.#literal.length) : PAGE_SIZE;
    this.#reloading = true;
    // Looking the same search up again is quiet: what it found stays listed.
    this.searchingFurther = this.#looksFurther() && this.#further.key !== key;
    const page = await this.#attempt(() => this.#api.listClips(this.#query(0, limit)));
    if (request !== this.#listRequest) {
      return;
    }
    this.#reloading = false;
    if (!page) {
      this.searchingFurther = false;
      return;
    }
    this.#literal = page;
    this.#loadedKey = key;
    const further =
      this.#looksFurther() && this.#further.key === key ? this.#further.matches : NO_MATCHES;
    this.clips = fuseResults(page, further.related, further.translated);
    this.hasMore = page.length === limit;
    this.loaded = true;
    const kept = this.clips.some((clip) => clip.id === this.selectedId);
    await this.select(kept ? this.selectedId : (this.clips[0]?.id ?? null));
    await this.#addRelated(searchRequest);
  }

  /**
   * Appends the next page, when there is one. Not while a reload is on its
   * way: the page would continue a list about to be replaced.
   */
  async loadMore(): Promise<void> {
    if (!this.hasMore || this.#reloading) {
      return;
    }
    const request = ++this.#pageRequest;
    const searchRequest = this.#searchRequest;
    const offset = this.#literal.length;
    const page = await this.#attempt(() => this.#api.listClips(this.#query(offset, PAGE_SIZE)));
    if (!page || request !== this.#pageRequest || searchRequest !== this.#searchRequest) {
      return;
    }
    // A clip already listed some other way keeps its place.
    const added = page.filter((clip) => !this.#isListed(clip.id));
    this.#literal = [...this.#literal, ...page];
    this.clips = [...this.clips, ...added];
    this.hasMore = page.length === PAGE_SIZE;
  }

  /**
   * Looks the search up by meaning and through its English translation, and
   * merges what it finds into the list, one ranking for all. The selection
   * follows the top of the list unless it was moved. A failure only means
   * nothing more is found.
   */
  async #addRelated(searchRequest: number): Promise<void> {
    if (!this.#looksFurther()) {
      this.#further = { key: '', matches: NO_MATCHES };
      this.searchingFurther = false;
      return;
    }
    const search = this.search.trim();
    await new Promise((resolve) => setTimeout(resolve, this.#meaningDelayMs));
    if (searchRequest !== this.#searchRequest) {
      return;
    }
    const key = this.#searchKey();
    let matches: MeaningMatches;
    try {
      matches = await this.#api.searchByMeaning(search, this.filter);
    } catch {
      matches = NO_MATCHES;
    }
    if (searchRequest !== this.#searchRequest) {
      return;
    }
    this.#further = { key, matches };
    this.searchingFurther = false;
    const followsTop = this.selectedId === null || this.selectedId === this.clips[0]?.id;
    this.clips = fuseResults(this.#literal, matches.related, matches.translated);
    if (followsTop) {
      await this.select(this.clips[0]?.id ?? null);
    }
  }

  /** Starts over: empty search, every kind, first clip selected. */
  async reset(): Promise<void> {
    this.search = '';
    this.filter = 'all';
    this.selectedId = null;
    await this.reload();
  }

  async setSearch(search: string): Promise<void> {
    this.search = search;
    await this.reload();
  }

  async setFilter(filter: ClipFilter): Promise<void> {
    this.filter = filter;
    await this.reload();
  }

  async select(id: ClipId | null): Promise<void> {
    this.selectedId = id;
    const request = ++this.#detailRequest;
    if (id === null) {
      this.detail = null;
      return;
    }
    const detail = await this.#attempt(() => this.#api.getClip(id));
    if (request === this.#detailRequest) {
      this.detail = detail ?? null;
    }
  }

  /** Moves the selection by `offset` clips, loading more near the end. */
  async move(offset: number): Promise<void> {
    if (this.clips.length === 0) {
      return;
    }
    const current = this.clips.findIndex((clip) => clip.id === this.selectedId);
    const target = Math.min(Math.max(current + offset, 0), this.clips.length - 1);
    await this.select(this.clips[target]?.id ?? null);
    if (target === this.clips.length - 1) {
      await this.loadMore();
    }
  }

  async selectFirst(): Promise<void> {
    await this.select(this.clips[0]?.id ?? null);
  }

  async selectLast(): Promise<void> {
    await this.select(this.clips.at(-1)?.id ?? null);
  }

  /** Pastes or copies the selected clip; the popup then hides itself. */
  async pickSelected(action: PickAction, plainText: boolean): Promise<void> {
    const id = this.selectedId;
    if (id === null) {
      return;
    }
    await this.#attempt(() =>
      action === 'paste' ? this.#api.pasteClip(id, plainText) : this.#api.copyClip(id, plainText),
    );
  }

  /** Pastes or copies a text prepared in the compose panel. */
  async pickText(action: PickAction, text: string): Promise<void> {
    await this.#attempt(() =>
      action === 'paste' ? this.#api.pasteText(text) : this.#api.copyText(text),
    );
  }

  async togglePinSelected(): Promise<void> {
    const clip = this.selected;
    if (clip) {
      await this.#attempt(() => this.#api.setClipPinned(clip.id, !clip.pinned));
    }
  }

  /** Deletes the selected clip and selects its neighbor. */
  async deleteSelected(): Promise<void> {
    const index = this.clips.findIndex((clip) => clip.id === this.selectedId);
    const clip = this.clips[index];
    if (!clip) {
      return;
    }
    const neighbor = this.clips[index + 1] ?? this.clips[index - 1] ?? null;
    const deleted = await this.#attempt(async () => {
      await this.#api.deleteClip(clip.id);
      return true;
    });
    if (deleted) {
      this.clips = this.clips.filter((candidate) => candidate.id !== clip.id);
      this.#literal = this.#literal.filter((candidate) => candidate.id !== clip.id);
      const kept = (clips: ClipSummary[]) => clips.filter((candidate) => candidate.id !== clip.id);
      const { translated, related } = this.#further.matches;
      this.#further.matches = { translated: kept(translated), related: kept(related) };
      await this.select(neighbor?.id ?? null);
    }
  }

  /** Whether the search is looked up by meaning too. */
  #looksFurther(): boolean {
    return this.meaningReady && this.search.trim().length >= MIN_MEANING_CHARS;
  }

  #isListed(id: ClipId): boolean {
    return this.clips.some((clip) => clip.id === id);
  }

  /** What a search by meaning depends on. */
  #searchKey(): string {
    return `${this.filter}:${this.search.trim()}`;
  }

  #query(offset: number, limit: number): ClipQuery {
    return { search: this.search, filter: this.filter, offset, limit };
  }

  /** Runs a command, turning a rejection into a visible error message. */
  async #attempt<T>(command: () => Promise<T>): Promise<T | undefined> {
    try {
      const result = await command();
      this.error = null;
      return result;
    } catch (error) {
      this.error = error instanceof Error ? error.message : String(error);
      return undefined;
    }
  }
}
