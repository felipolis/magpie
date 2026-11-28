<script lang="ts">
  import { clipThumbnailUrl } from '$lib/ipc/assets';
  import type { ClipSummary } from '$lib/ipc/types';

  import { kindPresentation } from './clip-kind';

  let { clip }: { clip: ClipSummary } = $props();

  const kind = $derived(kindPresentation(clip.kind));
</script>

<span class="visual" class:image={clip.kind === 'image'}>
  {#if clip.kind === 'image'}
    <img src={clipThumbnailUrl(clip.id)} alt="" loading="lazy" decoding="async" />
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
    background: var(--color-surface-sunken);
    color: var(--color-text-muted);
  }

  .image {
    background: var(--color-checker);
  }

  img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
</style>
