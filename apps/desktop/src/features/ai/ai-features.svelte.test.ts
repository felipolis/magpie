import { describe, expect, it, vi } from 'vitest';

import type { AiFeatureStatus, AiStatus } from '$lib/ipc/types';

import { AiFeatures, downloadShare } from './ai-features.svelte';

const SIZE = 1000;

function status(imageText: AiFeatureStatus, meaning: AiFeatureStatus): AiStatus {
  return { imageText, meaning, assistant: OFF, assistantLight: OFF };
}

const OFF: AiFeatureStatus = { phase: 'off', downloadSize: SIZE };
const READY: AiFeatureStatus = { phase: 'ready', downloadSize: SIZE };

function fakeApi(initial: AiStatus) {
  let announce: ((next: AiStatus) => void) | undefined;
  const api = {
    getAiStatus: vi.fn(() => Promise.resolve(initial)),
    setAiFeature: vi.fn(() => Promise.resolve(status(READY, OFF))),
    onAiStatusChanged: vi.fn((handler: (next: AiStatus) => void) => {
      announce = handler;
      return Promise.resolve(() => undefined);
    }),
    announce: (next: AiStatus) => announce?.(next),
  };
  return api;
}

describe('AiFeatures', () => {
  it('follows the status the Rust side announces', async () => {
    const api = fakeApi(status(OFF, OFF));
    const features = new AiFeatures(api);
    await features.watch();
    expect(features.ready('meaning')).toBe(false);

    api.announce(status(OFF, READY));

    expect(features.ready('meaning')).toBe(true);
    expect(features.on('imageText')).toBe(false);
  });

  it('turns a feature on and keeps the answer', async () => {
    const api = fakeApi(status(OFF, OFF));
    const features = new AiFeatures(api);

    await features.set('imageText', true);

    expect(api.setAiFeature).toHaveBeenCalledWith('imageText', true);
    expect(features.ready('imageText')).toBe(true);
  });

  it('shows a refused change as an error', async () => {
    const api = fakeApi(status(OFF, OFF));
    api.setAiFeature.mockRejectedValueOnce(new Error('disk full'));
    const features = new AiFeatures(api);

    await features.set('meaning', true);

    expect(features.error).toBe('disk full');
  });
});

describe('downloadShare', () => {
  it('is the part downloaded, only while downloading', () => {
    expect(
      downloadShare({ phase: 'downloading', done: 250, total: SIZE, downloadSize: SIZE }),
    ).toBe(0.25);
    expect(downloadShare(READY)).toBeNull();
  });
});
