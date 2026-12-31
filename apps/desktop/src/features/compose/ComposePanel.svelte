<!--
  Edit before pasting: the clip's text, or what an action made of it, ready
  to change by hand or with a conversion. The clip itself never changes.
-->
<script lang="ts">
  import ArrowLeft from '@lucide/svelte/icons/arrow-left';
  import Sparkles from '@lucide/svelte/icons/sparkles';
  import Undo2 from '@lucide/svelte/icons/undo-2';
  import { onMount } from 'svelte';

  import type { PickAction } from '$lib/ipc/types';
  import { primaryModifierLabel } from '$lib/platform';
  import Button from '$lib/ui/Button.svelte';
  import IconButton from '$lib/ui/IconButton.svelte';
  import Kbd from '$lib/ui/Kbd.svelte';
  import type { ConvertAction } from '$features/actions/actions';
  import { pickActionPresentation } from '$features/history/pick-action';

  import { ASSISTANT_ACTIONS, type AssistantAction } from './assistant-actions';
  import { TEXT_CONVERSIONS } from './text-conversions';

  interface Props {
    /** The text the panel opens with; Reset brings it back. */
    text: string;
    /** Conversions for what the clip is, such as JSON formatting. */
    conversions: readonly ConvertAction[];
    primaryAction: PickAction;
    alternateAction: PickAction | null;
    /** Rewrites a text with the assistant; absent while none is ready. */
    onassist: ((instruction: string, text: string) => Promise<string>) | null;
    onsubmit: (text: string, alternate: boolean) => void;
    onclose: () => void;
  }

  let { text, conversions, primaryAction, alternateAction, onassist, onsubmit, onclose }: Props =
    $props();

  // The panel edits its own copy; the text it opened with stays for Reset.
  // svelte-ignore state_referenced_locally
  let draft = $state(text);
  let field = $state<HTMLTextAreaElement>();
  /** The assistant action running, by id, if any. */
  let assisting = $state<string | null>(null);
  let assistError = $state<string | null>(null);

  /** While the assistant works, the draft is its to replace. */
  const busy = $derived(assisting !== null);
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

  async function assist(action: AssistantAction): Promise<void> {
    if (!onassist || assisting) {
      return;
    }
    assisting = action.id;
    assistError = null;
    try {
      draft = await onassist(action.instruction, draft);
    } catch (error) {
      assistError = error instanceof Error ? error.message : String(error);
    } finally {
      assisting = null;
      field?.focus();
    }
  }

  function handleKeydown(event: KeyboardEvent): void {
    // The popup's own shortcuts stay out of the way while editing.
    event.stopPropagation();
    if (event.key === 'Escape') {
      event.preventDefault();
      onclose();
    } else if (event.key === 'Enter' && (event.ctrlKey || event.metaKey)) {
      event.preventDefault();
      if (!busy) {
        onsubmit(draft, event.shiftKey && alternate !== null);
      }
    }
  }

  onMount(() => {
    field?.focus();
  });
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="compose" onkeydown={handleKeydown}>
  <header data-theme="light">
    <IconButton label="Back to the preview (Esc)" onclick={onclose}>
      <ArrowLeft />
    </IconButton>
    <h2>Edit before pasting</h2>
    <IconButton
      label="Undo every change"
      disabled={draft === text || busy}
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
        size="small"
        disabled={busy}
        onclick={() => {
          apply(conversion.convert);
        }}
      >
        <conversion.icon aria-hidden="true" />
        {conversion.label}
      </Button>
    {/each}
  </div>

  {#if onassist}
    <div class="assistant" role="toolbar" aria-label="Assistant">
      <span class="assistant-label"><Sparkles aria-hidden="true" /> Assistant</span>
      {#each ASSISTANT_ACTIONS as action (action.id)}
        <Button
          size="small"
          disabled={busy || draft.trim() === ''}
          onclick={() => {
            void assist(action);
          }}
        >
          <action.icon aria-hidden="true" />
          {assisting === action.id ? 'Working…' : action.label}
        </Button>
      {/each}
    </div>
    {#if assistError}
      <p class="assist-error" role="alert">{assistError}</p>
    {/if}
  {/if}

  <textarea
    bind:this={field}
    bind:value={draft}
    spellcheck="false"
    aria-label="Text to paste"
    aria-busy={busy}
    readonly={busy}></textarea>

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
        disabled={busy}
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
      disabled={busy}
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
    padding-bottom: var(--space-4);
  }

  header {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-3) var(--space-4);
    border-radius: var(--radius-xl) var(--radius-xl) 0 0;
    background: var(--color-butter);
    color: var(--color-on-butter);
  }

  h2 {
    flex: 1;
    font-size: var(--text-lg);
  }

  .conversions,
  .assistant {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-1-5);
    margin-inline: var(--space-4);
  }

  .assistant {
    padding: var(--space-3);
    border-radius: var(--radius-lg);
    background: var(--color-accent-soft);
  }

  .assistant-label {
    --icon-size: var(--size-icon-sm);

    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    margin-right: var(--space-1);
    color: var(--color-accent);
    font-weight: var(--weight-bold);
  }

  .assist-error {
    margin-inline: var(--space-4);
    color: var(--color-danger);
    font-size: var(--text-sm);
  }

  textarea {
    flex: 1;
    min-height: 0;
    margin-inline: var(--space-4);
    padding: var(--space-4);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-lg);
    background: var(--color-surface-sunken);
    font-family: var(--font-mono);
    font-size: var(--text-md);
    line-height: var(--leading-normal);
    resize: none;
    transition: opacity var(--duration-normal) var(--ease-standard);
  }

  textarea:focus {
    border-color: var(--color-accent);
    outline: none;
  }

  /* The assistant is rewriting it. */
  textarea[aria-busy='true'] {
    animation: pulse var(--duration-pulse) ease-in-out infinite;
  }

  footer {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding-inline: var(--space-4);
  }

  .hint {
    flex: 1;
    color: var(--color-text-muted);
    font-size: var(--text-xs);
    font-weight: var(--weight-medium);
  }
</style>
