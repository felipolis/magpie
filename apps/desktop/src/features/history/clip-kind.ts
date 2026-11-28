import type { Component } from 'svelte';
import FileStack from '@lucide/svelte/icons/files';
import ImageIcon from '@lucide/svelte/icons/image';
import LinkIcon from '@lucide/svelte/icons/link';
import TextIcon from '@lucide/svelte/icons/type';

import type { ClipKind, ClipSummary } from '$lib/ipc/types';

interface KindPresentation {
  label: string;
  icon: Component;
}

const KINDS: Record<ClipKind, KindPresentation> = {
  text: { label: 'Text', icon: TextIcon },
  link: { label: 'Link', icon: LinkIcon },
  image: { label: 'Image', icon: ImageIcon },
  files: { label: 'Files', icon: FileStack },
};

export function kindPresentation(kind: ClipKind): KindPresentation {
  return KINDS[kind];
}

/** The single line that names a clip in lists. */
export function clipTitle(clip: ClipSummary): string {
  if (clip.kind === 'image') {
    return clip.image
      ? `Image · ${String(clip.image.width)} × ${String(clip.image.height)}`
      : 'Image';
  }
  return clip.summary;
}
