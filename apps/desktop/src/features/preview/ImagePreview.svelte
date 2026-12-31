<script lang="ts">
  import { clipImageUrl } from '$lib/ipc/assets';
  import type { ClipId } from '$lib/ipc/types';

  let { id }: { id: ClipId } = $props();

  let settled = $state(false);

  function settle(): void {
    settled = true;
  }
</script>

<div class="image-preview" class:settled aria-busy={!settled}>
  <img src={clipImageUrl(id)} alt="Copied" decoding="async" onload={settle} onerror={settle} />
  {#if !settled}
    <span class="skeleton placeholder"></span>
  {/if}
</div>

<style>
  .image-preview {
    position: relative;
    flex: 1;
    min-height: 0;
    overflow: hidden;
    border-radius: var(--radius-lg);
  }

  /* A checkerboard reveals transparent areas, like image editors do. */
  .settled {
    background:
      repeating-conic-gradient(var(--color-checker) 0% 25%, transparent 0% 50%) 50% / var(--space-4)
        var(--space-4),
      var(--color-surface-sunken);
  }

  .placeholder {
    position: absolute;
    inset: 0;
  }

  /* Filling the box and letting the image fit inside keeps any picture,
     however tall, within the preview. */
  img {
    display: block;
    width: 100%;
    height: 100%;
    padding: var(--space-3);
    object-fit: contain;
  }
</style>
