<script lang="ts">
  import { parseTable } from '../convert/table';

  let { text }: { text: string } = $props();

  /** More rows would slow the preview without telling more. */
  const MAX_ROWS = 200;

  const rows = $derived(parseTable(text));
  const header = $derived(rows[0] ?? []);
  const body = $derived(rows.slice(1, MAX_ROWS + 1));
  const hidden = $derived(Math.max(0, rows.length - 1 - MAX_ROWS));

  /** A row with one cell per header column, short rows padded with blanks. */
  function cells(row: readonly string[]): string[] {
    const missing = Math.max(0, header.length - row.length);
    return [...row.slice(0, header.length), ...new Array<string>(missing).fill('')];
  }
</script>

<div class="table-preview">
  <div class="scroller">
    <table>
      <thead>
        <tr>
          {#each header as cell, index (index)}
            <th>{cell}</th>
          {/each}
        </tr>
      </thead>
      <tbody>
        {#each body as row, rowIndex (rowIndex)}
          <tr>
            {#each cells(row) as cell, index (index)}
              <td>{cell}</td>
            {/each}
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
  {#if hidden > 0}
    <p class="more">and {hidden} more {hidden === 1 ? 'row' : 'rows'}</p>
  {/if}
</div>

<style>
  .table-preview {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    min-height: 0;
  }

  .scroller {
    min-height: 0;
    overflow: auto;
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-md);
  }

  table {
    width: 100%;
    border-collapse: collapse;
    font-size: var(--text-sm);
    user-select: text;
  }

  th,
  td {
    padding: var(--space-2) var(--space-3);
    border-bottom: var(--border-width) solid var(--color-border);
    text-align: left;
    white-space: nowrap;
  }

  th {
    position: sticky;
    top: 0;
    background: var(--color-surface-sunken);
    font-weight: var(--weight-semibold);
  }

  tbody tr:last-child td {
    border-bottom: none;
  }

  .more {
    margin: 0;
    color: var(--color-text-subtle);
    font-size: var(--text-xs);
  }
</style>
