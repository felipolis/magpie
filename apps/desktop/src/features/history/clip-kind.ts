import type { Component } from 'svelte';
import FileStack from '@lucide/svelte/icons/files';
import ImageIcon from '@lucide/svelte/icons/image';
import LinkIcon from '@lucide/svelte/icons/link';
import Lock from '@lucide/svelte/icons/lock';
import TextIcon from '@lucide/svelte/icons/type';

import type { ClipKind, ClipSummary } from '$lib/ipc/types';
import { contentPresentation, secretName } from '$features/actions/content-types';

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

/** The tint a clip is drawn in: its kind's colors, or the quiet ones of secrets. */
export type ClipTint = ClipKind | 'secret';

export interface ClipLabel extends KindPresentation {
  tint: ClipTint;
}

/** How a clip is named and drawn: a secret, a recognised type or its kind. */
export function clipLabel(clip: ClipSummary): ClipLabel {
  if (clip.sensitive) {
    return { label: 'Secret', icon: Lock, tint: 'secret' };
  }
  if (clip.contentType) {
    return { ...contentPresentation(clip.contentType), tint: clip.kind };
  }
  return { ...KINDS[clip.kind], tint: clip.kind };
}

/** The single line that names a clip in lists. Secrets are named, never shown. */
export function clipTitle(clip: ClipSummary): string {
  if (clip.sensitive) {
    return `Hidden ${secretName(clip.sensitive)}`;
  }
  if (clip.kind === 'image') {
    return clip.image
      ? `Image · ${String(clip.image.width)} × ${String(clip.image.height)}`
      : 'Image';
  }
  return clip.summary;
}
