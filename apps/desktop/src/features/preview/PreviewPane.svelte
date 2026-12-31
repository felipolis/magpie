<script lang="ts">
  import Pin from '@lucide/svelte/icons/pin';
  import PinOff from '@lucide/svelte/icons/pin-off';
  import RemoveFormatting from '@lucide/svelte/icons/remove-formatting';
  import Trash from '@lucide/svelte/icons/trash-2';

  import { formatBytes } from '$lib/format/bytes';
  import { formatDateTime, formatRelativeTime } from '$lib/format/relative-time';
  import { sourceIconUrl } from '$lib/ipc/assets';
  import type { ClipDetail, PickAction } from '$lib/ipc/types';
  import { primaryModifierLabel } from '$lib/platform';
  import Button from '$lib/ui/Button.svelte';
  import IconButton from '$lib/ui/IconButton.svelte';
  import { clipLabel } from '$features/history/clip-kind';
  import { pickActionPresentation } from '$features/history/pick-action';

  import ClipBody from './ClipBody.svelte';

  interface Props {
    clip: ClipDetail;
    now: number;
    /** What Enter does. */
    primaryAction: PickAction;
    /** What Ctrl+Enter does, if pasting is possible at all. */
    alternateAction: PickAction | null;
    onpick: (alternate: boolean, plainText: boolean) => void;
    ontogglepin: () => void;
    ondelete: () => void;
    /** Opens the compose panel with a text to edit before pasting. */
    oncompose: (text: string) => void;
    /** Whether the user asked to see this clip, if it is a secret. */
    revealed: boolean;
    onreveal: () => void;
  }

  let {
    clip,
    now,
    primaryAction,
    alternateAction,
    onpick,
    ontogglepin,
    ondelete,
    oncompose,
    revealed,
    onreveal,
  }: Props = $props();

  const kind = $derived(clipLabel(clip));
  const primary = $derived(pickActionPresentation(primaryAction));
  const alternate = $derived(alternateAction ? pickActionPresentation(alternateAction) : null);
  const timesCopied = $derived(
    clip.copyCount === 1 ? 'Copied once' : `Copied ${String(clip.copyCount)} times`,
  );
</script>

<div class="preview">
  <!-- The header wears the clip's colors, which stay bright at night too. -->
  <header data-kind={kind.tint} data-theme="light">
    <span class="badge"><kind.icon aria-hidden="true" /></span>
    <div class="summary">
      <h2>{kind.label}</h2>
      <p class="meta">
        {#if clip.source}
          {#if clip.source.hasIcon}
            <img class="source-icon" src={sourceIconUrl(clip.source.id)} alt="" />
          {/if}
          <span>{clip.source.name}</span>
          <span aria-hidden="true">·</span>
        {/if}
        <time
          datetime={new Date(clip.copiedAt).toISOString()}
          title={formatDateTime(clip.copiedAt)}
        >
          {formatRelativeTime(clip.copiedAt, now)}
        </time>
        <span aria-hidden="true">·</span>
        <span>{timesCopied}</span>
        <span aria-hidden="true">·</span>
        <span>{formatBytes(clip.sizeBytes)}</span>
        {#if clip.image}
          <span aria-hidden="true">·</span>
          <span>{clip.image.width} × {clip.image.height}</span>
        {:else if clip.kind === 'files'}
          <span aria-hidden="true">·</span>
          <span>{clip.fileCount === 1 ? '1 file' : `${String(clip.fileCount)} files`}</span>
        {/if}
      </p>
    </div>
    <div class="tools">
      <IconButton
        label={clip.pinned
          ? `Unpin (${primaryModifierLabel} P)`
          : `Pin, so it is never removed (${primaryModifierLabel} P)`}
        active={clip.pinned}
        onclick={ontogglepin}
      >
        {#if clip.pinned}<PinOff />{:else}<Pin />{/if}
      </IconButton>
      <IconButton label="Delete ({primaryModifierLabel} ⌫)" tone="danger" onclick={ondelete}>
        <Trash />
      </IconButton>
    </div>
  </header>

  <!-- Keyed by clip, so each newly selected clip plays the appear animation. -->
  {#key clip.id}
    <div class="body">
      <ClipBody {clip} {now} {oncompose} {revealed} {onreveal} />
    </div>
  {/key}

  <footer>
    {#if clip.hasFormatting}
      <Button
        variant="ghost"
        title="{primary.label} as plain text (Shift ↵)"
        onclick={() => {
          onpick(false, true);
        }}
      >
        <RemoveFormatting aria-hidden="true" />
        Plain text
      </Button>
    {/if}
    {#if alternate}
      <Button
        title="{alternate.label} ({primaryModifierLabel} ↵)"
        onclick={() => {
          onpick(true, false);
        }}
      >
        <alternate.icon aria-hidden="true" />
        {alternate.label}
      </Button>
    {/if}
    <Button
      variant="primary"
      title="{primary.label} (↵)"
      onclick={() => {
        onpick(false, false);
      }}
    >
      <primary.icon aria-hidden="true" />
      {primary.label}
    </Button>
  </footer>
</div>

<style>
  .preview {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-height: 0;
  }

  header {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-3) var(--space-4);
    border-radius: var(--radius-xl) var(--radius-xl) 0 0;
    background: var(--kind-tile);
    color: var(--kind-ink);
    transition: background-color var(--duration-normal) var(--ease-standard);
  }

  .badge {
    --icon-size: var(--size-icon-md);

    display: grid;
    flex: none;
    place-items: center;
    width: var(--size-control);
    height: var(--size-control);
    border-radius: var(--radius-md);
    background: var(--color-surface);
  }

  .summary {
    flex: 1;
    min-width: 0;
  }

  h2 {
    font-size: var(--text-lg);
  }

  .meta {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 0 var(--space-1-5);
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
  }

  .source-icon {
    width: var(--size-source-icon);
    height: var(--size-source-icon);
  }

  .tools {
    display: flex;
    gap: var(--space-1);
  }

  .body {
    flex: 1;
    min-height: 0;
    padding: var(--space-4) var(--space-4) 0;
    animation: appear var(--duration-normal) var(--ease-standard);
  }

  footer {
    display: flex;
    justify-content: flex-end;
    gap: var(--space-2);
    padding: var(--space-4);
  }
</style>
