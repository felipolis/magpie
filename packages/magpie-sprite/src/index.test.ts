import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import { BLINK_SHARE, IDLE_PAUSE, Magpie, type MagpieState, POSE_DURATIONS } from './index';

/** A random source that always returns the given value. */
function fixed(value: number): () => number {
  return () => value;
}

/** A bird whose every state change is recorded. */
function watchedBird(random: () => number): { bird: Magpie; changes: MagpieState[] } {
  const changes: MagpieState[] = [];
  const bird = new Magpie((state) => {
    changes.push(state);
  }, random);
  return { bird, changes };
}

describe('Magpie', () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it('rests until its first idle move', () => {
    const { bird } = watchedBird(fixed(0));
    bird.start();
    expect(bird.state.pose).toBe('idle');

    vi.advanceTimersByTime(IDLE_PAUSE.min - 1);
    expect(bird.state.pose).toBe('idle');

    vi.advanceTimersByTime(1);
    expect(bird.state.pose).toBe('blink');
  });

  it('blinks briefly, then rests again', () => {
    const { bird } = watchedBird(fixed(0));
    bird.start();
    vi.advanceTimersByTime(IDLE_PAUSE.min);

    vi.advanceTimersByTime(POSE_DURATIONS.blink);
    expect(bird.state.pose).toBe('idle');
  });

  it('tilts its head when the idle move is not a blink', () => {
    const { bird } = watchedBird(fixed(BLINK_SHARE));
    bird.start();
    vi.advanceTimersByTime(IDLE_PAUSE.max);
    expect(bird.state.pose).toBe('tilt');
  });

  it('flaps its wings when clicked, interrupting an idle move', () => {
    const { bird } = watchedBird(fixed(BLINK_SHARE));
    bird.start();
    vi.advanceTimersByTime(IDLE_PAUSE.max);
    expect(bird.state.pose).toBe('tilt');

    bird.clicked();
    expect(bird.state.pose).toBe('wings');

    vi.advanceTimersByTime(POSE_DURATIONS.wings);
    expect(bird.state.pose).toBe('idle');
  });

  it('pecks and counts every collected copy', () => {
    const { bird } = watchedBird(fixed(0));
    bird.start();

    bird.collect();
    bird.collect();
    expect(bird.state).toEqual({ pose: 'peck', collected: 2 });

    vi.advanceTimersByTime(POSE_DURATIONS.peck);
    expect(bird.state.pose).toBe('idle');
  });

  it('tells its listener about every change', () => {
    const { bird, changes } = watchedBird(fixed(0));
    bird.start();
    bird.clicked();

    expect(changes.map((state) => state.pose)).toEqual(['idle', 'wings']);
  });

  it('stays still once stopped', () => {
    const { bird } = watchedBird(fixed(0));
    bird.start();
    bird.stop();

    vi.advanceTimersByTime(IDLE_PAUSE.max);
    expect(bird.state.pose).toBe('idle');
  });
});
