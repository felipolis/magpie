<script lang="ts">
  import type { Snippet } from 'svelte';

  let { children }: { children: Snippet } = $props();
</script>

<kbd>{@render children()}</kbd>

<style>
  kbd {
    display: inline-block;
    min-width: var(--size-icon-lg);
    padding: 0 var(--space-1);
    border: var(--border-width) solid var(--color-border-strong);
    border-bottom-width: var(--focus-ring-width);
    border-radius: var(--radius-sm);
    background: var(--color-surface);
    color: var(--color-text-muted);
    font-family: var(--font-ui);
    font-size: var(--text-xs);
    line-height: var(--leading-normal);
    text-align: center;
  }
</style>
