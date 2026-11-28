import { describe, expect, it, vi } from 'vitest';

import { RELEASE } from './fixtures.ts';
import { fetchLatestRelease, parseRelease, versionOf } from './release.ts';

describe('versionOf', () => {
  it('drops the tag prefix', () => {
    expect(versionOf(RELEASE)).toBe('0.3.0');
  });
});

describe('parseRelease', () => {
  it('accepts a release', () => {
    expect(parseRelease(RELEASE)).toBe(RELEASE);
  });

  it.each([null, 'Not Found', { message: 'Not Found' }])('rejects %j', (payload) => {
    expect(() => parseRelease(payload)).toThrow('unexpected shape');
  });
});

describe('fetchLatestRelease', () => {
  it('returns the release GitHub sends', async () => {
    const fetchImpl = vi.fn(() => Promise.resolve(Response.json(RELEASE)));
    await expect(fetchLatestRelease('https://api.test/latest', fetchImpl)).resolves.toEqual(
      RELEASE,
    );
  });

  it('fails when GitHub refuses, so the page keeps its plain links', async () => {
    const fetchImpl = vi.fn(() => Promise.resolve(new Response('rate limited', { status: 403 })));
    await expect(fetchLatestRelease('https://api.test/latest', fetchImpl)).rejects.toThrow('403');
  });
});
