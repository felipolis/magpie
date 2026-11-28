import { describe, expect, it, vi } from 'vitest';

import type { AvailableUpdate } from '$lib/ipc/types';

import { UpdateStatus } from './update-status.svelte';

const UPDATE: AvailableUpdate = { version: '0.4.0', notes: null };

function fakeApi(found: AvailableUpdate | null = null) {
  let announce: ((update: AvailableUpdate) => void) | undefined;
  const api = {
    getUpdate: vi.fn(() => Promise.resolve(found)),
    checkForUpdate: vi.fn(() => Promise.resolve(found)),
    installUpdate: vi.fn(() => Promise.resolve()),
    onUpdateAvailable: vi.fn((handler: (update: AvailableUpdate) => void) => {
      announce = handler;
      return Promise.resolve(() => undefined);
    }),
    announce: (update: AvailableUpdate) => announce?.(update),
  };
  return api;
}

describe('UpdateStatus', () => {
  it('shows what is known and what the background check finds later', async () => {
    const api = fakeApi();
    const status = new UpdateStatus(api);

    await status.watch();
    expect(status.available).toBeNull();

    api.announce(UPDATE);
    expect(status.available).toEqual(UPDATE);
  });

  it('says so when a check finds nothing newer', async () => {
    const status = new UpdateStatus(fakeApi());

    await status.check();

    expect(status.phase).toBe('upToDate');
    expect(status.available).toBeNull();
  });

  it('keeps a newer version a check finds, ready to install', async () => {
    const api = fakeApi(UPDATE);
    const status = new UpdateStatus(api);

    await status.check();
    await status.install();

    expect(status.available).toEqual(UPDATE);
    expect(api.installUpdate).toHaveBeenCalled();
  });

  it('shows a failed check as an error', async () => {
    const api = fakeApi();
    api.checkForUpdate.mockRejectedValueOnce(new Error('offline'));
    const status = new UpdateStatus(api);

    await status.check();

    expect(status.error).toBe('offline');
    expect(status.phase).toBe('idle');
  });
});
