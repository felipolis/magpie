/** What the assistant can do to a text in the compose panel. */
import Briefcase from '@lucide/svelte/icons/briefcase';
import Languages from '@lucide/svelte/icons/languages';
import ListCollapse from '@lucide/svelte/icons/list-collapse';
import Minimize2 from '@lucide/svelte/icons/minimize-2';
import MessageCircleHeart from '@lucide/svelte/icons/message-circle-heart';
import SpellCheck from '@lucide/svelte/icons/spell-check';
import type { Component } from 'svelte';

export interface AssistantAction {
  id: string;
  label: string;
  icon: Component;
  /** What the assistant is told to do, in its own words. */
  instruction: string;
}

export const ASSISTANT_ACTIONS: readonly AssistantAction[] = [
  {
    id: 'fix',
    label: 'Fix writing',
    icon: SpellCheck,
    instruction: 'Fix spelling, grammar and punctuation. Change nothing else.',
  },
  {
    id: 'formal',
    label: 'Formal',
    icon: Briefcase,
    instruction: 'Make it more formal and polished.',
  },
  {
    id: 'friendly',
    label: 'Friendly',
    icon: MessageCircleHeart,
    instruction: 'Make it friendlier and more casual.',
  },
  {
    id: 'shorter',
    label: 'Shorter',
    icon: Minimize2,
    instruction: 'Make it shorter, keeping what it says.',
  },
  {
    id: 'summary',
    label: 'Summary',
    icon: ListCollapse,
    instruction: 'Summarize it in a few short sentences.',
  },
  {
    id: 'english',
    label: 'English',
    icon: Languages,
    instruction: 'Translate the whole text to English, greetings included.',
  },
  {
    id: 'portuguese',
    label: 'Portuguese',
    icon: Languages,
    instruction: 'Translate the whole text to Brazilian Portuguese, greetings included.',
  },
  {
    id: 'spanish',
    label: 'Spanish',
    icon: Languages,
    instruction: 'Translate the whole text to Spanish, greetings included.',
  },
];
