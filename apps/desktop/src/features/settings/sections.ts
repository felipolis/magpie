import type { Component } from 'svelte';
import Heart from '@lucide/svelte/icons/heart';
import Layers from '@lucide/svelte/icons/layers';
import ShieldCheck from '@lucide/svelte/icons/shield-check';
import SlidersHorizontal from '@lucide/svelte/icons/sliders-horizontal';
import Sparkles from '@lucide/svelte/icons/sparkles';

import brightIdea from '$brand/scenes/bright-idea.webp';
import guarding from '$brand/scenes/guarding.webp';
import heart from '$brand/scenes/heart.webp';
import treasure from '$brand/scenes/treasure.webp';
import waving from '$brand/scenes/waving.webp';
import type { Tone } from '$lib/ui/tone';

export type SectionId = 'general' | 'history' | 'privacy' | 'ai' | 'about';

/** A page of the settings: its tab, and the banner that opens it. */
export interface SettingsPage {
  id: SectionId;
  /** The short name on its tab. */
  tab: string;
  icon: Component;
  title: string;
  summary: string;
  scene: string;
  tone: Tone;
}

/** The pages, in the order of their tabs. */
export const PAGES: readonly SettingsPage[] = [
  {
    id: 'general',
    tab: 'General',
    icon: SlidersHorizontal,
    title: 'Make it yours',
    summary: 'How Magpie opens, pastes and looks.',
    scene: waving,
    tone: 'sky',
  },
  {
    id: 'history',
    tab: 'History',
    icon: Layers,
    title: 'Your treasure',
    summary: 'How much Magpie keeps, and for how long.',
    scene: treasure,
    tone: 'butter',
  },
  {
    id: 'privacy',
    tab: 'Privacy',
    icon: ShieldCheck,
    title: 'Safe in the nest',
    summary: 'What you copy stays on this computer.',
    scene: guarding,
    tone: 'lilac',
  },
  {
    id: 'ai',
    tab: 'Local AI',
    icon: Sparkles,
    title: 'A brighter bird',
    summary: 'Smarter search and writing, all on this computer.',
    scene: brightIdea,
    tone: 'mint',
  },
  {
    id: 'about',
    tab: 'About',
    icon: Heart,
    title: 'Made with care',
    summary: 'Free, open source and always up to date.',
    scene: heart,
    tone: 'peach',
  },
];
