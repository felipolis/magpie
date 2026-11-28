<!-- What a JSON Web Token or a Base64 text holds, decoded. -->
<script lang="ts">
  import { formatDateTime } from '$lib/format/relative-time';

  import { decodeBase64, decodeJwt } from '../convert/encoding';
  import CodePreview from './CodePreview.svelte';

  interface Props {
    text: string;
    encoding: 'jwt' | 'base64';
  }

  let { text, encoding }: Props = $props();

  const token = $derived(encoding === 'jwt' ? decodeJwt(text) : null);
  const decoded = $derived.by(() => {
    if (encoding !== 'base64') {
      return null;
    }
    try {
      return decodeBase64(text);
    } catch {
      return null;
    }
  });
</script>

<div class="decoded">
  {#if token}
    {#if token.expiresAt}
      <p class="note">Expires {formatDateTime(token.expiresAt.getTime())}</p>
    {/if}
    <h3>Header</h3>
    <CodePreview text={token.header} language="json" />
    <h3>Claims</h3>
    <CodePreview text={token.payload} language="json" />
  {:else if decoded !== null}
    <h3>Decoded</h3>
    <pre>{decoded}</pre>
  {:else}
    <p class="note">This could not be decoded.</p>
  {/if}
</div>

<style>
  .decoded {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    min-height: 0;
    overflow: auto;
  }

  h3 {
    margin: var(--space-2) 0 0;
    color: var(--color-text-subtle);
    font-size: var(--text-xs);
    font-weight: var(--weight-semibold);
    text-transform: uppercase;
  }

  .note {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--text-sm);
  }

  pre {
    margin: 0;
    font-family: inherit;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    user-select: text;
  }
</style>
