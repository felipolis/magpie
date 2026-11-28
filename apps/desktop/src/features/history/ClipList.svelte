<script lang="ts">
  import type { ClipId, ClipSummary, PickAction } from '$lib/ipc/types';

  import ClipRow from './ClipRow.svelte';

  interface Props {
    id: string;
    clips: ClipSummary[];
    /** Where the clips related by meaning start, if any. */
    relatedFrom: number | null;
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
    relatedFrom,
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
  bind:this={list}
  onscroll={handleScroll}
>
  {#each clips as clip, index (clip.id)}
    {#if index === relatedFrom}
      <p class="related" role="presentation">Related by meaning</p>
    {/if}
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
</div>

<style>
  .list {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--space-2);
    min-height: 0;
    /* Room for the selected row's glow, and space below the last row. */
    margin-inline: calc(-1 * var(--space-1));
    padding: var(--space-1) var(--space-1) var(--space-4);
    overflow-y: auto;
  }

  .related {
    margin: var(--space-2) var(--space-2) 0;
    color: var(--color-text-subtle);
    font-size: var(--text-xs);
    font-weight: var(--weight-semibold);
    text-transform: uppercase;
  }
</style>
