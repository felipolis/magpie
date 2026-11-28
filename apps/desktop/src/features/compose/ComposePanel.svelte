<!--
  Edit before pasting: the clip's text, or what an action made of it, ready
  to change by hand or with a conversion. The clip itself never changes.
-->
<script lang="ts">
  import ArrowLeft from '@lucide/svelte/icons/arrow-left';
  import Undo2 from '@lucide/svelte/icons/undo-2';
  import { onMount } from 'svelte';

  import type { PickAction } from '$lib/ipc/types';
  import { primaryModifierLabel } from '$lib/platform';
  import Button from '$lib/ui/Button.svelte';
  import IconButton from '$lib/ui/IconButton.svelte';
  import Kbd from '$lib/ui/Kbd.svelte';
  import type { ConvertAction } from '$features/actions/actions';
  import { pickActionPresentation } from '$features/history/pick-action';

  import { TEXT_CONVERSIONS } from './text-conversions';

  interface Props {
    /** The text the panel opens with; Reset brings it back. */
    text: string;
    /** Conversions for what the clip is, such as JSON formatting. */
    conversions: readonly ConvertAction[];
    primaryAction: PickAction;
    alternateAction: PickAction | null;
    onsubmit: (text: string, alternate: boolean) => void;
    onclose: () => void;
  }

  let { text, conversions, primaryAction, alternateAction, onsubmit, onclose }: Props = $props();

  // The panel edits its own copy; the text it opened with stays for Reset.
  // svelte-ignore state_referenced_locally
  let draft = $state(text);
  let field = $state<HTMLTextAreaElement>();

  const primary = $derived(pickActionPresentation(primaryAction));
  const alternate = $derived(alternateAction ? pickActionPresentation(alternateAction) : null);

  function apply(convert: (value: string) => string): void {
    try {
      draft = convert(draft);
    } catch {
      // The edited text no longer suits the conversion, e.g. broken JSON:
      // leave it as it is.
    }
    field?.focus();
  }

  function handleKeydown(event: KeyboardEvent): void {
    // The popup's own shortcuts stay out of the way while editing.
    event.stopPropagation();
    if (event.key === 'Escape') {
      event.preventDefault();
      onclose();
    } else if (event.key === 'Enter' && (event.ctrlKey || event.metaKey)) {
      event.preventDefault();
      onsubmit(draft, event.shiftKey && alternate !== null);
    }
  }

  onMount(() => {
    field?.focus();
  });
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="compose" onkeydown={handleKeydown}>
  <header>
    <IconButton label="Back to the preview (Esc)" onclick={onclose}>
      <ArrowLeft />
    </IconButton>
    <h2>Edit before pasting</h2>
    <IconButton
      label="Undo every change"
      disabled={draft === text}
      onclick={() => {
        draft = text;
        field?.focus();
      }}
    >
      <Undo2 />
    </IconButton>
  </header>

  <div class="conversions" role="toolbar" aria-label="Conversions">
    {#each [...conversions, ...TEXT_CONVERSIONS] as conversion (conversion.id)}
      <Button
        onclick={() => {
          apply(conversion.convert);
        }}
      >
        <conversion.icon aria-hidden="true" />
        {conversion.label}
      </Button>
    {/each}
  </div>

  <textarea bind:this={field} bind:value={draft} spellcheck="false" aria-label="Text to paste"
  ></textarea>

  <footer>
    <p class="hint">
      <Kbd>{primaryModifierLabel}</Kbd>
      <Kbd>↵</Kbd>
      {primary.label}
      {#if alternate}
        · <Kbd>{primaryModifierLabel}</Kbd> <Kbd>Shift</Kbd> <Kbd>↵</Kbd> {alternate.label}
      {/if}
      · <Kbd>Esc</Kbd> Back
    </p>
    {#if alternate}
      <Button
        onclick={() => {
          onsubmit(draft, true);
        }}
      >
        <alternate.icon aria-hidden="true" />
        {alternate.label}
      </Button>
    {/if}
    <Button
      variant="primary"
      onclick={() => {
        onsubmit(draft, false);
      }}
    >
      <primary.icon aria-hidden="true" />
      {primary.label}
    </Button>
  </footer>
</div>

<style>
  .compose {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--space-3);
    min-height: 0;
    padding: var(--space-4) var(--space-5) var(--space-5);
  }

  header {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }

  h2 {
    flex: 1;
    margin: 0;
    font-size: var(--text-lg);
    font-weight: var(--weight-bold);
  }

  .conversions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  textarea {
    flex: 1;
    min-height: 0;
    padding: var(--space-3);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-md);
    background: var(--color-surface-sunken);
    font-family: var(--font-mono);
    font-size: var(--text-md);
    line-height: var(--leading-normal);
    resize: none;
  }

  textarea:focus {
    border-color: var(--color-focus-ring);
    outline: none;
  }

  footer {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }

  .hint {
    flex: 1;
    margin: 0;
    color: var(--color-text-subtle);
    font-size: var(--text-xs);
  }
</style>
