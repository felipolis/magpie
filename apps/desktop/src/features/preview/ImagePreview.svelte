<script lang="ts">
  import { clipImageUrl } from '$lib/ipc/assets';
  import type { ClipId } from '$lib/ipc/types';

  let { id }: { id: ClipId } = $props();
</script>

<div class="image-preview">
  <img src={clipImageUrl(id)} alt="Copied" decoding="async" />
</div>

<style>
  .image-preview {
    height: 100%;
    overflow: hidden;
    border-radius: var(--radius-md);
    /* A checkerboard reveals transparent areas, like image editors do. */
    background:
      repeating-conic-gradient(var(--color-checker) 0% 25%, transparent 0% 50%) 50% / var(--space-4)
        var(--space-4),
      var(--color-surface-sunken);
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
