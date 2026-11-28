<script lang="ts">
  // The app's own icon, as bundled for the taskbar and the Dock: one source
  // for the brand everywhere. Its cream tile keeps the black magpie readable
  // on dark backgrounds too.
  import appIcon from '../../../src-tauri/icons/128x128.png';

  /** `small` sits beside controls; `large` introduces a window. */
  let { size = 'small' }: { size?: 'small' | 'large' } = $props();
</script>

<img class="mark {size}" src={appIcon} alt="Magpie" draggable="false" />

<style>
  .mark {
    flex: none;
    object-fit: contain;
  }

  .small {
    width: var(--size-brand-mark);
    height: var(--size-brand-mark);
  }

  .large {
    width: var(--size-brand-mark-lg);
    height: var(--size-brand-mark-lg);
  }
</style>
