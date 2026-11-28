/** Conversions every text can go through in the compose panel. */
import ArrowDownAZ from '@lucide/svelte/icons/arrow-down-a-z';
import CaseLower from '@lucide/svelte/icons/case-lower';
import CaseSensitive from '@lucide/svelte/icons/case-sensitive';
import CaseUpper from '@lucide/svelte/icons/case-upper';
import ListOrdered from '@lucide/svelte/icons/list-ordered';
import TextWrap from '@lucide/svelte/icons/text-wrap';
import WandSparkles from '@lucide/svelte/icons/wand-sparkles';

import type { ConvertAction } from '$features/actions/actions';
import {
  joinLines,
  removeDuplicateLines,
  sortLines,
  tidySpaces,
  toLowerCase,
  toTitleCase,
  toUpperCase,
} from '$features/actions/convert/text';

export const TEXT_CONVERSIONS: readonly ConvertAction[] = [
  { kind: 'convert', id: 'upper', label: 'UPPERCASE', icon: CaseUpper, convert: toUpperCase },
  { kind: 'convert', id: 'lower', label: 'lowercase', icon: CaseLower, convert: toLowerCase },
  { kind: 'convert', id: 'title', label: 'Title Case', icon: CaseSensitive, convert: toTitleCase },
  { kind: 'convert', id: 'tidy', label: 'Tidy spaces', icon: WandSparkles, convert: tidySpaces },
  { kind: 'convert', id: 'one-line', label: 'One line', icon: TextWrap, convert: joinLines },
  { kind: 'convert', id: 'sort', label: 'Sort lines', icon: ArrowDownAZ, convert: sortLines },
  {
    kind: 'convert',
    id: 'dedupe',
    label: 'Remove repeated lines',
    icon: ListOrdered,
    convert: removeDuplicateLines,
  },
];
