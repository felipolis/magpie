import type { ClipFilter } from '$lib/ipc/types';

export interface FilterOption {
  value: ClipFilter;
  label: string;
}

/** The filters, in the order shown and bound to ⌘/Ctrl + 1…6. */
export const FILTERS: readonly FilterOption[] = [
  { value: 'all', label: 'All' },
  { value: 'text', label: 'Text' },
  { value: 'links', label: 'Links' },
  { value: 'images', label: 'Images' },
  { value: 'files', label: 'Files' },
  { value: 'pinned', label: 'Pinned' },
];
