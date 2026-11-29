import type {
  ClipDetail,
  ClipFilter,
  ClipId,
  ClipQuery,
  ClipSummary,
  PickAction,
} from '$lib/ipc/types';

/** The commands the browser needs; the real ones come from `$lib/ipc`. */
export interface HistoryApi {
  listClips(query: ClipQuery): Promise<ClipSummary[]>;
  getClip(id: ClipId): Promise<ClipDetail>;
  copyClip(id: ClipId, plainText: boolean): Promise<void>;
  pasteClip(id: ClipId, plainText: boolean): Promise<void>;
  copyText(text: string): Promise<void>;
  pasteText(text: string): Promise<void>;
  searchByMeaning(search: string, filter: ClipFilter): Promise<ClipSummary[]>;
  setClipPinned(id: ClipId, pinned: boolean): Promise<void>;
  deleteClip(id: ClipId): Promise<void>;
}

/** Searches shorter than this are not looked up by meaning. */
const MIN_MEANING_CHARS = 3;
/** Typing pauses this long before a search is looked up by meaning. */
const MEANING_DELAY_MS = 300;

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
  /**
   * Where the clips related by meaning start in `clips`, after every literal
   * match; `null` when there are none.
   */
  relatedFrom = $state<number | null>(null);

  readonly selected = $derived(this.clips.find((clip) => clip.id === this.selectedId) ?? null);

  readonly #api: HistoryApi;
  readonly #meaningDelayMs: number;
  #listRequest = 0;
  #detailRequest = 0;

  constructor(api: HistoryApi, { meaningDelayMs = MEANING_DELAY_MS } = {}) {
    this.#api = api;
    this.#meaningDelayMs = meaningDelayMs;
  }

  /** Reloads the first page, keeping the selection when it is still listed. */
  async reload(): Promise<void> {
    const request = ++this.#listRequest;
    const clips = await this.#attempt(() => this.#api.listClips(this.#query(0)));
    if (!clips || request !== this.#listRequest) {
      return;
    }
    this.clips = clips;
    this.relatedFrom = null;
    this.hasMore = clips.length === PAGE_SIZE;
    this.loaded = true;
    const kept = clips.some((clip) => clip.id === this.selectedId);
    await this.select(kept ? this.selectedId : (clips[0]?.id ?? null));
    await this.#addRelated(request);
  }

  /** Appends the next page, when there is one. */
  async loadMore(): Promise<void> {
    if (!this.hasMore) {
      return;
    }
    const request = ++this.#listRequest;
    const page = await this.#attempt(() => this.#api.listClips(this.#query(this.clips.length)));
    if (!page || request !== this.#listRequest) {
      return;
    }
    this.clips = [...this.clips, ...page];
    this.hasMore = page.length === PAGE_SIZE;
    await this.#addRelated(request);
  }

  /**
   * Once every literal match is listed, adds the clips related by meaning
   * that are not among them. A failure only means no related clips.
   */
  async #addRelated(request: number): Promise<void> {
    const search = this.search.trim();
    if (!this.meaningReady || this.hasMore || search.length < MIN_MEANING_CHARS) {
      return;
    }
    await new Promise((resolve) => setTimeout(resolve, this.#meaningDelayMs));
    if (request !== this.#listRequest) {
      return;
    }
    let related: ClipSummary[];
    try {
      related = await this.#api.searchByMeaning(search, this.filter);
    } catch {
      return;
    }
    if (request !== this.#listRequest) {
      return;
    }
    const added = related.filter((clip) => !this.clips.some((listed) => listed.id === clip.id));
    if (added.length > 0) {
      this.relatedFrom = this.clips.length;
      this.clips = [...this.clips, ...added];
      if (this.selectedId === null) {
        await this.select(added[0]?.id ?? null);
      }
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
      await this.select(neighbor?.id ?? null);
    }
  }

  #query(offset: number): ClipQuery {
    return { search: this.search, filter: this.filter, offset, limit: PAGE_SIZE };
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
