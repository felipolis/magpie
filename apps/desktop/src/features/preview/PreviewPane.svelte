<script lang="ts">
  import Copy from '@lucide/svelte/icons/copy';
  import Pin from '@lucide/svelte/icons/pin';
  import PinOff from '@lucide/svelte/icons/pin-off';
  import RemoveFormatting from '@lucide/svelte/icons/remove-formatting';
  import Trash from '@lucide/svelte/icons/trash-2';

  import { formatBytes } from '$lib/format/bytes';
  import { formatDateTime, formatRelativeTime } from '$lib/format/relative-time';
  import { sourceIconUrl } from '$lib/ipc/assets';
  import type { ClipDetail } from '$lib/ipc/types';
  import { primaryModifierLabel } from '$lib/platform';
  import Button from '$lib/ui/Button.svelte';
  import IconButton from '$lib/ui/IconButton.svelte';
  import { kindPresentation } from '$features/history/clip-kind';

  import FilesPreview from './FilesPreview.svelte';
  import ImagePreview from './ImagePreview.svelte';
  import LinkPreview from './LinkPreview.svelte';
  import TextPreview from './TextPreview.svelte';

  interface Props {
    clip: ClipDetail;
    now: number;
    oncopy: (plainText: boolean) => void;
    ontogglepin: () => void;
    ondelete: () => void;
  }

  let { clip, now, oncopy, ontogglepin, ondelete }: Props = $props();

  const kind = $derived(kindPresentation(clip.kind));
  const timesCopied = $derived(
    clip.copyCount === 1 ? 'Copied once' : `Copied ${String(clip.copyCount)} times`,
  );
</script>

<section class="preview" aria-label="Preview">
  <header>
    <span class="tags">
      <span class="kind" data-kind={clip.kind}>
        <kind.icon aria-hidden="true" />
        {kind.label}
      </span>
      {#if clip.hasFormatting}<span class="badge">Formatted</span>{/if}
      {#if clip.image}
        <span class="detail">{clip.image.width} × {clip.image.height}</span>
      {:else if clip.kind === 'files'}
        <span class="detail">
          {clip.fileCount === 1 ? '1 file' : `${String(clip.fileCount)} files`}
        </span>
      {/if}
    </span>
    <span class="meta">
      {#if clip.source}
        {#if clip.source.hasIcon}
          <img class="source-icon" src={sourceIconUrl(clip.source.id)} alt="" />
        {/if}
        {clip.source.name}
        <span aria-hidden="true">·</span>
      {/if}
      <time datetime={new Date(clip.copiedAt).toISOString()} title={formatDateTime(clip.copiedAt)}>
        {formatRelativeTime(clip.copiedAt, now)}
      </time>
      <span aria-hidden="true">·</span>
      {timesCopied}
      <span aria-hidden="true">·</span>
      {formatBytes(clip.sizeBytes)}
    </span>
  </header>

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

  <footer>
    <Button
      variant="primary"
      onclick={() => {
        oncopy(false);
      }}
    >
      <Copy aria-hidden="true" />
      Copy
      <span class="hint">↵</span>
    </Button>
    {#if clip.hasFormatting}
      <Button
        onclick={() => {
          oncopy(true);
        }}
        title="Copy as plain text (Shift ↵)"
      >
        <RemoveFormatting aria-hidden="true" />
        Plain text
      </Button>
    {/if}
    <span class="spacer"></span>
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
  </footer>
</section>

<style>
  .preview {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    height: 100%;
    padding: var(--space-4);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-lg);
    background: var(--color-surface);
    box-shadow: var(--shadow-sm);
  }

  header {
    display: flex;
    flex-direction: column;
    gap: var(--space-1-5);
  }

  .tags {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    font-size: var(--text-sm);
  }

  .kind {
    --icon-size: var(--size-icon-sm);
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    padding: var(--space-0-5) var(--space-2);
    border-radius: var(--radius-full);
    font-weight: var(--weight-medium);
    background: var(--kind-soft);
    color: var(--kind-color);
  }

  .badge {
    padding: var(--space-0-5) var(--space-2);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-full);
    color: var(--color-text-muted);
    font-size: var(--text-xs);
  }

  .detail {
    color: var(--color-text-subtle);
  }

  .meta {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-1);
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

  footer {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding-top: var(--space-3);
    border-top: var(--border-width) solid var(--color-border);
  }

  .hint {
    opacity: var(--opacity-disabled);
    font-size: var(--text-sm);
  }

  .spacer {
    flex: 1;
  }
</style>
