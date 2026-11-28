<script lang="ts">
  import Pin from '@lucide/svelte/icons/pin';
  import X from '@lucide/svelte/icons/x';

  import { formatDateTime, formatRelativeTime } from '$lib/format/relative-time';
  import { sourceIconUrl } from '$lib/ipc/assets';
  import type { ClipSummary, PickAction } from '$lib/ipc/types';
  import IconButton from '$lib/ui/IconButton.svelte';

  import { clipTitle, kindPresentation } from './clip-kind';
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

  const kind = $derived(kindPresentation(clip.kind));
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
    padding: var(--space-3) var(--space-2) var(--space-3) var(--space-3);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-lg);
    background: var(--color-surface);
    outline: none;
    transition:
      background-color var(--duration-fast) var(--ease-standard),
      border-color var(--duration-fast) var(--ease-standard),
      box-shadow var(--duration-fast) var(--ease-standard);
  }

  .row:hover {
    border-color: var(--color-border-strong);
    background: var(--color-surface-sunken);
  }

  .selected,
  .selected:hover {
    border-color: var(--color-accent);
    background: var(--color-accent-soft);
    box-shadow: 0 0 0 var(--focus-ring-width) var(--color-accent-soft);
  }

  /* The selected clip is marked with the sheen of the magpie's wing. */
  .row::before {
    content: '';
    position: absolute;
    inset-block: var(--space-3);
    left: calc(-1 * var(--border-width));
    width: var(--size-selection-bar);
    border-radius: var(--radius-full);
    background: var(--gradient-sheen);
    opacity: 0;
    transition: opacity var(--duration-fast) var(--ease-standard);
  }

  .selected::before {
    opacity: 1;
  }

  .text {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--space-1);
    min-width: 0;
  }

  .title,
  .meta {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .title {
    font-weight: var(--weight-semibold);
    line-height: var(--leading-tight);
  }

  .meta {
    display: flex;
    align-items: center;
    gap: var(--space-1-5);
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

  /* Quick actions show on the row under the pointer and on the selected one. */
  .actions {
    display: flex;
    flex: none;
    opacity: 0;
    transition: opacity var(--duration-fast) var(--ease-standard);
  }

  .row:hover .actions,
  .selected .actions {
    opacity: 1;
  }
</style>
