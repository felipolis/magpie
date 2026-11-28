import '../styles/base.css';

import { type Component, mount } from 'svelte';

const ROOT_ID = 'app';

/** Mounts a window's root component into the page's `#app` element. */
export function mountApp(root: Component): void {
  const target = document.getElementById(ROOT_ID);
  if (!target) {
    throw new Error(`The page has no #${ROOT_ID} element to mount into.`);
  }
  mount(root, { target });
}
