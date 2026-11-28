import { describe, expect, it } from 'vitest';

import { RELEASE } from './fixtures.ts';
import { downloadGuide, withDownloadGuide } from './guide.ts';
import { installersOf } from './installers.ts';

const LINKS = { installHelp: 'https://github.com/felipolis/magpie#install' };

describe('downloadGuide', () => {
  const guide = downloadGuide(installersOf(RELEASE), LINKS);

  it('names, in plain words, the system each installer is for', () => {
    expect(guide).toContain(
      '| macOS, Apple silicon and Intel | [Magpie_0.3.0_universal.dmg](https://github.com/felipolis/magpie/releases/download/v0.3.0/Magpie_0.3.0_universal.dmg) | 4.8 MB |',
    );
    expect(guide).toContain('| Ubuntu, Debian, Linux Mint | [Magpie_0.3.0_amd64.deb]');
  });

  it('lists only installers', () => {
    expect(guide).not.toContain('.tar.gz');
  });

  it('points at the first-launch steps', () => {
    expect(guide).toContain('[Install](https://github.com/felipolis/magpie#install)');
  });

  it('mentions the website only once it has an address', () => {
    expect(guide).not.toContain('website');
    expect(downloadGuide([], { ...LINKS, site: 'https://magpie.example' })).toContain(
      '[The website](https://magpie.example)',
    );
  });
});

describe('withDownloadGuide', () => {
  const notes = RELEASE.body ?? '';

  it('puts the guide above the release notes', () => {
    expect(withDownloadGuide(notes, 'GUIDE')).toBe(`GUIDE\n\n${notes}\n`);
  });

  it('replaces an earlier guide instead of adding a second one', () => {
    const guide = downloadGuide(installersOf(RELEASE), LINKS);
    const once = withDownloadGuide(notes, guide);
    expect(withDownloadGuide(once, guide)).toBe(once);
  });
});
