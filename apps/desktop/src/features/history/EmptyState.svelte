<script lang="ts">
  import emptyNest from '$brand/scenes/empty-nest.webp';
  import searching from '$brand/scenes/searching.webp';
  import Scene from '$lib/ui/Scene.svelte';

  /**
   * `history` when nothing was copied yet; `search` when nothing matches;
   * `searching` while nothing matches word for word but a search by meaning
   * is still going on.
   */
  let { reason }: { reason: 'history' | 'search' | 'searching' } = $props();

  const CONTENT = {
    history: {
      image: emptyNest,
      tone: 'sky',
      headline: 'An empty nest',
      message: 'Copy some text, a link, an image or a file, and Magpie keeps it here.',
    },
    search: {
      image: searching,
      tone: 'peach',
      headline: 'Nothing matches',
      message: 'Try other words, or another filter.',
    },
    searching: {
      image: searching,
      tone: 'lilac',
      headline: 'Looking closer…',
      message: 'Searching for clips by what they mean.',
    },
  } as const;

  const content = $derived(CONTENT[reason]);
</script>

<div class="empty" role="status">
  <Scene image={content.image} tone={content.tone} lively={reason === 'searching'} />
  <h2>{content.headline}</h2>
  <p>{content.message}</p>
</div>

<style>
  .empty {
    display: flex;
    flex: 1;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--space-1-5);
    padding: 0 var(--space-6) var(--space-6);
    text-align: center;
    animation: appear var(--duration-normal) var(--ease-standard);
  }

  h2 {
    margin-top: var(--space-4);
    font-size: var(--text-xl);
  }

  p {
    max-width: var(--size-empty-message);
    color: var(--color-text-muted);
  }
</style>
