/** Reveals `[data-reveal]` elements the first time they scroll into view. */

/** How much of an element must be visible before it rises in. */
const VISIBLE_SHARE = 0.15;

export function revealOnScroll(): void {
  const observer = new IntersectionObserver(
    (entries) => {
      for (const entry of entries) {
        if (entry.isIntersecting) {
          entry.target.classList.add('revealed');
          observer.unobserve(entry.target);
        }
      }
    },
    { threshold: VISIBLE_SHARE },
  );
  for (const element of document.querySelectorAll('[data-reveal]')) {
    observer.observe(element);
  }
}
