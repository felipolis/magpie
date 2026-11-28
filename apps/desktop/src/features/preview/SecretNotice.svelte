<script lang="ts">
  import Eye from '@lucide/svelte/icons/eye';
  import Lock from '@lucide/svelte/icons/lock';

  import type { Sensitive } from '$lib/ipc/types';
  import Button from '$lib/ui/Button.svelte';
  import { secretName } from '$features/actions/content-types';

  interface Props {
    secret: Sensitive;
    onreveal: () => void;
  }

  let { secret, onreveal }: Props = $props();
</script>

<div class="secret">
  <span class="lock"><Lock aria-hidden="true" /></span>
  <p class="title">Hidden {secretName(secret)}</p>
  <p class="note">Magpie keeps it out of sight. You can still paste it without showing it.</p>
  <Button onclick={onreveal}>
    <Eye aria-hidden="true" />
    Show
  </Button>
</div>

<style>
  .secret {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--space-2);
    height: 100%;
    text-align: center;
  }

  .lock {
    --icon-size: var(--size-icon-lg);
    display: grid;
    place-items: center;
    width: var(--size-clip-visual);
    height: var(--size-clip-visual);
    margin-bottom: var(--space-2);
    border-radius: var(--radius-full);
    background: var(--color-surface-sunken);
    color: var(--color-text-muted);
  }

  p {
    margin: 0;
  }

  .title {
    font-size: var(--text-lg);
    font-weight: var(--weight-semibold);
  }

  .note {
    max-width: var(--size-empty-message);
    margin-bottom: var(--space-2);
    color: var(--color-text-muted);
  }
</style>
