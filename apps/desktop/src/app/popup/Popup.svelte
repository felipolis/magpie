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
    setClipPinned,
    updateSettings,
  } from '$lib/ipc/commands';
  import { onHistoryChanged, onPopupShown, onSettingsChanged } from '$lib/ipc/events';
  import type { ClipId, Settings } from '$lib/ipc/types';
  import { hasPrimaryModifier, primaryModifierLabel } from '$lib/platform';
  import { applyTheme, followSystemTheme } from '$lib/theme';
  import BrandMark from '$lib/ui/BrandMark.svelte';
  import Button from '$lib/ui/Button.svelte';
  import IconButton from '$lib/ui/IconButton.svelte';

  const LIST_ID = 'clip-list';

  const browser = new HistoryBrowser({
    listClips,
    getClip,
    copyClip,
    setClipPinned,
    deleteClip,
  });

  let settings = $state<Settings | null>(null);
  let now = $state(Date.now());
  let searchInput = $state<HTMLInputElement>();

  const narrowed = $derived(browser.search.trim() !== '' || browser.filter !== 'all');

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
      case 'copy':
        void browser.copySelected(action.plainText);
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
  <header>
    <BrandMark />
    <SearchField
      bind:input={searchInput}
      value={browser.search}
      listId={LIST_ID}
      activeOptionId={browser.selectedId === null ? null : optionId(browser.selectedId)}
      oninput={(search) => {
        void browser.setSearch(search);
      }}
    />
    <IconButton
      label="Settings ({primaryModifierLabel} ,)"
      onclick={() => {
        void openSettings();
      }}
    >
      <Settings2 />
    </IconButton>
  </header>

  <nav class="filters">
    <FilterBar
      value={browser.filter}
      onchange={(filter) => {
        void browser.setFilter(filter);
      }}
    />
  </nav>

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

  {#if browser.loaded && browser.clips.length === 0}
    <div class="empty">
      <EmptyState reason={narrowed ? 'search' : 'history'} />
    </div>
  {:else}
    <div class="content">
      <div class="list">
        <ClipList
          id={LIST_ID}
          clips={browser.clips}
          selectedId={browser.selectedId}
          {now}
          {optionId}
          onselect={(id) => {
            void browser.select(id);
          }}
          oncopy={(id) => {
            void browser.select(id).then(() => browser.copySelected(false));
          }}
          onendreached={() => {
            void browser.loadMore();
          }}
        />
      </div>
      <div class="preview">
        {#if browser.detail}
          <PreviewPane
            clip={browser.detail}
            {now}
            oncopy={(plainText) => {
              void browser.copySelected(plainText);
            }}
            ontogglepin={() => {
              void browser.togglePinSelected();
            }}
            ondelete={() => {
              void browser.deleteSelected();
            }}
          />
        {/if}
      </div>
    </div>
  {/if}

  <footer>
    {#if browser.error}
      <p class="error" role="alert">{browser.error}</p>
    {:else}
      <KeyboardHints />
    {/if}
  </footer>
</main>

<style>
  .popup {
    display: flex;
    flex-direction: column;
    height: 100vh;
    overflow: hidden;
    background: var(--color-canvas);
  }

  header {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-3) var(--space-3) var(--space-2) var(--space-4);
  }

  .filters {
    position: relative;
    padding: var(--space-1) var(--space-4) var(--space-3);
  }

  /* The sheen of a magpie's wing, as the line between search and results. */
  .filters::after {
    content: '';
    position: absolute;
    inset-inline: 0;
    bottom: 0;
    height: var(--size-sheen-line);
    background: var(--gradient-sheen-line);
  }

  .paused {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    padding: var(--space-1) var(--space-2) var(--space-1) var(--space-4);
    background: var(--color-warning-soft);
    font-size: var(--text-sm);
  }

  .empty {
    flex: 1;
    min-height: 0;
  }

  .content {
    display: grid;
    flex: 1;
    grid-template-columns: var(--size-list-width) minmax(0, 1fr);
    min-height: 0;
  }

  .list {
    min-height: 0;
  }

  .preview {
    min-height: 0;
    padding: var(--space-3) var(--space-3) var(--space-3) var(--space-1);
  }

  footer {
    padding: var(--space-2) var(--space-4);
    border-top: var(--border-width) solid var(--color-border);
  }

  .error {
    margin: 0;
    color: var(--color-danger);
    font-size: var(--text-sm);
  }
</style>
