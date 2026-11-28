/** Web addresses without the parameters that only exist to track people. */

/** Parameters ad and social platforms add to follow a click. */
const TRACKING_PARAMETERS = new Set([
  'fbclid',
  'gclid',
  'dclid',
  'gbraid',
  'wbraid',
  'msclkid',
  'mc_cid',
  'mc_eid',
  'igshid',
  'yclid',
  'twclid',
  '_hsenc',
  '_hsmi',
]);

function isTracking(name: string): boolean {
  return name.startsWith('utm_') || TRACKING_PARAMETERS.has(name);
}

/** Whether the address carries tracking parameters worth removing. */
export function hasTracking(url: string): boolean {
  try {
    return [...new URL(url.trim()).searchParams.keys()].some(isTracking);
  } catch {
    return false;
  }
}

export function stripTracking(url: string): string {
  const parsed = new URL(url.trim());
  for (const name of [...parsed.searchParams.keys()]) {
    if (isTracking(name)) {
      parsed.searchParams.delete(name);
    }
  }
  return parsed.toString();
}
