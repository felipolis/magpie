<script lang="ts">
  import emptyHistory from '$brand/illustrations/empty-history.png';
  import noResults from '$brand/illustrations/no-results.png';

  /** `history` when nothing was copied yet; `search` when nothing matches. */
  let { reason }: { reason: 'history' | 'search' } = $props();

  const CONTENT = {
    history: {
      image: emptyHistory,
      headline: 'Nothing copied yet',
      message: 'Copy some text, a link, an image or a file, and Magpie keeps it here.',
    },
    search: {
      image: noResults,
      headline: 'Nothing matches',
      message: 'Try other words, or another filter.',
    },
  } as const;

  const content = $derived(CONTENT[reason]);
</script>

<div class="empty" role="status">
  <img src={content.image} alt="" draggable="false" />
  <p class="headline">{content.headline}</p>
  <p class="message">{content.message}</p>
</div>

<style>
  .empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--space-1);
    height: 100%;
    padding: var(--space-6);
    text-align: center;
    animation: appear var(--duration-normal) var(--ease-standard);
  }

  @keyframes appear {
    from {
      opacity: 0;
      translate: 0 var(--motion-rise);
    }
  }

  img {
    width: var(--size-illustration);
    height: var(--size-illustration);
    margin-bottom: var(--space-2);
    padding: var(--space-3);
    /* The gradient fades out in a circle by itself; clipping the image to one
       would cut off a bird that reaches into a corner. */
    background: radial-gradient(closest-side, var(--color-illustration-halo), transparent);
    object-fit: contain;
  }

  p {
    margin: 0;
  }

  .headline {
    font-size: var(--text-lg);
    font-weight: var(--weight-semibold);
  }

  .message {
    max-width: var(--size-empty-message);
    color: var(--color-text-muted);
  }
</style>
