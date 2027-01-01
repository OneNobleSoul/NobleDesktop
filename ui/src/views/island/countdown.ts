// The appointment the closed island counts down to.
import type { Appointment } from '$lib/types';

const MINUTE = 60_000;

interface Rules {
  /** Ids of calendars that do not remind. */
  silent: ReadonlySet<string>;
  /** Minutes before the start, 0 for never. */
  lead: number;
  /** Ids of appointments whose note was on show. */
  told: ReadonlySet<string>;
}

/** Whole minutes until the start, 0 in the first minute of it. */
export const minutesTo = ({ startAt }: Pick<Appointment, 'startAt'>, now: number): number => Math.max(0, Math.ceil((startAt - now) / MINUTE));

/**
 * From the note until one minute after the start. Of several it is the next one, if possible with a link
 * to a meeting. The note comes some seconds after the full minute, and the countdown waits for it.
 */
export function upcoming(list: readonly Appointment[], now: number, { silent, lead, told }: Rules): Appointment | undefined {
  const isSoon = ({ id, calendar, allDay, startAt }: Appointment) =>
    lead > 0 && !allDay && !silent.has(calendar) && (told.has(id) || now >= startAt - (lead - 1) * MINUTE) && now < startAt + MINUTE;
  return list.filter(isSoon).sort((a, b) => a.startAt - b.startAt || Number(!a.joinName) - Number(!b.joinName))[0];
}
