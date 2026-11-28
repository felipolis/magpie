/**
 * Drives every `[data-magpie]` bird on the page with the same state machine
 * as the desktop widget. Other scripts make the birds peck by dispatching a
 * `magpie:collect` event on `document`.
 */
import { Magpie } from '@magpie/sprite';

export const COLLECT_EVENT = 'magpie:collect';

/** Makes the magpies on the page peck, as if they collected a copy. */
export function collect(): void {
  document.dispatchEvent(new Event(COLLECT_EVENT));
}

function bringToLife(element: HTMLElement): void {
  let collected = 0;
  const bird = new Magpie((state) => {
    element.dataset.pose = state.pose;
    if (state.collected !== collected) {
      collected = state.collected;
      // Restart the sparkle, even if the previous one is still playing:
      // reading the layout between removing and adding the class replays it.
      element.classList.remove('sparkling');
      element.getBoundingClientRect();
      element.classList.add('sparkling');
    }
  });
  bird.start();
  if ('interactive' in element.dataset) {
    element.addEventListener('click', () => {
      bird.clicked();
    });
  }
  document.addEventListener(COLLECT_EVENT, () => {
    bird.collect();
  });
}

export function bringMagpiesToLife(): void {
  for (const element of document.querySelectorAll<HTMLElement>('[data-magpie]')) {
    bringToLife(element);
  }
}
