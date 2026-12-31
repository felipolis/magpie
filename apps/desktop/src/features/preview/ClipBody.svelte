<!--
  The body of the preview: what the clip holds, shown the way its type is
  best read, with the actions that apply to it. Secrets stay hidden until
  the user asks to see them.
-->
<script lang="ts">
  import Pencil from '@lucide/svelte/icons/pencil';
  import { marked } from 'marked';

  import type { ClipDetail } from '$lib/ipc/types';
  import { primaryModifierLabel } from '$lib/platform';
  import Button from '$lib/ui/Button.svelte';
  import { type ClipAction, clipActions } from '$features/actions/actions';
  import CodePreview from '$features/actions/previews/CodePreview.svelte';
  import ColorPreview from '$features/actions/previews/ColorPreview.svelte';
  import DateTimePreview from '$features/actions/previews/DateTimePreview.svelte';
  import DecodedPreview from '$features/actions/previews/DecodedPreview.svelte';
  import JsonPreview from '$features/actions/previews/JsonPreview.svelte';
  import MathPreview from '$features/actions/previews/MathPreview.svelte';
  import PixPreview from '$features/actions/previews/PixPreview.svelte';
  import TablePreview from '$features/actions/previews/TablePreview.svelte';

  import FilesPreview from './FilesPreview.svelte';
  import ImagePreview from './ImagePreview.svelte';
  import LinkPreview from './LinkPreview.svelte';
  import SecretNotice from './SecretNotice.svelte';
  import TextPreview from './TextPreview.svelte';

  interface Props {
    clip: ClipDetail;
    now: number;
    /** Opens the compose panel with a text: the clip's, or an action's result. */
    oncompose: (text: string) => void;
    /** Whether the user asked to see this clip, if it is a secret. */
    revealed: boolean;
    onreveal: () => void;
  }

  let { clip, now, oncompose, revealed, onreveal }: Props = $props();

  const hidden = $derived(clip.sensitive !== null && !revealed);
  const text = $derived(clip.text ?? '');
  const actions = $derived(hidden ? [] : clipActions(clip));
  /** Only the whole text can be edited; a cut one would paste the cut. */
  const editable = $derived(!hidden && clip.text !== null && !clip.textTruncated);
  /** Its first line: older descriptions repeat it in Portuguese and Spanish below. */
  const description = $derived(clip.imageDescription?.split('\n')[0]?.trim() ?? null);
  /** Typed previews need the whole text; a cut one is shown as text. */
  const typed = $derived(clip.kind === 'text' && !clip.textTruncated ? clip.contentType : null);

  function run(action: ClipAction): void {
    if (action.kind === 'convert') {
      oncompose(action.convert(text));
    } else {
      void action.open();
    }
  }
</script>

{#if hidden && clip.sensitive}
  <SecretNotice secret={clip.sensitive} {onreveal} />
{:else}
  <div class="body">
    {#if editable || actions.length > 0}
      <div class="actions" role="toolbar" aria-label="Actions">
        {#if editable}
          <Button
            size="small"
            title="Edit before pasting ({primaryModifierLabel} E)"
            onclick={() => {
              oncompose(text);
            }}
          >
            <Pencil aria-hidden="true" />
            Edit
          </Button>
        {/if}
        {#each actions as action (action.id)}
          <Button
            size="small"
            onclick={() => {
              run(action);
            }}
          >
            <action.icon aria-hidden="true" />
            {action.label}
          </Button>
        {/each}
      </div>
    {/if}

    <div class="content">
      {#if clip.kind === 'image'}
        <ImagePreview id={clip.id} />
        {#if description}
          <p class="description">{description}</p>
        {/if}
      {:else if clip.kind === 'files'}
        <FilesPreview files={clip.files} />
      {:else if clip.kind === 'link'}
        <LinkPreview url={text} />
      {:else if typed === 'color'}
        <ColorPreview {text} />
      {:else if typed === 'json'}
        <JsonPreview {text} />
      {:else if typed === 'code'}
        <CodePreview {text} />
      {:else if typed === 'table'}
        <TablePreview {text} />
      {:else if typed === 'markdown'}
        <TextPreview {text} truncated={false} html={marked.parse(text, { async: false })} />
      {:else if typed === 'html'}
        <TextPreview {text} truncated={false} html={text} />
      {:else if typed === 'dateTime'}
        <DateTimePreview {text} {now} />
      {:else if typed === 'math'}
        <MathPreview {text} />
      {:else if typed === 'pix'}
        <PixPreview {text} />
      {:else if typed === 'jwt' || typed === 'base64'}
        <DecodedPreview {text} encoding={typed} />
      {:else}
        <TextPreview {text} truncated={clip.textTruncated} html={clip.html} />
      {/if}
    </div>
  </div>
{/if}

<style>
  .body {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    height: 100%;
    min-height: 0;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  .content {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--space-2);
    min-height: 0;
  }

  .description {
    margin: 0;
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-md);
    background: var(--color-surface-sunken);
    color: var(--color-text-muted);
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
    user-select: text;
  }
</style>
