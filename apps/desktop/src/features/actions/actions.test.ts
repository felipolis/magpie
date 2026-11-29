import { describe, expect, it, vi } from 'vitest';

import type { ClipDetail, ContentType } from '$lib/ipc/types';

import { clipActions } from './actions';

const commands = vi.hoisted(() => ({
  openUrl: vi.fn(() => Promise.resolve()),
  revealPath: vi.fn(() => Promise.resolve()),
}));
vi.mock('$lib/ipc/commands', () => commands);

function clip(
  text: string,
  contentType: ContentType | null,
  kind: ClipDetail['kind'] = 'text',
): ClipDetail {
  return {
    id: 1,
    kind,
    contentType,
    sensitive: null,
    summary: text,
    hasFormatting: false,
    image: null,
    fileCount: 0,
    source: null,
    pinned: false,
    createdAt: 0,
    copiedAt: 0,
    copyCount: 1,
    sizeBytes: text.length,
    text,
    textTruncated: false,
    html: null,
    files: [],
    imageText: null,
    imageDescription: null,
  };
}

function ids(detail: ClipDetail): string[] {
  return clipActions(detail).map((action) => action.id);
}

describe('clipActions', () => {
  it('offers conversions for what the clip is', () => {
    expect(ids(clip('#1fa39a', 'color'))).toEqual(['as-hex', 'as-rgb', 'as-hsl']);
    expect(ids(clip('{"a":1}', 'json'))).toEqual(['format-json', 'minify-json']);
    expect(ids(clip('2 + 2', 'math'))).toEqual(['result']);
  });

  it('converts the text', () => {
    const [result] = clipActions(clip('12*3,5 + 10', 'math'));
    expect(result?.kind === 'convert' ? result.convert('12*3,5 + 10') : null).toBe('52');
  });

  it('opens links, and offers to drop tracking only when there is some', () => {
    expect(ids(clip('https://example.com/?utm_source=x', null, 'link'))).toEqual([
      'open-link',
      'strip-tracking',
    ]);
    expect(ids(clip('https://example.com/', null, 'link'))).toEqual(['open-link']);
  });

  it('opens what the clip points at through the app', async () => {
    const [track] = clipActions(clip('aa123456789br', 'tracking'));
    if (track?.kind === 'open') {
      await track.open();
    }
    expect(commands.openUrl).toHaveBeenCalledWith(
      'https://rastreamento.correios.com.br/app/index.php?objetos=AA123456789BR',
    );
  });

  it('offers the text read from an image', () => {
    const image = { ...clip('', null, 'image'), text: null, imageText: 'Boarding pass' };
    const [action] = clipActions(image);
    expect(action?.kind === 'convert' ? action.convert('') : null).toBe('Boarding pass');
    expect(ids({ ...image, imageText: null })).toEqual([]);
  });

  it('offers WhatsApp only for numbers with a country code', () => {
    expect(ids(clip('+55 11 98765-4321', 'phone'))).toEqual(['call', 'whatsapp']);
    expect(ids(clip('(11) 98765-4321', 'phone'))).toEqual(['call']);
  });

  it('offers nothing for a text cut short for the preview', () => {
    expect(ids({ ...clip('{"a":1}', 'json'), textTruncated: true })).toEqual([]);
  });

  it('offers nothing for broken JSON or plain text', () => {
    expect(ids(clip('{"a":}', 'json'))).toEqual([]);
    expect(ids(clip('hello', null))).toEqual([]);
  });
});
