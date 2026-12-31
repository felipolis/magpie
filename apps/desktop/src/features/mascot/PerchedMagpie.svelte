<!-- The magpie sitting on the edge of a window's card, alive but only for company. -->
<script lang="ts">
  import { Magpie, type MagpieState } from '@magpie/sprite';
  import { onMount } from 'svelte';

  import MagpieSprite from './MagpieSprite.svelte';

  const bird = new Magpie((state) => {
    magpie = state;
  });
  let magpie = $state<MagpieState>(bird.state);

  onMount(() => {
    bird.start();
    return () => {
      bird.stop();
    };
  });
</script>

<div class="perched" aria-hidden="true">
  <MagpieSprite pose={magpie.pose} collected={magpie.collected} />
</div>

<style>
  .perched {
    --bird-size: var(--size-perched-bird);
  }
</style>
