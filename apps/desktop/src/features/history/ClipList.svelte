<script lang="ts">
  import Inbox from '@lucide/svelte/icons/inbox';
  import SearchX from '@lucide/svelte/icons/search-x';

  import type { ClipId, ClipSummary } from '$lib/ipc/types';

  import ClipRow from './ClipRow.svelte';

  interface Props {
    id: string;
    clips: ClipSummary[];
    selectedId: ClipId | null;
    /** Whether a search or filter narrows the list. */
    narrowed: boolean;
    now: number;
    optionId: (id: ClipId) => string;
    onselect: (id: ClipId) => void;
    oncopy: (id: ClipId) => void;
    onendreached: () => void;
  }

  let { id, clips, selectedId, narrowed, now, optionId, onselect, oncopy, onendreached }: Props =
    $props();

  /** How close to the bottom, in rows, the next page starts loading. */
  const PRELOAD_ROWS = 5;

  let list: HTMLDivElement | undefined = $state();

  $effect(() => {
    if (selectedId !== null) {
      document.getElementById(optionId(selectedId))?.scrollIntoView({ block: 'nearest' });
    }
  });

  function handleScroll(): void {
    if (!list || clips.length === 0) {
      return;
    }
    const rowHeight = list.scrollHeight / clips.length;
    const remaining = list.scrollHeight - list.scrollTop - list.clientHeight;
    if (remaining < rowHeight * PRELOAD_ROWS) {
      onendreached();
    }
  }
</script>

{#if clips.length === 0}
  <div class="empty" role="status">
    {#if narrowed}
      <SearchX aria-hidden="true" />
      <p class="headline">Nothing matches</p>
      <p>Try other words, or another filter.</p>
    {:else}
      <Inbox aria-hidden="true" />
      <p class="headline">Nothing copied yet</p>
      <p>Copy some text, a link, an image or a file, and it shows up here.</p>
    {/if}
  </div>
{:else}
  <div
    {id}
    class="list"
    role="listbox"
    aria-label="Clipboard history"
    bind:this={list}
    onscroll={handleScroll}
  >
    {#each clips as clip (clip.id)}
      <ClipRow
        {clip}
        {now}
        id={optionId(clip.id)}
        selected={clip.id === selectedId}
        onselect={() => {
          onselect(clip.id);
        }}
        oncopy={() => {
          oncopy(clip.id);
        }}
      />
    {/each}
  </div>
{/if}

<style>
  .list {
    display: flex;
    flex-direction: column;
    gap: var(--space-0-5);
    height: 100%;
    padding: var(--space-2);
    overflow-y: auto;
  }

  .empty {
    --icon-size: var(--size-icon-lg);
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    height: 100%;
    padding: var(--space-6);
    color: var(--color-text-subtle);
    text-align: center;
  }

  .empty p {
    margin: 0;
    font-size: var(--text-sm);
  }

  .empty .headline {
    margin-top: var(--space-2);
    color: var(--color-text-muted);
    font-size: var(--text-md);
    font-weight: var(--weight-medium);
  }
</style>
