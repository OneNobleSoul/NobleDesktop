import { call, on } from '../../ipc';
import { enabled } from '../../state/app.svelte';
import { locale } from '../../state/i18n.svelte';
import type { Appointment } from '../../types';
import { isPreview } from '../context';
import { addDays, isoDay } from './calendar';
import type { Live } from './live.svelte';

/** First day and the day after the last one. At most 62 days. */
type Days = readonly [from: string, to: string];

const NONE: Appointment[] = [];

/**
 * Appointments of some days. They are read again after every change of a calendar and at midnight. Empty
 * while the calendar is switched off or `active` returns false.
 */
export function useAppointments(days: () => Days, active: () => boolean = () => true): Live<Appointment[]> {
  if (isPreview()) return { value: sample(), status: 'ready', error: '', reload: () => {} };
  let value = $state.raw(NONE);
  let status = $state.raw<Live<Appointment[]>['status']>('loading');
  let error = $state.raw('');
  let version = 0;

  const isOn = $derived(enabled('calendar') && active());
  const from = $derived(days()[0]);
  const to = $derived(days()[1]);

  function load(first: string, end: string): void {
    const started = ++version;
    call('calendar_events', { from: first, to: end }).then(
      (next) => {
        if (started !== version) return;
        [value, status, error] = [next, 'ready', ''];
      },
      (e: unknown) => {
        if (started !== version) return;
        // Old data is better than an error message.
        if (status !== 'ready') status = 'error';
        error = e instanceof Error ? e.message : String(e);
      },
    );
  }

  $effect(() => {
    if (!isOn) return;
    const [first, end] = [from, to];
    status = 'loading';
    load(first, end);
    const off = on('calendars', () => load(first, end));
    return () => {
      version++;
      off();
    };
  });

  return {
    get value() { return isOn ? value : NONE; },
    get status() { return isOn ? status : 'ready'; },
    get error() { return isOn ? error : ''; },
    reload: () => isOn && load(from, to),
  };
}

/** For previews. No real appointments show up there. */
function sample(): Appointment[] {
  const today = new Date();
  const one = (id: string, days: number, time: string, de: string, en: string): Appointment => {
    const start = `${isoDay(addDays(today, days))}T${time}`;
    const startAt = new Date(start).getTime();
    return { id, calendar: '', color: '#7aa2f7', title: locale.current === 'de' ? de : en, place: '', allDay: false, start, end: start, startAt, endAt: startAt, joinName: '', joinHost: '' };
  };
  return [one('a1', 0, '11:00', 'Entwurf durchsehen', 'Review the draft'), one('a2', 3, '19:00', 'Lesekreis', 'Book club'), one('a3', -4, '14:30', 'Werkstattgespräch', 'Workshop talk')];
}
