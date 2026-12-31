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
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-md);
    background: var(--color-surface-sunken);
  }

  dt {
    color: var(--color-text-muted);
    font-size: var(--text-sm);
    font-weight: var(--weight-semibold);
  }

  dd {
    margin: 0;
    overflow-wrap: anywhere;
    font-size: var(--text-lg);
    font-weight: var(--weight-semibold);
    user-select: text;
    cursor: text;
  }
</style>
