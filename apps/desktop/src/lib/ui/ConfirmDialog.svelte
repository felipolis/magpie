<script lang="ts">
  import Button from './Button.svelte';

  interface Props {
    open: boolean;
    title: string;
    message: string;
    confirmLabel: string;
    onconfirm: () => void;
    oncancel: () => void;
  }

  let { open, title, message, confirmLabel, onconfirm, oncancel }: Props = $props();

  let dialog: HTMLDialogElement | undefined = $state();

  $effect(() => {
    if (!dialog) {
      return;
    }
    if (open && !dialog.open) {
      dialog.showModal();
    } else if (!open && dialog.open) {
      dialog.close();
    }
  });
</script>

<dialog bind:this={dialog} aria-labelledby="confirm-title" {oncancel}>
  <h2 id="confirm-title">{title}</h2>
  <p>{message}</p>
  <div class="actions">
    <Button onclick={oncancel}>Cancel</Button>
    <Button variant="danger" onclick={onconfirm}>{confirmLabel}</Button>
  </div>
</dialog>

<style>
  dialog {
    max-width: var(--size-dialog-width);
    padding: var(--space-6);
    border: none;
    border-radius: var(--radius-xl);
    background: var(--color-surface);
    color: var(--color-text);
    box-shadow: var(--shadow-float);
  }

  dialog[open] {
    animation: appear var(--duration-normal) var(--ease-standard);
  }

  dialog::backdrop {
    background: var(--color-backdrop);
  }

  h2 {
    margin-bottom: var(--space-2);
    font-size: var(--text-xl);
  }

  p {
    margin-bottom: var(--space-6);
    color: var(--color-text-muted);
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: var(--space-2);
  }
</style>
