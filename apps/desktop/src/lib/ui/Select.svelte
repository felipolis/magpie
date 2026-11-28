<script lang="ts">
  import ChevronsUpDown from '@lucide/svelte/icons/chevrons-up-down';

  interface Option {
    value: string;
    label: string;
  }

  interface Props {
    options: readonly Option[];
    value: string;
    /** Read by screen readers; the visible label sits next to the menu. */
    label: string;
    onchange: (value: string) => void;
  }

  let { options, value, label, onchange }: Props = $props();
</script>

<span class="select">
  <select
    aria-label={label}
    {value}
    onchange={(event) => {
      onchange(event.currentTarget.value);
    }}
  >
    {#each options as option (option.value)}
      <option value={option.value}>{option.label}</option>
    {/each}
  </select>
  <ChevronsUpDown aria-hidden="true" />
</span>

<style>
  .select {
    --icon-size: var(--size-icon-sm);
    position: relative;
    display: inline-flex;
    align-items: center;
    color: var(--color-text-muted);
  }

  select {
    height: var(--size-control);
    padding: 0 var(--space-8) 0 var(--space-3);
    border: var(--border-width) solid var(--color-border-strong);
    border-radius: var(--radius-md);
    background: var(--color-surface);
    color: var(--color-text);
    box-shadow: var(--shadow-sm);
    appearance: none;
  }

  select:hover {
    background: var(--color-surface-sunken);
  }

  .select > :global(.lucide-icon) {
    position: absolute;
    right: var(--space-2);
    pointer-events: none;
  }
</style>
