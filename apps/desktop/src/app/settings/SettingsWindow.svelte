<script lang="ts">
  import { onMount } from 'svelte';

  import AboutSection from '$features/settings/AboutSection.svelte';
  import GeneralSection from '$features/settings/GeneralSection.svelte';
  import HistorySection from '$features/settings/HistorySection.svelte';
  import PrivacySection from '$features/settings/PrivacySection.svelte';
  import LocalAiSection from '$features/settings/LocalAiSection.svelte';
  import { PAGES, type SectionId } from '$features/settings/sections';
  import { SettingsEditor } from '$features/settings/settings-editor.svelte';
  import SettingsHero from '$features/settings/SettingsHero.svelte';
  import SettingsTabs from '$features/settings/SettingsTabs.svelte';
  import { UpdateStatus } from '$features/updates/update-status.svelte';
  import { LocalAi } from '$features/ai/local-ai.svelte';
  import {
    checkForUpdate,
    getAiStatus,
    clearHistory,
    getSettings,
    getUpdate,
    installUpdate,
    listSources,
    setAiEnabled,
    deleteAiFiles,
    setLaunchAtLogin,
    updateSettings,
  } from '$lib/ipc/commands';
  import {
    onAiStatusChanged,
    onHistoryChanged,
    onSettingsChanged,
    onUpdateAvailable,
  } from '$lib/ipc/events';
  import { applyTheme, followSystemTheme } from '$lib/theme';

  const PANEL_ID = 'settings-page';

  const editor = new SettingsEditor({
    getSettings,
    updateSettings,
    setLaunchAtLogin,
    listSources,
    clearHistory,
  });
  const ai = new LocalAi({
    getAiStatus,
    setAiEnabled,
    deleteAiFiles,
    onAiStatusChanged,
  });
  const updates = new UpdateStatus({ getUpdate, checkForUpdate, installUpdate, onUpdateAvailable });

  let current = $state<SectionId>('general');

  $effect(() => {
    if (editor.view) {
      applyTheme(editor.view.settings.theme);
    }
  });

  onMount(() => {
    const stopFollowingTheme = followSystemTheme();
    // Another window (or the tray) may change settings or the history.
    const subscriptions = [
      onSettingsChanged(() => void editor.load()),
      onHistoryChanged(() => void editor.load()),
      updates.watch(),
      ai.watch(),
    ];
    void editor.load();

    return () => {
      stopFollowingTheme();
      for (const subscription of subscriptions) {
        void subscription.then((unlisten) => {
          unlisten();
        });
      }
    };
  });
</script>

<main>
  <!-- Keyed, so each page starts at its top and rises into place. -->
  {#key current}
    <div class="scroller">
      <div class="page" id={PANEL_ID} role="tabpanel" aria-labelledby="tab-{current}">
        {#each PAGES.filter((page) => page.id === current) as page (page.id)}
          <SettingsHero {page} />
        {/each}
        {#if editor.error}
          <p class="error" role="alert">{editor.error}</p>
        {/if}
        {#if current === 'general'}
          <GeneralSection {editor} />
        {:else if current === 'history'}
          <HistorySection {editor} />
        {:else if current === 'privacy'}
          <PrivacySection {editor} />
        {:else if current === 'ai'}
          <LocalAiSection {ai} />
        {:else}
          <AboutSection {editor} {updates} />
        {/if}
      </div>
    </div>
  {/key}
  <nav>
    <SettingsTabs
      value={current}
      panelId={PANEL_ID}
      onchange={(next) => {
        current = next;
      }}
    />
  </nav>
</main>

<style>
  main {
    position: relative;
    height: 100vh;
  }

  .scroller {
    height: 100%;
    overflow-y: auto;
  }

  .page {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    max-width: var(--size-settings-column);
    margin-inline: auto;
    /* The last row can scroll clear of the floating tabs. */
    padding: var(--space-5) var(--space-5) var(--size-tabs-clearance);
    animation: appear var(--duration-normal) var(--ease-standard);
  }

  nav {
    position: absolute;
    bottom: var(--space-4);
    left: 50%;
    transform: translateX(-50%);
  }

  .error {
    padding: var(--space-3) var(--space-5);
    border-radius: var(--radius-lg);
    background: var(--color-danger-soft);
    color: var(--color-danger);
    font-weight: var(--weight-semibold);
  }
</style>
