<script lang="ts">
  import { parseColor, toHex, toHsl, toRgb } from '../convert/color';
  import ValueList from './ValueList.svelte';

  let { text }: { text: string } = $props();

  const color = $derived(parseColor(text));
</script>

{#if color}
  <div class="color">
    <span class="swatch" style:--swatch={toRgb(color)}></span>
    <ValueList
      values={[
        { label: 'HEX', value: toHex(color) },
        { label: 'RGB', value: toRgb(color) },
        { label: 'HSL', value: toHsl(color) },
      ]}
    />
  </div>
{/if}

<style>
  .color {
    display: grid;
    gap: var(--space-5);
  }

  /* Over a checkerboard, so transparent colours show as such. */
  .swatch {
    height: var(--size-color-swatch);
    border-radius: var(--radius-lg);
    background: linear-gradient(var(--swatch), var(--swatch)), var(--color-checker);
    box-shadow: inset 0 0 0 var(--border-width) var(--color-border);
  }
</style>
