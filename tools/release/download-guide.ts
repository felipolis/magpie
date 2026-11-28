/**
 * Writes the "Which file do I download?" guide at the top of a draft
 * release, once its installers are uploaded and before it is published.
 *
 *   node tools/release/download-guide.ts
 *
 * Reads GITHUB_REPOSITORY ("owner/name"), GH_TOKEN and RELEASE_ID from the
 * environment, and SITE_URL when the website is online.
 */
import {
  downloadGuide,
  installersOf,
  parseRelease,
  withDownloadGuide,
} from '../../packages/magpie-releases/src/index.ts';

const API = 'https://api.github.com';

function required(name: string): string {
  const value = process.env[name];
  if (!value) {
    throw new Error(`${name} is not set.`);
  }
  return value;
}

const repository = required('GITHUB_REPOSITORY');
const releaseUrl = `${API}/repos/${repository}/releases/${required('RELEASE_ID')}`;
const headers = {
  Accept: 'application/vnd.github+json',
  Authorization: `Bearer ${required('GH_TOKEN')}`,
  'X-GitHub-Api-Version': '2022-11-28',
};

const response = await fetch(releaseUrl, { headers });
if (!response.ok) {
  throw new Error(`GitHub answered ${String(response.status)} for the release.`);
}
const release = parseRelease(await response.json());

// A draft's download links change when it is published; the tag's do not.
const downloads = `https://github.com/${repository}/releases/download/${encodeURIComponent(release.tag_name)}`;
const installers = installersOf({
  ...release,
  assets: release.assets.map((asset) => ({
    ...asset,
    browser_download_url: `${downloads}/${encodeURIComponent(asset.name)}`,
  })),
});
if (installers.length === 0) {
  throw new Error(`Release ${release.tag_name} has no installers to describe.`);
}

const guide = downloadGuide(installers, {
  installHelp: `https://github.com/${repository}#install`,
  // An unset repository variable arrives empty, which the guide skips too.
  site: process.env.SITE_URL,
});
const update = await fetch(releaseUrl, {
  method: 'PATCH',
  headers,
  // GitHub detaches a draft from its tag when it is edited without one, and
  // then publishes it under an "untagged-…" tag: the tag goes along.
  body: JSON.stringify({
    tag_name: release.tag_name,
    body: withDownloadGuide(release.body ?? '', guide),
  }),
});
if (!update.ok) {
  throw new Error(`GitHub answered ${String(update.status)} when writing the guide.`);
}
console.log(
  `Wrote the download guide for ${release.tag_name}: ${String(installers.length)} files.`,
);
