import { describe, expect, it, vi } from 'vitest';

import type { AiPhase, AiStatus } from '$lib/ipc/types';

import { LocalAi, downloadShare } from './local-ai.svelte';

const SIZE = 1000;

function status(phase: AiPhase, usedBytes = 0): AiStatus {
  const ready = phase.phase === 'ready';
  return {
    ...phase,
    downloadSize: SIZE,
    installed: usedBytes > 0,
    usedBytes,
    removalPending: false,
    ready: { imageText: ready, meaning: ready, assistant: ready },
    problem: null,
  };
}

const OFF = status({ phase: 'off' });
const READY = status({ phase: 'ready' }, SIZE);

function fakeApi(initial: AiStatus) {
  let announce: ((next: AiStatus) => void) | undefined;
  const api = {
    getAiStatus: vi.fn(() => Promise.resolve(initial)),
    setAiEnabled: vi.fn((enabled: boolean) => Promise.resolve(enabled ? READY : OFF)),
    deleteAiFiles: vi.fn(() => Promise.resolve(OFF)),
    onAiStatusChanged: vi.fn((handler: (next: AiStatus) => void) => {
      announce = handler;
      return Promise.resolve(() => undefined);
    }),
    announce: (next: AiStatus) => announce?.(next),
  };
  return api;
}

describe('LocalAi', () => {
  it('follows the status the Rust side announces', async () => {
    const api = fakeApi(OFF);
    const ai = new LocalAi(api);
    await ai.watch();
    expect(ai.ready('meaning')).toBe(false);

    api.announce(READY);

    expect(ai.ready('meaning')).toBe(true);
  });

  it('keeps a change announced while it was still reading the status', async () => {
    const api = fakeApi(OFF);
    api.getAiStatus.mockImplementationOnce(() => {
      api.announce(READY);
      return Promise.resolve(OFF);
    });
    const ai = new LocalAi(api);

    await ai.watch();

    expect(ai.ready('meaning')).toBe(true);
  });

  it('starts, and stops when the download is cancelled', async () => {
    const api = fakeApi(OFF);
    const ai = new LocalAi(api);

    await ai.start();
    expect(api.setAiEnabled).toHaveBeenCalledWith(true);
    expect(ai.ready('assistant')).toBe(true);

    await ai.cancel();
    expect(api.setAiEnabled).toHaveBeenLastCalledWith(false);
    expect(ai.status?.phase).toBe('off');
  });

  it('is removed with its files', async () => {
    const api = fakeApi(READY);
    const ai = new LocalAi(api);
    await ai.watch();

    await ai.remove();

    expect(api.deleteAiFiles).toHaveBeenCalled();
    expect(ai.status?.usedBytes).toBe(0);
  });

  it('shows a refused change as an error', async () => {
    const api = fakeApi(OFF);
    api.setAiEnabled.mockRejectedValueOnce(new Error('disk full'));
    const ai = new LocalAi(api);

    await ai.start();

    expect(ai.error).toBe('disk full');
  });
});

describe('downloadShare', () => {
  it('is the part downloaded, only while downloading', () => {
    expect(downloadShare(status({ phase: 'downloading', done: 250, total: SIZE }))).toBe(0.25);
    expect(downloadShare(READY)).toBeNull();
  });
});
