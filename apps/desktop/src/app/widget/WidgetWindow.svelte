<!--
  The magpie on the screen. A click opens the history over the app the user
  is typing in, a drag moves the bird, a right-click shows its menu.
-->
<script lang="ts">
  import { Magpie, type MagpieState } from '@magpie/sprite';
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { onMount } from 'svelte';

  import MagpieSprite from '$features/mascot/MagpieSprite.svelte';
  import { openWidgetMenu, togglePopup } from '$lib/ipc/commands';
  import { onClipRecorded } from '$lib/ipc/events';

  /** How far the pointer travels, in CSS pixels, before a press is a drag. */
  const DRAG_THRESHOLD = 4;

  const bird = new Magpie((state) => {
    magpie = state;
  });
  let magpie = $state<MagpieState>(bird.state);
  /** Where the current press started, until it becomes a click or a drag. */
  let press: { x: number; y: number } | null = null;

  onMount(() => {
    bird.start();
    const subscription = onClipRecorded(() => {
      bird.collect();
    });
    return () => {
      bird.stop();
      void subscription.then((unlisten) => {
        unlisten();
      });
    };
  });

  function startPress(event: PointerEvent): void {
    if (event.button === 0) {
      press = { x: event.screenX, y: event.screenY };
    }
  }

  function movePress(event: PointerEvent): void {
    if (!press || Math.hypot(event.screenX - press.x, event.screenY - press.y) < DRAG_THRESHOLD) {
      return;
    }
    press = null;
    void getCurrentWindow().startDragging();
  }

  function endPress(): void {
    if (!press) {
      return;
    }
    press = null;
    bird.clicked();
    void togglePopup();
  }

  function openMenu(event: MouseEvent): void {
    event.preventDefault();
    void openWidgetMenu();
  }
</script>

<button
  type="button"
  class="widget"
  aria-label="Open Magpie"
  onpointerdown={startPress}
  onpointermove={movePress}
  onpointerup={endPress}
  oncontextmenu={openMenu}
>
  <MagpieSprite pose={magpie.pose} collected={magpie.collected} />
</button>

<style>
  /* Only the bird is drawn; the desktop shows through the rest. */
  :global(body) {
    background: transparent;
    overflow: hidden;
  }

  .widget {
    --bird-size: var(--size-widget-bird);

    display: grid;
    place-items: center;
    width: 100vw;
    height: 100vh;
    padding: 0;
    border: none;
    background: none;
  }
</style>
