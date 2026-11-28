import { describe, expect, it } from 'vitest';

import { detectPlatform } from './platform';

const DESKTOP = { maxTouchPoints: 0 };

describe('detectPlatform', () => {
  it('prefers the client hint when the browser sends one', () => {
    expect(detectPlatform({ ...DESKTOP, userAgent: 'Mozilla/5.0', platform: 'Windows' })).toBe(
      'windows',
    );
  });

  it.each([
    ['Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/130.0', 'windows'],
    ['Mozilla/5.0 (Macintosh; Intel Mac OS X 14_5) AppleWebKit/605.1.15 Safari/605.1', 'mac'],
    ['Mozilla/5.0 (X11; Linux x86_64; rv:131.0) Gecko/20100101 Firefox/131.0', 'linux'],
  ] as const)('recognises %s', (userAgent, platform) => {
    expect(detectPlatform({ ...DESKTOP, userAgent })).toBe(platform);
  });

  it.each([
    'Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 Mobile Safari/537.36',
    'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 Mobile/15E148',
    'Mozilla/5.0 (X11; CrOS x86_64 15917.71.0) AppleWebKit/537.36 Chrome/130.0',
  ])('offers no installer on %s', (userAgent) => {
    expect(detectPlatform({ ...DESKTOP, userAgent })).toBeNull();
  });

  it('tells an iPad, which says it is a Mac, by its touch screen', () => {
    const iPad =
      'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 Safari/605.1';
    expect(detectPlatform({ userAgent: iPad, maxTouchPoints: 5 })).toBeNull();
  });
});
