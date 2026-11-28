import type { Component } from 'svelte';
import ClipboardPaste from '@lucide/svelte/icons/clipboard-paste';
import Copy from '@lucide/svelte/icons/copy';

import type { PickAction } from '$lib/ipc/types';

interface PickActionPresentation {
  label: string;
  icon: Component;
}

const PICK_ACTIONS: Record<PickAction, PickActionPresentation> = {
  paste: { label: 'Paste', icon: ClipboardPaste },
  copy: { label: 'Copy', icon: Copy },
};

/** How an action for picking a clip is named and drawn. */
export function pickActionPresentation(action: PickAction): PickActionPresentation {
  return PICK_ACTIONS[action];
}
