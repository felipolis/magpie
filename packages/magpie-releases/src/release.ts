/** A release as GitHub's REST API describes it, and how to read one. */

/** The parts of GitHub's release payload Magpie reads. */
export interface Release {
  tag_name: string;
  html_url: string;
  /** The release notes, in Markdown. */
  body?: string | null;
  assets: readonly ReleaseAsset[];
}

export interface ReleaseAsset {
  name: string;
  size: number;
  browser_download_url: string;
}

/** "v0.2.0" becomes "0.2.0". */
export function versionOf(release: Release): string {
  return release.tag_name.replace(/^v/, '');
}

/**
 * Checks that a payload is a release.
 *
 * @throws when it is something else, such as an error message.
 */
export function parseRelease(value: unknown): Release {
  const release = value as Partial<Release> | null;
  if (
    typeof release !== 'object' ||
    release === null ||
    typeof release.tag_name !== 'string' ||
    typeof release.html_url !== 'string' ||
    !Array.isArray(release.assets)
  ) {
    throw new Error('GitHub sent a release in an unexpected shape.');
  }
  return release as Release;
}

/**
 * Fetches the latest published release.
 *
 * @throws when GitHub cannot be reached or answers with something else.
 */
export async function fetchLatestRelease(
  url: string,
  fetchImpl: typeof fetch = fetch,
): Promise<Release> {
  const response = await fetchImpl(url, { headers: { Accept: 'application/vnd.github+json' } });
  if (!response.ok) {
    throw new Error(`GitHub answered ${String(response.status)} for the latest release.`);
  }
  return parseRelease(await response.json());
}
