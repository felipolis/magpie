<!-- A white card of setting rows, with a line between each two. -->
<script lang="ts">
  import type { Snippet } from 'svelte';

  let { children }: { children: Snippet } = $props();
</script>

<div class="card">
  {@render children()}
</div>

<style>
  .card {
    border-radius: var(--radius-xl);
    background: var(--color-surface);
    box-shadow: var(--shadow-card);
  }

  .card > :global(* + *) {
    border-top: var(--border-width) solid var(--color-canvas);
  }
</style>
