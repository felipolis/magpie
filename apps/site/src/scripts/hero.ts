/**
 * The hero's little story: every few seconds the magpie pecks at one of the
 * clips around it. It only plays while the hero is on screen.
 */
import { collect } from './magpie';

/** Time between two pecks, in milliseconds. */
const PECK_INTERVAL = 3400;
/** How long the pecked clip stays lifted, in milliseconds. */
const PICKED_DURATION = 1200;

export function animateCollection(): void {
  const stage = document.querySelector<HTMLElement>('[data-hero-stage]');
  const clips = stage ? [...stage.querySelectorAll<HTMLElement>('.clips li')] : [];
  if (!stage || clips.length === 0) {
    return;
  }

  let next = 0;
  let timer: ReturnType<typeof setInterval> | undefined;

  const peck = (): void => {
    const clip = clips[next % clips.length];
    next += 1;
    if (!clip) {
      return;
    }
    clip.classList.add('picked');
    collect();
    setTimeout(() => {
      clip.classList.remove('picked');
    }, PICKED_DURATION);
  };

  new IntersectionObserver(([entry]) => {
    clearInterval(timer);
    timer = entry?.isIntersecting ? setInterval(peck, PECK_INTERVAL) : undefined;
  }).observe(stage);
}
