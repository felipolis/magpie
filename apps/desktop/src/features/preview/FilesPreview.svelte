<script lang="ts">
  import FileIcon from '@lucide/svelte/icons/file';
  import FileX from '@lucide/svelte/icons/file-x';

  import type { FileEntry } from '$lib/ipc/types';

  let { files }: { files: FileEntry[] } = $props();
</script>

<ul class="files" data-kind="files">
  {#each files as file (file.path)}
    <li class:missing={!file.exists}>
      {#if file.exists}
        <FileIcon aria-hidden="true" />
      {:else}
        <FileX aria-hidden="true" />
      {/if}
      <div class="text">
        <span class="name">{file.name}</span>
        <span class="path">{file.path}</span>
      </div>
      {#if !file.exists}
        <span class="badge">Moved or deleted</span>
      {/if}
    </li>
  {/each}
</ul>

<style>
  .files {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    height: 100%;
    margin: 0;
    padding: 0;
    overflow-y: auto;
    list-style: none;
  }

  li {
    --icon-size: var(--size-icon-lg);
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2);
    border-radius: var(--radius-md);
    background: var(--color-surface-sunken);
    color: var(--kind-color);
  }

  .text {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-width: 0;
  }

  .name,
  .path {
    color: var(--color-text-muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    user-select: text;
  }

  .name {
    color: var(--color-text);
  }

  .path {
    font-size: var(--text-sm);
  }

  .missing .name {
    color: var(--color-text-subtle);
    text-decoration: line-through;
  }

  .badge {
    flex: none;
    padding: 0 var(--space-2);
    border-radius: var(--radius-full);
    background: var(--color-warning-soft);
    font-size: var(--text-xs);
  }
</style>
