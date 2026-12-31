<script lang="ts">
  import Pin from '@lucide/svelte/icons/pin';
  import X from '@lucide/svelte/icons/x';

  import { formatDateTime, formatRelativeTime } from '$lib/format/relative-time';
  import { sourceIconUrl } from '$lib/ipc/assets';
  import type { ClipSummary, PickAction } from '$lib/ipc/types';
  import IconButton from '$lib/ui/IconButton.svelte';

  import { clipLabel, clipTitle } from './clip-kind';
  import ClipVisual from './ClipVisual.svelte';
  import { pickActionPresentation } from './pick-action';

  interface Props {
    clip: ClipSummary;
    id: string;
    selected: boolean;
    now: number;
    primaryAction: PickAction;
    onselect: () => void;
    onpick: () => void;
    ondelete: () => void;
  }

  let { clip, id, selected, now, primaryAction, onselect, onpick, ondelete }: Props = $props();

  const kind = $derived(clipLabel(clip));
  const pick = $derived(pickActionPresentation(primaryAction));
</script>

<div
  {id}
  class="row"
  class:selected
  role="option"
  tabindex="-1"
  aria-selected={selected}
  onclick={onselect}
  ondblclick={onpick}
  onkeydown={(event) => {
    if (event.key === 'Enter') {
      onpick();
    }
  }}
>
  <ClipVisual {clip} />
  <div class="text">
    <span class="title">{clipTitle(clip)}</span>
    <span class="meta">
      <span>{kind.label}</span>
      <span aria-hidden="true">·</span>
      <time datetime={new Date(clip.copiedAt).toISOString()} title={formatDateTime(clip.copiedAt)}>
        {formatRelativeTime(clip.copiedAt, now)}
      </time>
      {#if clip.source}
        <span aria-hidden="true">·</span>
        {#if clip.source.hasIcon}
          <img class="source-icon" src={sourceIconUrl(clip.source.id)} alt="" />
        {/if}
        <span class="source">{clip.source.name}</span>
      {/if}
    </span>
  </div>
  {#if clip.pinned}
    <span class="pin" title="Pinned"><Pin aria-label="Pinned" /></span>
  {/if}
  <!-- Quick actions; the keyboard reaches the same ones from the list. -->
  <div class="actions">
    <IconButton
      label={pick.label}
      size="small"
      tabindex={-1}
      onclick={(event: MouseEvent) => {
        event.stopPropagation();
        onpick();
      }}
    >
      <pick.icon />
    </IconButton>
    <IconButton
      label="Delete"
      size="small"
      tone="danger"
      tabindex={-1}
      onclick={(event: MouseEvent) => {
        event.stopPropagation();
        ondelete();
      }}
    >
      <X />
    </IconButton>
  </div>
</div>

<style>
  .row {
    position: relative;
    display: flex;
    flex: none;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2-5);
    border-radius: var(--radius-lg);
    outline: none;
    transition: background-color var(--duration-fast) var(--ease-standard);
  }

  .row:hover {
    background: var(--color-surface-sunken);
  }

  .selected,
  .selected:hover {
    background: var(--color-accent-soft);
  }

  /* A thick ring, inside the row so the list never clips it. */
  .row::after {
    content: '';
    position: absolute;
    inset: 0;
    border: var(--focus-ring-width) solid var(--color-accent);
    border-radius: inherit;
    opacity: 0;
    pointer-events: none;
    transition: opacity var(--duration-fast) var(--ease-standard);
  }

  .selected::after {
    opacity: 1;
  }

  .text {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--space-0-5);
    min-width: 0;
  }

  .title,
  .meta {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .title {
    font-size: var(--text-md);
    font-weight: var(--weight-bold);
  }

  .meta {
    display: flex;
    align-items: center;
    gap: var(--space-1-5);
    color: var(--color-text-subtle);
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
  }

  .selected .meta {
    color: var(--color-text-muted);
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
    --icon-size: var(--size-icon-xs);

    display: inline-grid;
    flex: none;
    place-items: center;
    width: var(--size-icon-lg);
    height: var(--size-icon-lg);
    border-radius: var(--radius-full);
    background: var(--color-rose);
    color: var(--color-on-rose);
  }

  /* Quick actions show on the row under the pointer and on the selected one. */
  .actions {
    display: none;
    flex: none;
  }

  .row:hover .actions,
  .selected .actions {
    display: flex;
  }
</style>
