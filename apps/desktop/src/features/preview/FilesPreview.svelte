<script lang="ts">
  import FileIcon from '@lucide/svelte/icons/file';
  import FileX from '@lucide/svelte/icons/file-x';

  import type { FileEntry } from '$lib/ipc/types';

  let { files }: { files: FileEntry[] } = $props();
</script>

<ul class="files" data-kind="files">
  {#each files as file (file.path)}
    <li class:missing={!file.exists}>
      <span class="icon">
        {#if file.exists}
          <FileIcon aria-hidden="true" />
        {:else}
          <FileX aria-hidden="true" />
        {/if}
      </span>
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
    gap: var(--space-2);
    height: 100%;
    margin: 0;
    padding: 0;
    overflow-y: auto;
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2-5) var(--space-3);
    border-radius: var(--radius-lg);
    background: var(--color-surface-sunken);
  }

  .icon {
    --icon-size: var(--size-icon-md);

    display: grid;
    flex: none;
    place-items: center;
    width: var(--size-control);
    height: var(--size-control);
    border-radius: var(--radius-md);
    background: var(--kind-tile);
    color: var(--kind-ink);
  }

  .text {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-width: 0;
  }

  .name,
  .path {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    user-select: text;
  }

  .name {
    font-weight: var(--weight-bold);
  }

  .path {
    color: var(--color-text-muted);
    font-size: var(--text-sm);
  }

  .missing .name {
    color: var(--color-text-subtle);
    text-decoration: line-through;
  }

  .badge {
    flex: none;
    padding: var(--space-0-5) var(--space-2);
    border-radius: var(--radius-full);
    background: var(--color-butter);
    color: var(--color-on-butter);
    font-size: var(--text-xs);
    font-weight: var(--weight-bold);
  }
</style>
