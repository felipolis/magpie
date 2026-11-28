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
  import { kindPresentation } from '$features/history/clip-kind';
  import { pickActionPresentation } from '$features/history/pick-action';

  import FilesPreview from './FilesPreview.svelte';
  import ImagePreview from './ImagePreview.svelte';
  import LinkPreview from './LinkPreview.svelte';
  import TextPreview from './TextPreview.svelte';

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
  }

  let { clip, now, primaryAction, alternateAction, onpick, ontogglepin, ondelete }: Props =
    $props();

  const kind = $derived(kindPresentation(clip.kind));
  const primary = $derived(pickActionPresentation(primaryAction));
  const alternate = $derived(alternateAction ? pickActionPresentation(alternateAction) : null);
  const timesCopied = $derived(
    clip.copyCount === 1 ? 'Copied once' : `Copied ${String(clip.copyCount)} times`,
  );
</script>

<div class="preview">
  <header>
    <h2>Preview</h2>
    <span class="kind" data-kind={clip.kind}>
      <kind.icon aria-hidden="true" />
      {kind.label}
    </span>
    <div class="actions">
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
      {#if clip.hasFormatting}
        <IconButton
          label="{primary.label} as plain text (Shift ↵)"
          onclick={() => {
            onpick(false, true);
          }}
        >
          <RemoveFormatting />
        </IconButton>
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
    </div>
  </header>

  <p class="meta">
    {#if clip.source}
      {#if clip.source.hasIcon}
        <img class="source-icon" src={sourceIconUrl(clip.source.id)} alt="" />
      {/if}
      <span>{clip.source.name}</span>
      <span aria-hidden="true">·</span>
    {/if}
    <time datetime={new Date(clip.copiedAt).toISOString()} title={formatDateTime(clip.copiedAt)}>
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

  <!-- Keyed by clip, so each newly selected clip plays the appear animation. -->
  {#key clip.id}
    <div class="body">
      {#if clip.kind === 'image'}
        <ImagePreview id={clip.id} />
      {:else if clip.kind === 'files'}
        <FilesPreview files={clip.files} />
      {:else if clip.kind === 'link'}
        <LinkPreview url={clip.text ?? ''} />
      {:else}
        <TextPreview text={clip.text ?? ''} truncated={clip.textTruncated} html={clip.html} />
      {/if}
    </div>
  {/key}
</div>

<style>
  .preview {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--space-3);
    min-height: 0;
    padding: var(--space-4) var(--space-5) var(--space-5);
  }

  /* The actions move under the title rather than overflow a narrow pane. */
  header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  h2 {
    margin: 0 var(--space-1) 0 0;
    font-size: var(--text-lg);
    font-weight: var(--weight-bold);
  }

  .kind {
    --icon-size: var(--size-icon-sm);
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    padding: var(--space-0-5) var(--space-2);
    border-radius: var(--radius-full);
    background: var(--kind-soft);
    color: var(--kind-color);
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
  }

  .actions {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin-left: auto;
  }

  .meta {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-1-5);
    margin: 0;
    padding-bottom: var(--space-3);
    border-bottom: var(--border-width) solid var(--color-border);
    color: var(--color-text-subtle);
    font-size: var(--text-sm);
  }

  .source-icon {
    width: var(--size-source-icon);
    height: var(--size-source-icon);
  }

  .body {
    flex: 1;
    min-height: 0;
    animation: appear var(--duration-normal) var(--ease-standard);
  }

  @keyframes appear {
    from {
      opacity: 0;
      translate: 0 var(--motion-rise);
    }
  }
</style>
