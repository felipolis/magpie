<script lang="ts">
  import type { ClipId, ClipSummary, PickAction } from '$lib/ipc/types';

  import ClipRow from './ClipRow.svelte';
  import ClipListSkeleton from './ClipListSkeleton.svelte';

  interface Props {
    id: string;
    clips: ClipSummary[];
    /** Whether the first clips are still being read. */
    loading: boolean;
    selectedId: ClipId | null;
    now: number;
    primaryAction: PickAction;
    optionId: (id: ClipId) => string;
    onselect: (id: ClipId) => void;
    onpick: (id: ClipId) => void;
    ondelete: (id: ClipId) => void;
    onendreached: () => void;
  }

  let {
    id,
    clips,
    loading,
    selectedId,
    now,
    primaryAction,
    optionId,
    onselect,
    onpick,
    ondelete,
    onendreached,
  }: Props = $props();

  /** How close to the bottom, in rows, the next page starts loading. */
  const PRELOAD_ROWS = 5;
  /** Enough placeholders to fill the list while it loads. */
  const PLACEHOLDERS = 6;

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

<div
  {id}
  class="list"
  role="listbox"
  aria-label="Clipboard history"
  aria-busy={loading}
  bind:this={list}
  onscroll={handleScroll}
>
  {#each clips as clip (clip.id)}
    <ClipRow
      {clip}
      {now}
      {primaryAction}
      id={optionId(clip.id)}
      selected={clip.id === selectedId}
      onselect={() => {
        onselect(clip.id);
      }}
      onpick={() => {
        onpick(clip.id);
      }}
      ondelete={() => {
        ondelete(clip.id);
      }}
    />
  {/each}
  {#if loading}
    <ClipListSkeleton rows={PLACEHOLDERS} />
  {/if}
</div>

<style>
  .list {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--space-1);
    min-height: 0;
    /* The rows reach the panel's edge, where the scrollbar sits. */
    margin-inline: calc(-1 * var(--space-2));
    padding: 0 var(--space-2) var(--space-3);
    overflow-y: auto;
  }
</style>
