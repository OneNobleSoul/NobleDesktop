// Appointments of calendars. Times are local `YYYY-MM-DDTHH:MM`, so they can be compared as texts.
import type { Appointment } from '../../types';
import { addDays, isoDay, parseDay } from './calendar';

type Span = Pick<Appointment, 'start' | 'end' | 'allDay'>;

/** The day after. */
export const nextDay = (day: string): string => isoDay(addDays(parseDay(day)!, 1));

/** Takes place on that day, also in part. One that ends at midnight does not reach into the next day. */
export const isOn = ({ start, end }: Span, day: string): boolean => start.slice(0, 10) === day || (start < day && end > `${day}T00:00`);

export interface Part {
  /** Fills the whole day, like the second of three days of a trip. */
  whole: boolean;
  /** `HH:MM` when it begins on that day. */
  from: string;
  /** `HH:MM` when it only ends on that day. */
  until: string;
}

/** What of an appointment falls on a day it takes place on. */
export function partOf({ start, end, allDay }: Span, day: string): Part {
  const begins = start.slice(0, 10) === day;
  const whole = allDay || (!begins && end >= `${nextDay(day)}T00:00`);
  return { whole, from: whole || !begins ? '' : start.slice(11, 16), until: whole || begins ? '' : end.slice(11, 16) };
}

/** Appointments of a day: whole days first, then those that go on from the day before, then by time. */
export function onDay<T extends Span>(list: readonly T[], day: string): T[] {
  const place = (a: T) => {
    const { whole, until } = partOf(a, day);
    return whole ? 0 : until ? 1 : 2;
  };
  return list.filter((a) => isOn(a, day)).sort((a, b) => place(a) - place(b) || a.start.localeCompare(b.start));
}
