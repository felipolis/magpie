import type { ClipId, ClipSummary } from '$lib/ipc/types';

/**
 * How much a better place counts in reciprocal rank fusion: each list adds
 * 1 / (RANK_OFFSET + place) to a clip's score. 60 is the value the method was
 * published with; it keeps one list's first places from drowning the others'.
 */
const RANK_OFFSET = 60;

interface Ranked {
  clip: ClipSummary;
  score: number;
  /** The clip's place in each list it is in, by list; missing from the rest. */
  places: Map<number, number>;
}

/**
 * Merges ranked lists of clips into one, by reciprocal rank fusion: the
 * clips that match a search word for word (most recent first), those related
 * to it by meaning (closest first), and those that match its English
 * translation (most recent first). A clip found in more lists rises to the
 * top; otherwise the lists take turns, and a tie goes to the clip placed
 * better in an earlier list: how close a clip is in meaning says more than
 * how recent a translated match is. Each list keeps its own order, so literal
 * matches stay newest first among themselves.
 */
export function fuseResults(...lists: readonly (readonly ClipSummary[])[]): ClipSummary[] {
  const ranked = new Map<ClipId, Ranked>();
  lists.forEach((list, which) => {
    list.forEach((clip, place) => {
      const found = ranked.get(clip.id) ?? { clip, score: 0, places: new Map() };
      found.score += 1 / (RANK_OFFSET + place + 1);
      found.places.set(which, place);
      ranked.set(clip.id, found);
    });
  });
  return [...ranked.values()].sort(byScoreThenPlace(lists.length)).map(({ clip }) => clip);
}

/** Higher scores first; at a tie, the clip placed better in an earlier list. */
function byScoreThenPlace(lists: number): (first: Ranked, second: Ranked) => number {
  return (first, second) => {
    if (first.score !== second.score) {
      return second.score - first.score;
    }
    for (let which = 0; which < lists; which++) {
      const a = first.places.get(which) ?? Number.MAX_SAFE_INTEGER;
      const b = second.places.get(which) ?? Number.MAX_SAFE_INTEGER;
      if (a !== b) {
        return a - b;
      }
    }
    return 0;
  };
}
