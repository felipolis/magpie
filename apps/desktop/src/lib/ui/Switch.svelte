<script lang="ts">
  interface Props {
    checked: boolean;
    /** Read by screen readers; the visible label sits next to the switch. */
    label: string;
    disabled?: boolean;
    onchange: (checked: boolean) => void;
  }

  let { checked, label, disabled = false, onchange }: Props = $props();
</script>

<button
  class="switch"
  type="button"
  role="switch"
  aria-checked={checked}
  aria-label={label}
  {disabled}
  onclick={() => {
    onchange(!checked);
  }}
>
  <span class="thumb"></span>
</button>

<style>
  .switch {
    --inset: var(--space-1);

    position: relative;
    flex: none;
    width: var(--size-switch-width);
    height: var(--size-switch-height);
    padding: 0;
    border: none;
    border-radius: var(--radius-full);
    background: var(--color-line-strong);
    transition: background-color var(--duration-normal) var(--ease-standard);
  }

  .thumb {
    position: absolute;
    top: var(--inset);
    bottom: var(--inset);
    left: var(--inset);
    aspect-ratio: 1;
    border-radius: var(--radius-full);
    background: var(--color-surface);
    transition: transform var(--duration-normal) var(--ease-spring);
  }

  .switch[aria-checked='true'] {
    background: var(--color-accent);
  }

  .switch[aria-checked='true'] .thumb {
    /* The distance between the two thumb positions: track width minus height. */
    transform: translateX(calc(var(--size-switch-width) - var(--size-switch-height)));
  }

  .switch:disabled {
    opacity: var(--opacity-disabled);
  }
</style>
