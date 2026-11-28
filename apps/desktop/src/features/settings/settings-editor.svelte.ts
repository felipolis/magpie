import type { IgnoredApp, Settings, SettingsView, SourceSummary } from '$lib/ipc/types';

/** The commands the editor needs; the real ones come from `$lib/ipc`. */
export interface SettingsApi {
  getSettings(): Promise<SettingsView>;
  updateSettings(settings: Settings): Promise<SettingsView>;
  setLaunchAtLogin(enabled: boolean): Promise<SettingsView>;
  listSources(): Promise<SourceSummary[]>;
  clearHistory(): Promise<number>;
}

/**
 * The state of the settings window. Every change is saved at once; the
 * Rust side validates it and answers with the settings it kept.
 */
export class SettingsEditor {
  view = $state<SettingsView | null>(null);
  sources = $state<SourceSummary[]>([]);
  error = $state<string | null>(null);

  /** Applications seen in the history that are not ignored yet. */
  readonly ignorableSources = $derived(
    this.sources.filter(
      (source) => !this.view?.settings.ignoredApps.some((app) => app.identity === source.identity),
    ),
  );

  readonly #api: SettingsApi;

  constructor(api: SettingsApi) {
    this.#api = api;
  }

  async load(): Promise<void> {
    const [view, sources] = await Promise.all([
      this.#attempt(() => this.#api.getSettings()),
      this.#attempt(() => this.#api.listSources()),
    ]);
    this.view = view ?? this.view;
    this.sources = sources ?? this.sources;
  }

  /** Saves a change to one or more settings. */
  async update(change: Partial<Settings>): Promise<void> {
    const current = this.view?.settings;
    if (!current) {
      return;
    }
    const view = await this.#attempt(() => this.#api.updateSettings({ ...current, ...change }));
    this.view = view ?? this.view;
  }

  async setLaunchAtLogin(enabled: boolean): Promise<void> {
    const view = await this.#attempt(() => this.#api.setLaunchAtLogin(enabled));
    this.view = view ?? this.view;
  }

  async ignore(source: SourceSummary): Promise<void> {
    const ignored: IgnoredApp = { identity: source.identity, name: source.name };
    await this.update({ ignoredApps: [...(this.view?.settings.ignoredApps ?? []), ignored] });
  }

  async stopIgnoring(identity: string): Promise<void> {
    await this.update({
      ignoredApps: (this.view?.settings.ignoredApps ?? []).filter(
        (app) => app.identity !== identity,
      ),
    });
  }

  /** Removes every unpinned clip, resolving to how many were removed. */
  async clearHistory(): Promise<number | undefined> {
    const removed = await this.#attempt(() => this.#api.clearHistory());
    this.sources = (await this.#attempt(() => this.#api.listSources())) ?? this.sources;
    return removed;
  }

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
