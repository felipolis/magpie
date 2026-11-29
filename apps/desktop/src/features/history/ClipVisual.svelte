<script lang="ts">
  import { clipThumbnailUrl } from '$lib/ipc/assets';
  import type { ClipSummary } from '$lib/ipc/types';

  import { clipLabel } from './clip-kind';

  let { clip }: { clip: ClipSummary } = $props();

  const kind = $derived(clipLabel(clip));
  /** A copied colour shows itself; its summary is the colour's text. */
  const swatch = $derived(clip.contentType === 'color' && !clip.sensitive ? clip.summary : null);
</script>

<span class="visual" class:image={clip.kind === 'image'} data-kind={kind.tint}>
  {#if clip.kind === 'image'}
    <img src={clipThumbnailUrl(clip.id)} alt="" loading="lazy" decoding="async" />
  {:else if swatch}
    <span class="swatch" style:background={swatch}></span>
  {:else}
    <kind.icon aria-hidden="true" />
  {/if}
</span>

<style>
  .visual {
    --icon-size: var(--size-icon);
    display: grid;
    flex: none;
    place-items: center;
    width: var(--size-clip-visual);
    height: var(--size-clip-visual);
    overflow: hidden;
    border-radius: var(--radius-md);
    background: var(--kind-soft);
    color: var(--kind-color);
  }

  .image {
    background: var(--color-checker);
    box-shadow: inset 0 0 0 var(--border-width) var(--color-border);
  }

  img,
  .swatch {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
</style>
