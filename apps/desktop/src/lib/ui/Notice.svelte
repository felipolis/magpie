<!-- A strip of candy color with news and, usually, what to do about it. -->
<script lang="ts">
  import type { Snippet } from 'svelte';

  import type { Tone } from './tone';

  interface Props {
    tone: Tone;
    children: Snippet;
    action: Snippet;
  }

  let { tone, children, action }: Props = $props();
</script>

<div
  class="notice"
  role="status"
  data-theme="light"
  style:--tile="var(--color-{tone})"
  style:--ink="var(--color-on-{tone})"
>
  <span>{@render children()}</span>
  {@render action()}
</div>

<style>
  .notice {
    display: flex;
    flex: none;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    padding: var(--space-1-5) var(--space-1-5) var(--space-1-5) var(--space-4);
    border-radius: var(--radius-lg);
    background: var(--tile);
    color: var(--ink);
    font-weight: var(--weight-bold);
    animation: appear var(--duration-normal) var(--ease-standard);
  }
</style>
