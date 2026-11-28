/**
 * What each file of a release is, and who it is for. The website and the
 * download guide in the release notes both read this list, so they always
 * describe the files the same way.
 */
import type { Release } from './release.ts';

export type Platform = 'windows' | 'mac' | 'linux';

export interface Installer {
  platform: Platform;
  /** What the file is, under its platform's name: "MSI package", "AppImage". */
  label: string;
  /** Who should download it, on its own: "Ubuntu, Debian, Linux Mint". */
  system: string;
  /** The file type, shown beside the label. */
  format: string;
  fileName: string;
  url: string;
  size: number;
}

interface InstallerKind {
  platform: Platform;
  label: string;
  system: string;
  format: string;
  /** Matches the file names the release workflow (tauri-action) uploads. */
  pattern: RegExp;
}

/** Every installer the release builds, the recommended one first per platform. */
const KINDS: readonly InstallerKind[] = [
  {
    platform: 'windows',
    label: 'Installer',
    system: 'Windows 10 or 11',
    format: '.exe',
    pattern: /_x64-setup\.exe$/,
  },
  {
    platform: 'windows',
    label: 'MSI package',
    system: 'Windows, installed by IT on many PCs',
    format: '.msi',
    pattern: /_x64_[\w-]+\.msi$/,
  },
  // One universal app runs on Apple silicon and Intel Macs alike.
  {
    platform: 'mac',
    label: 'Apple silicon and Intel',
    system: 'macOS, Apple silicon and Intel',
    format: '.dmg',
    pattern: /_universal\.dmg$/,
  },
  {
    platform: 'linux',
    label: 'AppImage',
    system: 'Any Linux distribution, as a single file',
    format: '.AppImage',
    pattern: /_amd64\.AppImage$/,
  },
  {
    platform: 'linux',
    label: 'Debian, Ubuntu',
    system: 'Ubuntu, Debian, Linux Mint',
    format: '.deb',
    pattern: /_amd64\.deb$/,
  },
  {
    platform: 'linux',
    label: 'Fedora, openSUSE',
    system: 'Fedora, openSUSE',
    format: '.rpm',
    pattern: /\.x86_64\.rpm$/,
  },
];

/** The release's installers, in the order of `KINDS`. */
export function installersOf(release: Release): Installer[] {
  return KINDS.flatMap(({ pattern, ...kind }) => {
    const asset = release.assets.find((candidate) => pattern.test(candidate.name));
    return asset
      ? [{ ...kind, fileName: asset.name, url: asset.browser_download_url, size: asset.size }]
      : [];
  });
}

/** The installer to offer first on a platform. */
export function recommendedInstaller(
  installers: readonly Installer[],
  platform: Platform,
): Installer | undefined {
  return installers.find((installer) => installer.platform === platform);
}

const BYTES_PER_MEGABYTE = 1024 * 1024;

/** A file size the way download buttons show it: "2.9 MB", "80 MB". */
export function formatSize(bytes: number): string {
  const megabytes = bytes / BYTES_PER_MEGABYTE;
  return `${megabytes < 10 ? megabytes.toFixed(1) : Math.round(megabytes).toString()} MB`;
}
