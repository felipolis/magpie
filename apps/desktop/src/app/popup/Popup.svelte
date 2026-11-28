<script lang="ts">
  import Settings2 from '@lucide/svelte/icons/settings-2';
  import { onMount } from 'svelte';

  import ClipList from '$features/history/ClipList.svelte';
  import EmptyState from '$features/history/EmptyState.svelte';
  import FilterBar from '$features/history/FilterBar.svelte';
  import { HistoryBrowser } from '$features/history/history-browser.svelte';
  import KeyboardHints from '$features/history/KeyboardHints.svelte';
  import { type PopupAction, popupAction } from '$features/history/keyboard';
  import SearchField from '$features/history/SearchField.svelte';
  import PreviewPane from '$features/preview/PreviewPane.svelte';
  import {
    copyClip,
    deleteClip,
    getClip,
    getSettings,
    hidePopup,
    listClips,
    openSettings,
    pasteClip,
    setClipPinned,
    updateSettings,
  } from '$lib/ipc/commands';
  import { onHistoryChanged, onPopupShown, onSettingsChanged } from '$lib/ipc/events';
  import type { ClipId, PickAction, Settings } from '$lib/ipc/types';
  import { hasPrimaryModifier, primaryModifierLabel } from '$lib/platform';
  import { applyTheme, followSystemTheme } from '$lib/theme';
  import BrandMark from '$lib/ui/BrandMark.svelte';
  import Button from '$lib/ui/Button.svelte';

  const LIST_ID = 'clip-list';

  const browser = new HistoryBrowser({
    listClips,
    getClip,
    copyClip,
    pasteClip,
    setClipPinned,
    deleteClip,
  });

  let settings = $state<Settings | null>(null);
  /** Whether this system lets Magpie paste into other applications. */
  let canPaste = $state(true);
  let now = $state(Date.now());
  let searchInput = $state<HTMLInputElement>();

  const narrowed = $derived(browser.search.trim() !== '' || browser.filter !== 'all');
  /** What Enter does: the chosen action, or copy where pasting is impossible. */
  const primaryAction = $derived<PickAction>(canPaste ? (settings?.pickAction ?? 'paste') : 'copy');
  /** What Ctrl+Enter does, when there is a second action at all. */
  const alternateAction = $derived<PickAction | null>(
    canPaste ? (primaryAction === 'paste' ? 'copy' : 'paste') : null,
  );

  function optionId(id: ClipId): string {
    return `clip-${String(id)}`;
  }

  function useSettings(next: Settings): void {
    settings = next;
    applyTheme(next.theme);
  }

  async function resumeCapturing(): Promise<void> {
    if (settings) {
      const view = await updateSettings({ ...settings, capturePaused: false });
      useSettings(view.settings);
    }
  }

  function pick(alternate: boolean, plainText: boolean): void {
    const action = alternate ? (alternateAction ?? primaryAction) : primaryAction;
    void browser.pickSelected(action, plainText);
  }

  function perform(action: PopupAction): void {
    switch (action.type) {
      case 'next':
        void browser.move(1);
        break;
      case 'previous':
        void browser.move(-1);
        break;
      case 'first':
        void browser.selectFirst();
        break;
      case 'last':
        void browser.selectLast();
        break;
      case 'pick':
        pick(action.alternate, action.plainText);
        break;
      case 'toggle-pin':
        void browser.togglePinSelected();
        break;
      case 'delete':
        void browser.deleteSelected();
        break;
      case 'filter':
        void browser.setFilter(action.filter);
        break;
      case 'open-settings':
        void openSettings();
        break;
      case 'escape':
        if (browser.search === '') {
          void hidePopup();
        } else {
          void browser.setSearch('');
        }
        break;
    }
  }

  function handleKeydown(event: KeyboardEvent): void {
    const action = popupAction({
      key: event.key,
      shiftKey: event.shiftKey,
      primaryModifier: hasPrimaryModifier(event),
    });
    if (action) {
      event.preventDefault();
      perform(action);
    }
  }

  onMount(() => {
    const stopFollowingTheme = followSystemTheme();
    const subscriptions = [
      onHistoryChanged(() => {
        now = Date.now();
        void browser.reload();
      }),
      onPopupShown(() => {
        now = Date.now();
        searchInput?.focus();
        void browser.reset();
      }),
      onSettingsChanged(useSettings),
    ];
    void getSettings().then((view) => {
      canPaste = view.pasteUnavailable === null;
      useSettings(view.settings);
    });
    void browser.reload();
    searchInput?.focus();

    return () => {
      stopFollowingTheme();
      for (const subscription of subscriptions) {
        void subscription.then((unlisten) => {
          unlisten();
        });
      }
    };
  });
</script>

<svelte:window onkeydown={handleKeydown} />

<main class="popup">
  <header class="masthead">
    <BrandMark />
    <div class="title">
      <h1>Magpie</h1>
      <p>Everything you copy, close at hand.</p>
    </div>
    <Button
      onclick={() => {
        void openSettings();
      }}
      title="Settings ({primaryModifierLabel} ,)"
    >
      <Settings2 aria-hidden="true" />
      Settings
    </Button>
  </header>

  {#if settings?.capturePaused}
    <div class="paused" role="status">
      <span>Capturing is paused. New copies are not being saved.</span>
      <Button
        variant="ghost"
        onclick={() => {
          void resumeCapturing();
        }}
      >
        Resume
      </Button>
    </div>
  {/if}

  <div class="panels">
    <section class="panel history" aria-label="History">
      <SearchField
        bind:input={searchInput}
        value={browser.search}
        listId={LIST_ID}
        activeOptionId={browser.selectedId === null ? null : optionId(browser.selectedId)}
        oninput={(search) => {
          void browser.setSearch(search);
        }}
      />
      <FilterBar
        value={browser.filter}
        onchange={(filter) => {
          void browser.setFilter(filter);
        }}
      />
      {#if browser.loaded && browser.clips.length === 0}
        <EmptyState reason={narrowed ? 'search' : 'history'} />
      {:else}
        <ClipList
          id={LIST_ID}
          clips={browser.clips}
          selectedId={browser.selectedId}
          {now}
          {primaryAction}
          {optionId}
          onselect={(id) => {
            void browser.select(id);
          }}
          onpick={(id) => {
            void browser.select(id).then(() => {
              pick(false, false);
            });
          }}
          ondelete={(id) => {
            void browser.select(id).then(() => browser.deleteSelected());
          }}
          onendreached={() => {
            void browser.loadMore();
          }}
        />
      {/if}
    </section>

    <section class="panel preview" aria-label="Preview">
      {#if browser.detail}
        <PreviewPane
          clip={browser.detail}
          {now}
          {primaryAction}
          {alternateAction}
          onpick={(alternate, plainText) => {
            pick(alternate, plainText);
          }}
          ontogglepin={() => {
            void browser.togglePinSelected();
          }}
          ondelete={() => {
            void browser.deleteSelected();
          }}
        />
      {:else}
        <p class="no-preview">Select a clip to see it here.</p>
      {/if}
    </section>
  </div>

  <footer>
    {#if browser.error}
      <p class="error" role="alert">{browser.error}</p>
    {:else}
      <KeyboardHints {primaryAction} {alternateAction} />
    {/if}
  </footer>
</main>

<style>
  .popup {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    height: 100vh;
    padding: var(--space-5) var(--space-5) var(--space-3);
    overflow: hidden;
    background: var(--color-canvas);
  }

  .masthead {
    position: relative;
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding-bottom: var(--space-4);
  }

  /* The sheen of a magpie's wing, under the app's name. */
  .masthead::after {
    content: '';
    position: absolute;
    inset-inline: 0;
    bottom: 0;
    height: var(--size-sheen-line);
    background: var(--gradient-sheen-line);
  }

  .title {
    flex: 1;
    min-width: 0;
  }

  h1 {
    margin: 0;
    font-size: var(--text-2xl);
    font-weight: var(--weight-bold);
    line-height: var(--leading-tight);
  }

  .title p {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--text-sm);
  }

  .paused {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    padding: var(--space-1) var(--space-2) var(--space-1) var(--space-4);
    border-radius: var(--radius-lg);
    background: var(--color-warning-soft);
  }

  .panels {
    display: grid;
    flex: 1;
    grid-template-columns: minmax(0, var(--share-list)) minmax(0, var(--share-preview));
    gap: var(--space-4);
    min-height: 0;
  }

  .panel {
    display: flex;
    flex-direction: column;
    min-height: 0;
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-xl);
    background: var(--color-surface);
    box-shadow: var(--shadow-sm);
  }

  .history {
    gap: var(--space-3);
    padding: var(--space-4) var(--space-4) 0;
  }

  .no-preview {
    margin: auto;
    color: var(--color-text-subtle);
  }

  .error {
    margin: 0;
    color: var(--color-danger);
    font-size: var(--text-sm);
  }
</style>
