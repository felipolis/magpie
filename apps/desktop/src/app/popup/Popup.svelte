<script lang="ts">
  import Settings2 from '@lucide/svelte/icons/settings-2';
  import { onMount, untrack } from 'svelte';

  import treasure from '$brand/scenes/treasure.webp';
  import ComposePanel from '$features/compose/ComposePanel.svelte';
  import { clipActions, type ConvertAction } from '$features/actions/actions';
  import ClipList from '$features/history/ClipList.svelte';
  import EmptyState from '$features/history/EmptyState.svelte';
  import FilterBar from '$features/history/FilterBar.svelte';
  import { HistoryBrowser } from '$features/history/history-browser.svelte';
  import KeyboardHints from '$features/history/KeyboardHints.svelte';
  import { type PopupAction, popupAction } from '$features/history/keyboard';
  import SearchField from '$features/history/SearchField.svelte';
  import PerchedMagpie from '$features/mascot/PerchedMagpie.svelte';
  import PreviewPane from '$features/preview/PreviewPane.svelte';
  import UpdateBanner from '$features/updates/UpdateBanner.svelte';
  import { LocalAi } from '$features/ai/local-ai.svelte';
  import { UpdateStatus } from '$features/updates/update-status.svelte';
  import {
    copyClip,
    copyText,
    deleteClip,
    assist,
    getAiStatus,
    getClip,
    getSettings,
    getUpdate,
    checkForUpdate,
    installUpdate,
    hidePopup,
    listClips,
    openSettings,
    pasteClip,
    pasteText,
    searchByMeaning,
    setAiEnabled,
    deleteAiFiles,
    setClipPinned,
    updateSettings,
  } from '$lib/ipc/commands';
  import {
    onAiStatusChanged,
    onHistoryChanged,
    onPopupShown,
    onSettingsChanged,
    onUpdateAvailable,
  } from '$lib/ipc/events';
  import type { ClipId, PickAction, Settings } from '$lib/ipc/types';
  import { hasPrimaryModifier, primaryModifierLabel } from '$lib/platform';
  import { applyTheme, followSystemTheme } from '$lib/theme';
  import Button from '$lib/ui/Button.svelte';
  import Notice from '$lib/ui/Notice.svelte';
  import Scene from '$lib/ui/Scene.svelte';

  const LIST_ID = 'clip-list';

  const browser = new HistoryBrowser({
    listClips,
    getClip,
    copyClip,
    pasteClip,
    copyText,
    pasteText,
    searchByMeaning,
    setClipPinned,
    deleteClip,
  });
  const ai = new LocalAi({
    getAiStatus,
    setAiEnabled,
    deleteAiFiles,
    onAiStatusChanged,
  });

  const updates = new UpdateStatus({ getUpdate, checkForUpdate, installUpdate, onUpdateAvailable });

  /** The compose panel, open over the preview of the clip it started from. */
  interface Compose {
    clipId: ClipId;
    text: string;
  }

  let settings = $state<Settings | null>(null);
  /** Whether this system lets Magpie paste into other applications. */
  let canPaste = $state(true);
  let now = $state(Date.now());
  let searchInput = $state<HTMLInputElement>();
  let compose = $state<Compose | null>(null);
  /** The secret the user asked to see. */
  let revealedId = $state<ClipId | null>(null);

  const narrowed = $derived(browser.search.trim() !== '' || browser.filter !== 'all');
  /** What Enter does: the chosen action, or copy where pasting is impossible. */
  const primaryAction = $derived<PickAction>(canPaste ? (settings?.pickAction ?? 'paste') : 'copy');
  /** What Ctrl+Enter does, when there is a second action at all. */
  const alternateAction = $derived<PickAction | null>(
    canPaste ? (primaryAction === 'paste' ? 'copy' : 'paste') : null,
  );

  /** The compose panel and a shown secret belong to one clip. */
  const composing = $derived(compose?.clipId === browser.selectedId ? compose : null);

  // Search by meaning coming or going changes what a search finds.
  $effect(() => {
    const ready = ai.ready('meaning');
    untrack(() => {
      if (browser.meaningReady !== ready) {
        browser.meaningReady = ready;
        if (browser.search.trim() !== '') {
          void browser.reload();
        }
      }
    });
  });

  // Choosing another clip closes the panel and hides the secret again.
  $effect(() => {
    const selected = browser.selectedId;
    if (compose && compose.clipId !== selected) {
      compose = null;
    }
    if (revealedId !== null && revealedId !== selected) {
      revealedId = null;
    }
  });
  const conversions = $derived<ConvertAction[]>(
    browser.detail ? clipActions(browser.detail).filter((action) => action.kind === 'convert') : [],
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

  function startComposing(text: string): void {
    if (browser.selectedId !== null) {
      compose = { clipId: browser.selectedId, text };
    }
  }

  /** Ctrl+E edits the selected text; a secret only once it is shown. */
  function editSelected(): void {
    // The preview may still be the previous clip's, just after moving.
    const clip = browser.detail?.id === browser.selectedId ? browser.detail : null;
    const visible = clip?.sensitive === null || clip?.id === revealedId;
    if (clip?.text != null && !clip.textTruncated && visible) {
      startComposing(clip.text);
    }
  }

  function pickComposed(text: string, alternate: boolean): void {
    const action = alternate ? (alternateAction ?? primaryAction) : primaryAction;
    compose = null;
    void browser.pickText(action, text);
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
      case 'edit':
        editSelected();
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
    // Enter on a focused button presses it rather than picking the clip.
    if (event.target instanceof HTMLButtonElement && event.key === 'Enter') {
      return;
    }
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
        compose = null;
        revealedId = null;
        searchInput?.focus();
        void browser.reset();
      }),
      onSettingsChanged(useSettings),
      updates.watch(),
      ai.watch(),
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
  <header class="masthead" data-theme="light">
    <div class="title">
      <h1>Magpie</h1>
      <p>Everything you copy, close at hand.</p>
    </div>
    <PerchedMagpie />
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
    <Notice tone="butter">
      Capturing is paused. New copies are not being saved.
      {#snippet action()}
        <Button
          variant="primary"
          size="small"
          onclick={() => {
            void resumeCapturing();
          }}
        >
          Resume
        </Button>
      {/snippet}
    </Notice>
  {/if}

  <UpdateBanner status={updates} />

  <div class="panels">
    <section class="panel history" aria-label="History">
      <SearchField
        bind:input={searchInput}
        value={browser.search}
        listId={LIST_ID}
        activeOptionId={browser.selectedId === null ? null : optionId(browser.selectedId)}
        busy={browser.searchingFurther && browser.clips.length > 0}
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
        <EmptyState
          reason={browser.searchingFurther ? 'searching' : narrowed ? 'search' : 'history'}
        />
      {:else}
        <ClipList
          id={LIST_ID}
          clips={browser.clips}
          loading={!browser.loaded}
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
      {#if composing && browser.detail}
        <ComposePanel
          text={composing.text}
          {conversions}
          {primaryAction}
          {alternateAction}
          onassist={ai.ready('assistant') ? assist : null}
          onsubmit={pickComposed}
          onclose={() => {
            compose = null;
          }}
        />
      {:else if browser.detail}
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
          oncompose={startComposing}
          revealed={browser.detail.id === revealedId}
          onreveal={() => {
            revealedId = browser.selectedId;
          }}
        />
      {:else}
        <div class="no-preview">
          {#if browser.loaded}
            <Scene image={treasure} tone="butter" />
            <p>Pick a clip to see it here.</p>
          {/if}
        </div>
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
    position: relative;
    isolation: isolate;
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    height: 100vh;
    padding: 0 var(--space-5) var(--space-3);
    overflow: hidden;
  }

  /* The sky behind the magpie; the cards rise out of it. */
  .popup::before {
    content: '';
    position: absolute;
    z-index: -1;
    inset: 0 0 auto;
    height: var(--size-sky);
    background: var(--color-sky-band);
    border-radius: 0 0 var(--radius-2xl) var(--radius-2xl);
  }

  /* As tall as the bird, whose feet touch the card below. */
  .masthead {
    display: flex;
    flex: none;
    align-items: center;
    gap: var(--space-6);
    height: var(--size-masthead);
    margin-bottom: calc(-1 * var(--space-3));
  }

  .masthead > :global(.perched) {
    align-self: flex-end;
    margin-right: auto;
    /* The feet stand a little inside the picture's edge. */
    margin-bottom: calc(-1 * var(--space-1));
  }

  .title {
    color: var(--color-on-lilac);
  }

  h1 {
    color: var(--color-plumage);
    font-size: var(--text-3xl);
  }

  .title p {
    font-weight: var(--weight-semibold);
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
    border-radius: var(--radius-xl);
    background: var(--color-surface);
    box-shadow: var(--shadow-card);
  }

  .history {
    gap: var(--space-3);
    padding: var(--space-4) var(--space-4) 0;
  }

  .no-preview {
    display: grid;
    justify-items: center;
    gap: var(--space-4);
    margin: auto;
    color: var(--color-text-muted);
    font-weight: var(--weight-semibold);
  }

  .error {
    color: var(--color-danger);
    font-size: var(--text-sm);
    font-weight: var(--weight-semibold);
    text-align: center;
  }
</style>
