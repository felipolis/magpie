<script lang="ts">
  import { evaluate, formatResult } from '../convert/math';

  let { text }: { text: string } = $props();

  const result = $derived(evaluate(text));
</script>

<div class="math">
  <p class="expression">{text.trim()}</p>
  {#if result === null}
    <p class="invalid">This is not a calculation Magpie can work out.</p>
  {:else}
    <p class="result"><span aria-hidden="true">=</span> {formatResult(result, text)}</p>
  {/if}
</div>

<style>
  .math {
    display: grid;
    gap: var(--space-2);
    user-select: text;
  }

  p {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .expression {
    color: var(--color-text-muted);
    font-family: var(--font-mono);
    font-size: var(--text-lg);
  }

  .result {
    font-family: var(--font-display);
    font-size: var(--text-3xl);
    line-height: var(--leading-display);
  }

  .invalid {
    color: var(--color-text-subtle);
  }
</style>
