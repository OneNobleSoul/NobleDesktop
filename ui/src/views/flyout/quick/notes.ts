import type { AppNotification } from '$lib/types';

export interface NoteGroup { app: string; icon: string; items: AppNotification[] }

/** One group per program. The program with the latest news comes first, and so do its latest news. */
export function groupNotes(notes: readonly AppNotification[]): NoteGroup[] {
  const groups = new Map<string, NoteGroup>();
  for (const note of [...notes].sort((a, b) => b.at - a.at || b.id - a.id)) {
    const group = groups.get(note.app);
    if (group) {
      group.items.push(note);
      group.icon ||= note.icon;
    } else groups.set(note.app, { app: note.app, icon: note.icon, items: [note] });
  }
  return [...groups.values()];
}

const DAY_MS = 86_400_000;
const midnight = (ms: number): number => new Date(ms).setHours(0, 0, 0, 0);

export type Age = { kind: 'now' } | { kind: 'minutes'; n: number } | { kind: 'today' | 'yesterday' | 'earlier' };

/** How the time of a notification is written. A clock that was set back must not lead to negative times. */
export function age(at: number, now: number): Age {
  const minutes = Math.floor((now - at) / 60_000);
  if (minutes < 1) return { kind: 'now' };
  if (minutes < 60) return { kind: 'minutes', n: minutes };
  // Rounded, because a day has 23 or 25 hours when the clocks change.
  const days = Math.round((midnight(now) - midnight(at)) / DAY_MS);
  return { kind: days === 0 ? 'today' : days === 1 ? 'yesterday' : 'earlier' };
}
