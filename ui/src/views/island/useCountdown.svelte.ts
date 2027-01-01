import { call, on } from '$lib/ipc';
import { app, enabled } from '$lib/state/app.svelte';
import { live } from '$lib/tools/live';
import type { Appointment } from '$lib/types';
import { nextDay } from '$lib/widgets/data/appointments';
import { isoDay } from '$lib/widgets/data/calendar';
import { useMinutes } from '$lib/widgets/data/now.svelte';
import { useAppointments } from '$lib/widgets/data/useAppointments.svelte';
import { minutesTo, upcoming } from './countdown';

/** More notes than this are never on show in the time before an appointment. */
const MAX_TOLD = 50;

export interface Countdown {
  readonly event: Appointment | undefined;
  readonly minutes: number;
  /** From 1 down to 0. */
  readonly left: number;
}

/** Call it while a component starts. */
export function useCountdown(): Countdown {
  const lead = $derived(enabled('calendar') ? app.settings.calendar.remindMin : 0);
  const isActive = $derived(lead > 0);
  const clock = useMinutes(() => isActive);
  const today = $derived(isoDay(new Date(clock.ms)));
  const appointments = useAppointments(() => [today, nextDay(nextDay(today))], () => isActive);
  let silent = $state.raw<ReadonlySet<string>>(new Set());
  let told = $state.raw<ReadonlySet<string>>(new Set());

  $effect(() => {
    if (!isActive) return;
    return live('calendars', () => call('calendar_list'), (list) => (silent = new Set(list.filter((c) => !c.remind).map((c) => c.id))));
  });
  $effect(() => on('appointment:due', ({ id }) => (told = new Set([...told, id].slice(-MAX_TOLD)))));

  const event = $derived(upcoming(appointments.value, clock.ms, { silent, lead, told }));
  const minutes = $derived(event ? minutesTo(event, clock.ms) : 0);
  return {
    get event() { return event; },
    get minutes() { return minutes; },
    get left() { return lead ? Math.min(1, minutes / lead) : 0; },
  };
}
