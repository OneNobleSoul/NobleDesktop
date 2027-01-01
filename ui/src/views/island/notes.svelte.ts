// News that show up in the closed island for a moment, one after another.
import type { AppNotification } from '$lib/types';

export interface Note {
  kind: 'message' | 'notification' | 'reminder' | 'appointment';
  /** News about the same subject replace each other. */
  subject: string;
  title: string;
  text: string;
  /** Picture as URL, or empty. */
  picture: string;
  /** What a click does. */
  run?: () => void;
}

const SHOW_MS = 5000;
/** At least this long once the pointer is on the way to it. */
const HOLD_MS = 3000;
const MAX_WAITING = 3;

export class Notes {
  current = $state.raw<Note>();
  #waiting: Note[] = [];
  #until = 0;
  #timer: ReturnType<typeof setTimeout> | undefined;

  add(note: Note): void {
    this.#waiting = this.#waiting.filter((n) => n.subject !== note.subject);
    if (this.current && this.current.subject !== note.subject) this.#waiting = [...this.#waiting, note].slice(-MAX_WAITING);
    else this.#show(note);
  }

  /** Leaves enough time to click it. */
  hold(): void {
    if (this.current && this.#until - Date.now() < HOLD_MS) this.#last(HOLD_MS);
  }

  next(): void {
    this.#show(this.#waiting.shift());
  }

  clear(): void {
    this.#waiting = [];
    this.#show(undefined);
  }

  #show(note: Note | undefined): void {
    this.current = note;
    if (note) this.#last(SHOW_MS);
    else clearTimeout(this.#timer);
  }

  #last(ms: number): void {
    this.#until = Date.now() + ms;
    clearTimeout(this.#timer);
    this.#timer = setTimeout(() => this.next(), ms);
  }
}

/** Notifications that were not in the list before and came after `since`, oldest first. Our own ones are on show in other places. */
export function freshNotifications(before: readonly AppNotification[], now: readonly AppNotification[], since = 0): AppNotification[] {
  const known = new Set(before.map((n) => n.id));
  return now.filter((n) => !known.has(n.id) && n.at > since && n.app !== 'NobleDesktop').sort((a, b) => a.at - b.at);
}
