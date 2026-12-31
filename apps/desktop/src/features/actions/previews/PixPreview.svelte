<script lang="ts">
  import CircleAlert from '@lucide/svelte/icons/circle-alert';
  import CircleCheck from '@lucide/svelte/icons/circle-check';

  import { parsePix } from '../convert/pix';
  import ValueList from './ValueList.svelte';

  let { text }: { text: string } = $props();

  const payment = $derived(parsePix(text));
  const currency = new Intl.NumberFormat(undefined, { style: 'currency', currency: 'BRL' });
</script>

{#if payment}
  <div class="pix">
    {#if payment.intact}
      <p class="status intact"><CircleCheck aria-hidden="true" /> The code is intact.</p>
    {:else}
      <p class="status broken">
        <CircleAlert aria-hidden="true" /> The code was cut or changed: its checksum does not match.
      </p>
    {/if}
    <ValueList
      values={[
        { label: 'Pays', value: payment.recipient ?? 'Not stated' },
        { label: 'City', value: payment.city ?? 'Not stated' },
        {
          label: 'Amount',
          value: payment.amount === null ? 'Chosen when paying' : currency.format(payment.amount),
        },
        { label: 'Pix key', value: payment.key ?? 'Not stated' },
        ...(payment.description ? [{ label: 'Note', value: payment.description }] : []),
      ]}
    />
  </div>
{/if}

<style>
  .pix {
    display: grid;
    gap: var(--space-4);
  }

  .status {
    --icon-size: var(--size-icon-sm);
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-md);
    font-size: var(--text-sm);
    font-weight: var(--weight-semibold);
  }

  .intact {
    background: var(--color-mint);
    color: var(--color-on-mint);
  }

  .broken {
    background: var(--color-danger-soft);
    color: var(--color-danger);
  }
</style>
