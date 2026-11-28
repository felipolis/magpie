/**
 * The "Which file do I download?" guide at the top of every release's notes:
 * GitHub lists release files by their technical names only, so the guide
 * says, in plain words, which one each system needs.
 */
import { formatSize, type Installer } from './installers.ts';

/** Fences the guide, so writing it again replaces it instead of stacking up. */
const START = '<!-- download-guide -->';
const END = '<!-- /download-guide -->';

export interface GuideLinks {
  /** Where the first-launch steps are explained. */
  installHelp: string;
  /** The website, which picks the right file by itself; left out until it is online. */
  site?: string | undefined;
}

/** The guide for these installers, in Markdown. */
export function downloadGuide(installers: readonly Installer[], links: GuideLinks): string {
  const rows = installers.map(
    (installer) =>
      `| ${installer.system} | [${installer.fileName}](${installer.url}) | ${formatSize(installer.size)} |`,
  );
  const notes = [
    `The installers are not signed yet, so the first launch needs one extra step: see [Install](${links.installHelp}).`,
    ...(links.site
      ? [`Not sure which one you need? [The website](${links.site}) picks it for you.`]
      : []),
    'You do not need the other files: they are for automatic updates and the source code.',
  ];
  return [
    START,
    '## Which file do I download?',
    '',
    '| Your system | Download | Size |',
    '| --- | --- | --- |',
    ...rows,
    '',
    ...notes.flatMap((note) => [note, '']),
    END,
  ].join('\n');
}

/** Release notes that start with the guide, replacing any earlier one. */
export function withDownloadGuide(notes: string, guide: string): string {
  const start = notes.indexOf(START);
  const end = notes.indexOf(END);
  const rest =
    start !== -1 && end > start ? notes.slice(0, start) + notes.slice(end + END.length) : notes;
  return `${guide}\n\n${rest.trim()}`.trimEnd() + '\n';
}
