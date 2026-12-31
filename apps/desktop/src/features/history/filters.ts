import type { Component } from 'svelte';
import FileStack from '@lucide/svelte/icons/files';
import ImageIcon from '@lucide/svelte/icons/image';
import Layers from '@lucide/svelte/icons/layers';
import LinkIcon from '@lucide/svelte/icons/link';
import Pin from '@lucide/svelte/icons/pin';
import TextIcon from '@lucide/svelte/icons/type';

import type { ClipFilter, ClipKind } from '$lib/ipc/types';

export interface FilterOption {
  value: ClipFilter;
  label: string;
  icon: Component;
  /** The colors it is drawn in, as `data-kind`; none for every kind at once. */
  tint: ClipKind | 'pinned' | undefined;
}

/** The filters, in the order shown and bound to ⌘/Ctrl + 1…6. */
export const FILTERS: readonly FilterOption[] = [
  { value: 'all', label: 'All', icon: Layers, tint: undefined },
  { value: 'text', label: 'Text', icon: TextIcon, tint: 'text' },
  { value: 'links', label: 'Links', icon: LinkIcon, tint: 'link' },
  { value: 'images', label: 'Images', icon: ImageIcon, tint: 'image' },
  { value: 'files', label: 'Files', icon: FileStack, tint: 'files' },
  { value: 'pinned', label: 'Pinned', icon: Pin, tint: 'pinned' },
];
