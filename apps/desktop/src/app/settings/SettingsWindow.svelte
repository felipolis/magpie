<script lang="ts">
  import { onMount } from 'svelte';

  import AboutSection from '$features/settings/AboutSection.svelte';
  import GeneralSection from '$features/settings/GeneralSection.svelte';
  import HistorySection from '$features/settings/HistorySection.svelte';
  import PrivacySection from '$features/settings/PrivacySection.svelte';
  import LocalAiSection from '$features/settings/LocalAiSection.svelte';
  import { SettingsEditor } from '$features/settings/settings-editor.svelte';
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
    setAiGpu,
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
  import BrandMark from '$lib/ui/BrandMark.svelte';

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
    setAiGpu,
    deleteAiFiles,
    onAiStatusChanged,
  });
  const updates = new UpdateStatus({ getUpdate, checkForUpdate, installUpdate, onUpdateAvailable });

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
  <header>
    <BrandMark size="large" />
    <div>
      <h1>Settings</h1>
      <p>Magpie keeps everything you copy, privately, on this computer.</p>
    </div>
  </header>
  {#if editor.error}
    <p class="error" role="alert">{editor.error}</p>
  {/if}
  <GeneralSection {editor} />
  <HistorySection {editor} />
  <PrivacySection {editor} />
  <LocalAiSection {ai} />
  <AboutSection {editor} {updates} />
</main>

<style>
  main {
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
    min-height: 100vh;
    padding: var(--space-6);
    overflow-y: auto;
  }

  header {
    position: relative;
    display: flex;
    align-items: center;
    gap: var(--space-4);
    padding-bottom: var(--space-5);
  }

  /* The same sheen line that sits under the popup's search. */
  header::after {
    content: '';
    position: absolute;
    inset-inline: 0;
    bottom: 0;
    height: var(--size-sheen-line);
    background: var(--gradient-sheen-line);
  }

  h1 {
    margin: 0;
    font-size: var(--text-xl);
    font-weight: var(--weight-semibold);
    line-height: var(--leading-tight);
  }

  header p {
    margin: var(--space-0-5) 0 0;
    color: var(--color-text-muted);
  }

  .error {
    margin: 0;
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-md);
    background: var(--color-danger-soft);
    color: var(--color-danger);
  }
</style>
