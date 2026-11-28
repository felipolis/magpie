/**
 * Points the download buttons and the platform lists at the installers of
 * the latest release. The page works without it: every link then opens the
 * latest release on GitHub.
 */
import {
  fetchLatestRelease,
  formatSize,
  type Installer,
  installersOf,
  type Platform,
  recommendedInstaller,
  type Release,
  versionOf,
} from '@magpie/releases';

import { LATEST_RELEASE_API } from '../site';

import { currentSystem, detectPlatform, PLATFORM_NAMES } from './platform';

/** Where visitors on a phone are sent: the section listing every system. */
const ALL_PLATFORMS_ANCHOR = '#download';

let latest: Promise<Release> | undefined;

/** One request per page, however many components ask. */
function latestRelease(): Promise<Release> {
  latest ??= fetchLatestRelease(LATEST_RELEASE_API);
  return latest;
}

function showPlatformIcon(button: HTMLElement, platform: Platform | null): void {
  for (const icon of button.querySelectorAll<HTMLElement>('[data-platform-icon]')) {
    icon.hidden = icon.dataset.platformIcon !== (platform ?? 'none');
  }
}

function setText(root: ParentNode, selector: string, text: string): void {
  const element = root.querySelector(selector);
  if (element) {
    element.textContent = text;
  }
}

function prepareButton(button: HTMLAnchorElement, platform: Platform | null): void {
  showPlatformIcon(button, platform);
  if (platform) {
    setText(button, '[data-download-label]', `Download for ${PLATFORM_NAMES[platform]}`);
  } else {
    button.href = ALL_PLATFORMS_ANCHOR;
    setText(button, '[data-download-label]', 'Get Magpie for your computer');
    setText(button, '[data-download-detail]', 'For Windows, macOS and Linux');
  }
}

function completeButton(button: HTMLAnchorElement, installer: Installer, version: string): void {
  button.href = installer.url;
  setText(button, '[data-download-detail]', `v${version} · ${formatSize(installer.size)}`);
}

function installerLink(installer: Installer): HTMLLIElement {
  const item = document.createElement('li');
  const link = document.createElement('a');
  link.href = installer.url;
  const label = document.createElement('span');
  label.textContent = installer.label;
  const details = document.createElement('span');
  details.className = 'installer-details';
  details.textContent = `${installer.format} · ${formatSize(installer.size)}`;
  link.append(label, details);
  item.append(link);
  return item;
}

function fillPlatformLists(installers: readonly Installer[]): void {
  for (const list of document.querySelectorAll<HTMLElement>('[data-installers]')) {
    const platform = list.dataset.installers;
    const links = installers.filter((installer) => installer.platform === platform);
    if (links.length > 0) {
      list.replaceChildren(...links.map(installerLink));
    }
  }
}

export async function wireDownloads(): Promise<void> {
  const platform = detectPlatform(currentSystem());
  const buttons = [...document.querySelectorAll<HTMLAnchorElement>('[data-download]')];
  for (const button of buttons) {
    prepareButton(button, platform);
  }
  for (const card of document.querySelectorAll<HTMLElement>('[data-platform-card]')) {
    card.toggleAttribute('data-current', card.dataset.platformCard === platform);
  }

  let release: Release;
  try {
    release = await latestRelease();
  } catch {
    // GitHub is unreachable or rate-limited: the release page links stay.
    return;
  }
  const version = versionOf(release);
  const installers = installersOf(release);
  for (const element of document.querySelectorAll('[data-latest-version]')) {
    element.textContent = `v${version}`;
  }
  fillPlatformLists(installers);
  const installer = platform ? recommendedInstaller(installers, platform) : undefined;
  if (installer) {
    for (const button of buttons) {
      completeButton(button, installer, version);
    }
  }
}
