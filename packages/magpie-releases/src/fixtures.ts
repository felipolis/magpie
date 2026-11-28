/** A release like the ones the release workflow publishes, for the tests. */
import type { Release } from './release.ts';

export const DOWNLOADS = 'https://github.com/felipolis/magpie/releases/download/v0.3.0';

export const RELEASE: Release = {
  tag_name: 'v0.3.0',
  html_url: 'https://github.com/felipolis/magpie/releases/tag/v0.3.0',
  body: '## 0.3.0\n\n### Features\n\n* paste straight into the app you were using',
  assets: [
    'Magpie-0.3.0-1.x86_64.rpm',
    'Magpie_0.3.0_amd64.AppImage',
    'Magpie_0.3.0_amd64.deb',
    'Magpie_0.3.0_universal.app.tar.gz',
    'Magpie_0.3.0_universal.dmg',
    'Magpie_0.3.0_x64-setup.exe',
    'Magpie_0.3.0_x64_en-US.msi',
  ].map((name, index) => ({
    name,
    size: (index + 1) * 1_000_000,
    browser_download_url: `${DOWNLOADS}/${name}`,
  })),
};
