/**
 * Frees the disk of everything working on Magpie generates or downloads: builds, installed
 * dependencies, the AI models, the demo app's data and Tauri's cache, which other projects share
 * and fill again when they need it.
 *
 *   pnpm clean:all
 *
 * The script is not called `clean` because `pnpm ci` runs a script of that name before it
 * installs, and installing the dependencies must never delete the models.
 *
 * Only what is listed here is deleted. The clipboard history, Magpie's settings and `.env` files
 * stay, and so do the download caches of pnpm and Cargo, which every project uses.
 */
import { existsSync, readdirSync, readFileSync, renameSync, rmSync, statfsSync } from 'node:fs';
import { homedir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = fileURLToPath(new URL('../', import.meta.url));
const DESKTOP = join(ROOT, 'apps', 'desktop', 'src-tauri');

/** Folders that are generated wherever in the repository they appear. */
const GENERATED = new Set(['node_modules', 'target', 'dist', '.astro', '.wrangler']);

/** Where the app keeps its AI models, inside its local data folder. */
const MODELS_FOLDER = 'models';

const BYTES_PER_GB = 1024 ** 3;

function generatedIn(folder: string): string[] {
  return readdirSync(folder, { withFileTypes: true })
    .filter((entry) => entry.isDirectory() && entry.name !== '.git')
    .flatMap((entry) => {
      const path = join(folder, entry.name);
      return GENERATED.has(entry.name) ? [path] : generatedIn(path);
    });
}

/** The user's data, local data and cache folders, where Tauri's path API finds them. */
function userFolders(): { data: string; localData: string; cache: string } {
  const home = homedir();
  switch (process.platform) {
    case 'win32': {
      const local = process.env.LOCALAPPDATA ?? join(home, 'AppData', 'Local');
      return {
        data: process.env.APPDATA ?? join(home, 'AppData', 'Roaming'),
        localData: local,
        cache: local,
      };
    }
    case 'darwin': {
      const data = join(home, 'Library', 'Application Support');
      return { data, localData: data, cache: join(home, 'Library', 'Caches') };
    }
    default: {
      const data = process.env.XDG_DATA_HOME ?? join(home, '.local', 'share');
      return {
        data,
        localData: data,
        cache: process.env.XDG_CACHE_HOME ?? join(home, '.cache'),
      };
    }
  }
}

function identifierIn(config: string): string {
  return (JSON.parse(readFileSync(config, 'utf8')) as { identifier: string }).identifier;
}

function userData(): string[] {
  const { data, localData, cache } = userFolders();
  const app = identifierIn(join(DESKTOP, 'tauri.conf.json'));
  const demo = identifierIn(join(ROOT, 'tools', 'media', 'demo.tauri.conf.json'));
  return [
    // Never the whole folder: on macOS and Linux the history is in it too.
    join(localData, app, MODELS_FOLDER),
    // The demo's history is made up, so all of it goes.
    ...new Set([join(localData, demo), join(data, demo)]),
    join(cache, 'tauri'),
  ];
}

/**
 * Deletes a folder, whole or not at all: Windows refuses to rename one with a file in use, so a
 * Magpie left open never loses half of its models.
 */
function remove(folder: string): void {
  const doomed = `${folder}.deleting`;
  // Left behind when an earlier run was interrupted.
  rmSync(doomed, { recursive: true, force: true });
  if (existsSync(folder)) {
    renameSync(folder, doomed);
    rmSync(doomed, { recursive: true });
    console.log(`Deleted ${folder}`);
  }
}

function freeBytes(): number {
  const disk = statfsSync(ROOT);
  return disk.bavail * disk.bsize;
}

const before = freeBytes();
const failures: string[] = [];
for (const folder of [...generatedIn(ROOT), join(DESKTOP, 'gen'), ...userData()]) {
  try {
    remove(folder);
  } catch (error) {
    failures.push(`${folder}: ${error instanceof Error ? error.message : String(error)}`);
  }
}
console.log(`\nFreed ${((freeBytes() - before) / BYTES_PER_GB).toFixed(1)} GB.`);

if (failures.length > 0) {
  console.error(`\nCould not delete:\n${failures.map((failure) => `  ${failure}`).join('\n')}`);
  console.error('Close Magpie, its dev server and your editor, then run this again.');
  process.exitCode = 1;
}
