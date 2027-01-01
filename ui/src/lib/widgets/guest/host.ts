import type { GuestStop } from '../../types';

/** Everything a widget is told, always complete. */
export interface GuestState {
  /** Variables of the theme, as on the root of our own pages. */
  theme: Record<string, string>;
  scheme: 'dark' | 'light';
  language: 'de' | 'en';
  /** Only the options it has declared. */
  options: Record<string, string | number | boolean>;
  paused: boolean;
  /** Its place on the desk. */
  instance: string;
  /** Only the first time and when the family changes. */
  fonts?: { family: string; data: ArrayBuffer }[];
}

/** `x` and `y` are fractions of the frame, 0..1. */
export interface GuestPointer { kind: 'down' | 'move' | 'up' | 'leave' | 'wheel'; x: number; y: number; dx: number; dy: number; buttons: number }

export interface GuestEvents {
  /** The first answer has arrived, so the frame can be shown. */
  ready: () => void;
  /** At most once a second, at most 16384 characters as JSON, the last value wins. */
  save: (value: unknown) => void;
  /** Uncaught error of a widget that is being tested, at most 300 characters. */
  error: (text: string) => void;
  /** The widget was halted. Nothing arrives after this. */
  stop: (reason: GuestStop) => void;
}

/**
 * Talks to the frame of one widget. Has to answer exactly one `hello` of that frame with a port, and use
 * only the port afterwards. Halts the widget as `noStart` without a hello after 15 s, `silent` after two
 * unanswered pings 5 s apart, `left` after a second hello and `flood` above 100 messages in a second.
 */
export class GuestHost {
  /** Starts listening. `source` is the window of the frame. */
  constructor(
    readonly source: () => Window | null,
    readonly events: GuestEvents,
  ) {}

  /** Sends the state, or keeps it until the widget has said hello. */
  state(_next: GuestState): void {}

  /** Sends what the widget has stored, before the first state and after another place has saved. */
  store(_value: unknown): void {}

  /** Forwards the mouse, moves at most once per frame of the screen. */
  pointer(_event: GuestPointer): void {}

  /** Writes what is waiting, then closes the port and stops listening. */
  destroy(): void {}
}
