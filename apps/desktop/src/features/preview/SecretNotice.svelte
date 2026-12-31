<script lang="ts">
  import Eye from '@lucide/svelte/icons/eye';

  import guarding from '$brand/scenes/guarding.webp';
  import type { Sensitive } from '$lib/ipc/types';
  import Button from '$lib/ui/Button.svelte';
  import Scene from '$lib/ui/Scene.svelte';
  import { secretName } from '$features/actions/content-types';

  interface Props {
    secret: Sensitive;
    onreveal: () => void;
  }

  let { secret, onreveal }: Props = $props();
</script>

<div class="secret">
  <Scene image={guarding} tone="lilac" />
  <h2>Hidden {secretName(secret)}</h2>
  <p>Magpie keeps it out of sight. You can still paste it without showing it.</p>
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
    gap: var(--space-1-5);
    height: 100%;
    text-align: center;
  }

  h2 {
    margin-top: var(--space-3);
    font-size: var(--text-xl);
  }

  p {
    max-width: var(--size-empty-message);
    margin-bottom: var(--space-3);
    color: var(--color-text-muted);
  }
</style>
