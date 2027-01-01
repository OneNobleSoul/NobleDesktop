// A plan is a note with a day or a stage.
import type { Appointment, Note, NoteStage, Reminder, Task } from '$lib/types';
import { onDay } from '$lib/widgets/data/appointments';
import { autoCover } from './cover';
import { moveDay, weekDays } from './week';

type PlanPart = Partial<Pick<Note, 'day' | 'stage'>>;

export const isPlan = (note: Pick<Note, 'day' | 'stage'>): boolean => note.day !== '' || note.stage !== 'none';

/** The change, plus a picture when it turns a note without one into a plan. */
export function planned(note: Note, part: PlanPart): Partial<Note> {
  return !note.cover && !isPlan(note) && isPlan({ ...note, ...part }) ? { ...part, cover: autoCover(note.id) } : part;
}

/** The change that moves a plan to a day, or to those without one. There it needs a stage to stay a plan. */
export const placed = (note: Pick<Note, 'stage'>, day: string): PlanPart => (!day && note.stage === 'none' ? { day, stage: 'idea' } : { day });

/**
 * Where an arrow key moves a plan. Down takes the day away, up gives it `first`.
 * Null when the key does nothing there.
 */
export function steered(day: string, key: string, first: string): string | null {
  if (!day) return key === 'ArrowUp' ? first : null;
  if (key === 'ArrowDown') return '';
  return key === 'ArrowLeft' ? moveDay(day, -1) : key === 'ArrowRight' ? moveDay(day, 1) : null;
}

export interface PlanDay { day: string; notes: Note[]; appointments: Appointment[]; tasks: Task[]; reminders: Reminder[] }

const byAge = (a: Note, b: Note): number => a.createdAt - b.createdAt || a.id.localeCompare(b.id);

export function planWeek(monday: string, notes: readonly Note[], tasks: readonly Task[], reminders: readonly Reminder[], appointments: readonly Appointment[] = []): PlanDay[] {
  return weekDays(monday).map((day) => ({
    day,
    notes: notes.filter((n) => n.day === day).sort(byAge),
    appointments: onDay(appointments, day),
    tasks: tasks.filter((t) => t.due === day).sort((a, b) => Number(a.done) - Number(b.done) || a.order - b.order),
    // A repeating reminder only knows its next time. One that was switched off before it rang is not planned.
    reminders: reminders.filter((r) => r.repeat === 'none' && r.at.startsWith(day) && (r.enabled || r.lastFired > 0)).sort((a, b) => a.at.localeCompare(b.at)),
  }));
}

const URGENCY: Record<NoteStage, number> = { doing: 0, ready: 1, idea: 2, none: 3, done: 4 };

/** Plans that still need a day, those in progress first. */
export const withoutDay = (notes: readonly Note[]): Note[] =>
  notes.filter((n) => !n.day && n.stage !== 'none').sort((a, b) => URGENCY[a.stage] - URGENCY[b.stage] || byAge(a, b));

/** The next appointment with a link to a meeting, or the one that is going on. */
export const nextCall = (appointments: readonly Appointment[], now: number): Appointment | undefined =>
  appointments.filter((a) => a.joinName && !a.allDay && a.endAt > now).sort((a, b) => a.startAt - b.startAt)[0];
