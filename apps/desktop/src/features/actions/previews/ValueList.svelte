<!-- Labelled values, one per row: a colour's notations, a date's formats… -->
<script lang="ts">
  interface Props {
    values: readonly { label: string; value: string }[];
  }

  let { values }: Props = $props();
</script>

<dl class="values">
  {#each values as entry (entry.label)}
    <div class="entry">
      <dt>{entry.label}</dt>
      <dd>{entry.value}</dd>
    </div>
  {/each}
</dl>

<style>
  .values {
    display: grid;
    gap: var(--space-2);
    margin: 0;
  }

  .entry {
    display: grid;
    grid-template-columns: var(--size-value-label) 1fr;
    gap: var(--space-3);
    align-items: baseline;
  }

  dt {
    color: var(--color-text-subtle);
    font-size: var(--text-sm);
  }

  dd {
    margin: 0;
    overflow-wrap: anywhere;
    font-size: var(--text-lg);
    user-select: text;
    cursor: text;
  }
</style>
