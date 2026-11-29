<script lang="ts">
  import Search from '@lucide/svelte/icons/search';

  import Spinner from '$lib/ui/Spinner.svelte';

  interface Props {
    value: string;
    /** The id of the list the field drives, for screen readers. */
    listId: string;
    /** The id of the highlighted option in that list. */
    activeOptionId: string | null;
    /** Whether more matches may still arrive for this search. */
    busy?: boolean;
    oninput: (value: string) => void;
    input?: HTMLInputElement | undefined;
  }

  let {
    value,
    listId,
    activeOptionId,
    busy = false,
    oninput,
    input = $bindable(),
  }: Props = $props();
</script>

<label class="search">
  <Search />
  <span class="visually-hidden">Search clips</span>
  <input
    bind:this={input}
    type="search"
    role="combobox"
    aria-expanded="true"
    aria-controls={listId}
    aria-activedescendant={activeOptionId ?? undefined}
    aria-autocomplete="list"
    placeholder="Search clips and apps"
    spellcheck="false"
    autocomplete="off"
    {value}
    oninput={(event) => {
      oninput(event.currentTarget.value);
    }}
  />
  {#if busy}
    <span class="busy" title="Searching further">
      <Spinner />
    </span>
  {/if}
</label>

<style>
  .search {
    --icon-size: var(--size-icon);
    display: flex;
    flex: none;
    align-items: center;
    gap: var(--space-3);
    height: var(--size-search);
    padding: 0 var(--space-4);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-lg);
    background: var(--color-surface-sunken);
    color: var(--color-text-subtle);
    transition:
      border-color var(--duration-fast) var(--ease-standard),
      box-shadow var(--duration-fast) var(--ease-standard);
  }

  .search:focus-within {
    border-color: var(--color-accent);
    box-shadow: 0 0 0 var(--focus-ring-width) var(--color-accent-soft);
    color: var(--color-accent);
  }

  input {
    flex: 1;
    min-width: 0;
    height: 100%;
    border: none;
    outline: none;
    background: transparent;
    color: var(--color-text);
    font-size: var(--text-lg);
    user-select: text;
  }

  input::placeholder {
    color: var(--color-text-subtle);
  }

  .busy {
    display: inline-flex;
    color: var(--color-text-subtle);
  }

  /* The field's own clear button would duplicate Escape. */
  input::-webkit-search-cancel-button {
    display: none;
  }
</style>
