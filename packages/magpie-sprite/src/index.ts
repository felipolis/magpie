/**
 * What the animated magpie is doing.
 *
 * Left alone it blinks and tilts its head now and then, at random moments so
 * it never looks like a loop. It flaps its wings when clicked and pecks
 * whenever a copy is collected. Reactions interrupt idle moves; the bird
 * always settles back to its resting pose.
 *
 * The state machine knows nothing about rendering: whoever draws the bird
 * listens for changes and shows the matching frame.
 */

/** The frames the bird is drawn in. */
export type Pose = 'idle' | 'blink' | 'tilt' | 'wings' | 'peck';

export interface MagpieState {
  pose: Pose;
  /** Counts collected copies, so every one can replay its sparkle. */
  collected: number;
}

/** How long each pose is held before the bird rests again, in milliseconds. */
export const POSE_DURATIONS: Readonly<Record<Exclude<Pose, 'idle'>, number>> = {
  blink: 140,
  tilt: 1400,
  wings: 700,
  peck: 900,
};

/** Shortest and longest rest between two idle moves, in milliseconds. */
export const IDLE_PAUSE = { min: 2500, max: 6500 } as const;
/** Share of idle moves that are blinks; the rest are head tilts. */
export const BLINK_SHARE = 0.7;

export class Magpie {
  #state: MagpieState = { pose: 'idle', collected: 0 };
  readonly #onChange: (state: MagpieState) => void;
  readonly #random: () => number;
  #timer: ReturnType<typeof setTimeout> | undefined;

  /**
   * `onChange` receives every new state. `random` returns numbers in [0, 1),
   * like `Math.random`.
   */
  constructor(onChange: (state: MagpieState) => void, random: () => number = Math.random) {
    this.#onChange = onChange;
    this.#random = random;
  }

  get state(): MagpieState {
    return this.#state;
  }

  /** Starts the idle life of the bird. */
  start(): void {
    this.#rest();
  }

  stop(): void {
    clearTimeout(this.#timer);
    this.#timer = undefined;
  }

  /** The user clicked the bird. */
  clicked(): void {
    this.#hold('wings');
  }

  /** A copy was just collected. */
  collect(): void {
    this.#update({ collected: this.#state.collected + 1 });
    this.#hold('peck');
  }

  #rest(): void {
    this.#update({ pose: 'idle' });
    const { min, max } = IDLE_PAUSE;
    this.#schedule(min + this.#random() * (max - min), () => {
      this.#hold(this.#random() < BLINK_SHARE ? 'blink' : 'tilt');
    });
  }

  #hold(pose: Exclude<Pose, 'idle'>): void {
    this.#update({ pose });
    this.#schedule(POSE_DURATIONS[pose], () => {
      this.#rest();
    });
  }

  #update(change: Partial<MagpieState>): void {
    this.#state = { ...this.#state, ...change };
    this.#onChange(this.#state);
  }

  #schedule(delay: number, action: () => void): void {
    clearTimeout(this.#timer);
    this.#timer = setTimeout(action, delay);
  }
}
