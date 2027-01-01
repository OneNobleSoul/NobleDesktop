// What the companion has to say. One bubble at a time, the rest waits.
import type { GuardWarning, UnreadState } from '$lib/types';

export type Speech =
  | { kind: 'say'; text: string; ms: number }
  | { kind: 'guard'; warning: GuardWarning; endsAt: number }
  | { kind: 'reminder'; id: string; text: string }
  | { kind: 'unread'; service: UnreadState };

const MAX_WAITING = 4;

const sameSubject = (a: Speech, b: Speech): boolean =>
  (a.kind === 'reminder' && b.kind === 'reminder' && a.id === b.id) || (a.kind === 'unread' && b.kind === 'unread' && a.service.id === b.service.id);

export class Speeches {
  current = $state.raw<Speech>();
  #waiting: Speech[] = [];

  say(speech: Speech): void {
    if (this.current && sameSubject(this.current, speech)) {
      this.current = speech;
      return;
    }
    this.#waiting = this.#waiting.filter((s) => !sameSubject(s, speech));
    if (!this.current) this.current = speech;
    else if (this.#waiting.length < MAX_WAITING) this.#waiting.push(speech);
  }

  /** The guard interrupts everything else. A repeated warning only corrects the countdown. */
  warn(warning: GuardWarning, now: number): void {
    const endsAt = now + warning.graceSec * 1000;
    const open = this.current;
    if (open?.kind === 'guard' && open.warning.match === warning.match && Math.abs(open.endsAt - endsAt) < 1500) return;
    if (open && open.kind !== 'guard') this.#waiting.unshift(open);
    this.current = { kind: 'guard', warning, endsAt };
  }

  clearGuard(): void {
    if (this.current?.kind === 'guard') this.next();
  }

  next(): void {
    this.current = this.#waiting.shift();
  }
}

/** Services that got new messages since the last count. */
export const freshMessages = (before: readonly UnreadState[], now: readonly UnreadState[]): UnreadState[] =>
  now.filter((s) => s.count > (before.find((b) => b.id === s.id)?.count ?? 0));

/** How long a bubble stays, long enough to read it. The guard stays until it is done. */
export function lasting(s: Speech): number {
  if (s.kind === 'say') return Math.max(1500, s.ms);
  if (s.kind === 'reminder') return 30_000;
  return s.kind === 'unread' ? 9000 : Infinity;
}
