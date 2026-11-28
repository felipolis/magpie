<script lang="ts">
  import Pin from '@lucide/svelte/icons/pin';

  import { formatDateTime, formatRelativeTime } from '$lib/format/relative-time';
  import { sourceIconUrl } from '$lib/ipc/assets';
  import type { ClipSummary } from '$lib/ipc/types';

  import { clipTitle } from './clip-kind';
  import ClipVisual from './ClipVisual.svelte';

  interface Props {
    clip: ClipSummary;
    id: string;
    selected: boolean;
    now: number;
    onselect: () => void;
    oncopy: () => void;
  }

  let { clip, id, selected, now, onselect, oncopy }: Props = $props();
</script>

<div
  {id}
  class="row"
  class:selected
  role="option"
  tabindex="-1"
  aria-selected={selected}
  onclick={onselect}
  ondblclick={oncopy}
  onkeydown={(event) => {
    if (event.key === 'Enter') {
      oncopy();
    }
  }}
>
  <ClipVisual {clip} />
  <div class="text">
    <span class="title">{clipTitle(clip)}</span>
    <span class="meta">
      {#if clip.source}
        {#if clip.source.hasIcon}
          <img class="source-icon" src={sourceIconUrl(clip.source.id)} alt="" />
        {/if}
        <span class="source">{clip.source.name}</span>
        <span aria-hidden="true">·</span>
      {/if}
      <time datetime={new Date(clip.copiedAt).toISOString()} title={formatDateTime(clip.copiedAt)}>
        {formatRelativeTime(clip.copiedAt, now)}
      </time>
    </span>
  </div>
  {#if clip.pinned}
    <span class="pin" title="Pinned"><Pin aria-label="Pinned" /></span>
  {/if}
</div>

<style>
  .row {
    position: relative;
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2);
    border-radius: var(--radius-md);
    outline: none;
    transition: background-color var(--duration-fast) var(--ease-standard);
  }

  .row:hover {
    background: var(--color-hover);
  }

  .selected,
  .selected:hover {
    background: var(--color-accent-soft);
  }

  /* The selected clip is marked with the sheen of the magpie's wing. */
  .row::before {
    content: '';
    position: absolute;
    inset-block: var(--space-3);
    left: 0;
    width: var(--size-selection-bar);
    border-radius: var(--radius-full);
    background: var(--gradient-sheen);
    opacity: 0;
    transition: opacity var(--duration-fast) var(--ease-standard);
  }

  .selected::before {
    opacity: 1;
  }

  .selected .title {
    font-weight: var(--weight-medium);
  }

  .text {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-width: 0;
    gap: var(--space-0-5);
  }

  .title,
  .meta {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .title {
    line-height: var(--leading-tight);
  }

  .meta {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    color: var(--color-text-subtle);
    font-size: var(--text-sm);
    line-height: var(--leading-tight);
  }

  .source {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .source-icon {
    flex: none;
    width: var(--size-source-icon);
    height: var(--size-source-icon);
  }

  time {
    flex: none;
  }

  .pin {
    --icon-size: var(--size-icon-sm);
    display: inline-flex;
    color: var(--color-accent);
  }
</style>
