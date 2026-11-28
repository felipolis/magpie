/** Changes that make sense for any text: case, spacing and lines. */

export function toUpperCase(text: string): string {
  return text.toLocaleUpperCase();
}

export function toLowerCase(text: string): string {
  return text.toLocaleLowerCase();
}

/** Every word starting with a capital letter. */
export function toTitleCase(text: string): string {
  return text
    .toLocaleLowerCase()
    .replace(
      /(^|[\s\-–—(["'])(\p{L})/gu,
      (_, before: string, letter: string) => before + letter.toLocaleUpperCase(),
    );
}

/** Single spaces between words, no spaces at line ends, no blank runs of lines. */
export function tidySpaces(text: string): string {
  return text
    .split('\n')
    .map((line) => line.replace(/[ \t]+/g, ' ').trim())
    .join('\n')
    .replace(/\n{3,}/g, '\n\n')
    .trim();
}

/** Everything on one line, as when pasting into a single-line field. */
export function joinLines(text: string): string {
  return text
    .split(/\s*\n\s*/)
    .filter((line) => line !== '')
    .join(' ');
}

export function sortLines(text: string): string {
  return text
    .split('\n')
    .sort((a, b) => a.localeCompare(b))
    .join('\n');
}

export function removeDuplicateLines(text: string): string {
  return [...new Set(text.split('\n'))].join('\n');
}
