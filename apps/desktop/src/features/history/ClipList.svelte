<script lang="ts">
  import type { ClipId, ClipSummary } from '$lib/ipc/types';

  import ClipRow from './ClipRow.svelte';

  interface Props {
    id: string;
    clips: ClipSummary[];
    selectedId: ClipId | null;
    now: number;
    optionId: (id: ClipId) => string;
    onselect: (id: ClipId) => void;
    oncopy: (id: ClipId) => void;
    onendreached: () => void;
  }

  let { id, clips, selectedId, now, optionId, onselect, oncopy, onendreached }: Props = $props();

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

<style>
  .list {
    display: flex;
    flex-direction: column;
    gap: var(--space-0-5);
    height: 100%;
    padding: var(--space-2);
    overflow-y: auto;
  }
</style>
