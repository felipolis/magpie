/** The gallery's toggles: which window to show, and in which theme. */

function bindToggle(stage: HTMLElement, attribute: 'view' | 'theme'): void {
  const buttons = document.querySelectorAll<HTMLButtonElement>(`[data-gallery-${attribute}]`);
  for (const button of buttons) {
    button.addEventListener('click', () => {
      const value = button.getAttribute(`data-gallery-${attribute}`) ?? '';
      stage.dataset[attribute] = value;
      for (const other of buttons) {
        other.setAttribute('aria-pressed', String(other === button));
      }
    });
  }
}

export function runGallery(): void {
  const stage = document.querySelector<HTMLElement>('[data-gallery]');
  if (stage) {
    bindToggle(stage, 'view');
    bindToggle(stage, 'theme');
  }
}
