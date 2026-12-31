<!-- A chunky button standing on a solid base, into which it sinks when pressed. -->
<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { HTMLButtonAttributes } from 'svelte/elements';

  interface Props extends HTMLButtonAttributes {
    variant?: 'primary' | 'secondary' | 'ghost' | 'danger';
    size?: 'small' | 'medium';
    children: Snippet;
  }

  let {
    variant = 'secondary',
    size = 'medium',
    type = 'button',
    children,
    ...rest
  }: Props = $props();
</script>

<button class="button {variant} {size}" {type} {...rest}>
  {@render children()}
</button>

<style>
  .button {
    --icon-size: var(--size-icon-sm);
    --base: transparent;

    display: inline-flex;
    flex: none;
    align-items: center;
    justify-content: center;
    gap: var(--space-1-5);
    height: var(--size-control);
    padding: 0 var(--space-4) var(--depth-sm);
    border: none;
    border-radius: var(--radius-md);
    box-shadow: inset 0 calc(-1 * var(--depth-sm)) 0 var(--base);
    font-size: var(--text-md);
    font-weight: var(--weight-bold);
    white-space: nowrap;
    transition:
      background-color var(--duration-fast) var(--ease-standard),
      box-shadow var(--duration-fast) var(--ease-standard),
      padding var(--duration-fast) var(--ease-standard);
  }

  .small {
    height: var(--size-control-sm);
    padding-inline: var(--space-3);
    font-size: var(--text-sm);
  }

  .button:disabled {
    opacity: var(--opacity-disabled);
  }

  .button:active:not(:disabled) {
    padding-block: var(--depth-sm) 0;
    box-shadow: inset 0 0 0 var(--base);
  }

  .primary {
    --base: var(--color-primary-base);

    background: var(--color-primary);
    color: var(--color-on-primary);
  }

  .primary:hover:not(:disabled) {
    background: var(--color-primary-hover);
  }

  .secondary {
    --base: var(--color-line-strong);

    background: var(--color-line);
    color: var(--color-text);
  }

  .secondary:hover:not(:disabled) {
    background: var(--color-accent-soft);
  }

  .ghost {
    background: transparent;
    color: var(--color-accent);
  }

  .ghost:hover:not(:disabled) {
    background: var(--color-hover);
  }

  .danger {
    background: var(--color-danger-soft);
    color: var(--color-danger);
  }

  .danger:hover:not(:disabled) {
    background: var(--color-danger);
    color: var(--color-surface);
  }
</style>
