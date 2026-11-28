import { describe, expect, it } from 'vitest';

import { DOWNLOADS, RELEASE } from './fixtures.ts';
import { formatSize, installersOf, recommendedInstaller } from './installers.ts';

describe('installersOf', () => {
  it('finds every installer, the recommended one first for each platform', () => {
    expect(installersOf(RELEASE).map(({ platform, format }) => `${platform} ${format}`)).toEqual([
      'windows .exe',
      'windows .msi',
      'mac .dmg',
      'linux .AppImage',
      'linux .deb',
      'linux .rpm',
    ]);
  });

  it('leaves out the updater archives', () => {
    expect(installersOf(RELEASE).some(({ fileName }) => fileName.endsWith('.tar.gz'))).toBe(false);
  });

  it('offers the universal app on a Mac', () => {
    expect(recommendedInstaller(installersOf(RELEASE), 'mac')?.url).toBe(
      `${DOWNLOADS}/Magpie_0.3.0_universal.dmg`,
    );
  });

  it('skips installers a release does not have', () => {
    const windowsOnly = {
      ...RELEASE,
      assets: RELEASE.assets.filter(({ name }) => name.endsWith('.exe')),
    };
    expect(recommendedInstaller(installersOf(windowsOnly), 'linux')).toBeUndefined();
  });
});

describe('formatSize', () => {
  it.each([
    [3_023_433, '2.9 MB'],
    [83_417_592, '80 MB'],
  ])('shows %i bytes as %s', (bytes, shown) => {
    expect(formatSize(bytes)).toBe(shown);
  });
});
