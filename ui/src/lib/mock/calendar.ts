import { CALENDAR_PROBLEMS, type Appointment, type CalendarInfo, type CalendarProblem } from '../types';
import type { Emit, Handlers } from './features';
import { later, param } from './tools';

const two = (n: number) => String(n).padStart(2, '0');
const isoDay = (d: Date) => `${d.getFullYear()}-${two(d.getMonth() + 1)}-${two(d.getDate())}`;
const isoTime = (d: Date) => `${isoDay(d)}T${two(d.getHours())}:${two(d.getMinutes())}`;
const addDays = (d: Date, n: number) => new Date(d.getFullYear(), d.getMonth(), d.getDate() + n);
const DAY = 864e5;

const blank: CalendarInfo = {
  id: '', name: '', color: '', enabled: true, remind: true, kind: 'link', place: '', encrypted: true, updatedAt: 0, problem: '', events: 0, skipped: 0,
};
const samples = (now: number): CalendarInfo[] => [
  { ...blank, id: 'work', name: 'Werkstatt', color: '#7aa2f7', place: 'calendar.google.com', updatedAt: now - 12 * 60_000, events: 214 },
  { ...blank, id: 'home', name: 'Familie', color: '#f5a65b', place: 'cloud.example.org', updatedAt: now - 26 * 36e5, problem: 'offline', events: 86, skipped: 2 },
  { ...blank, id: 'holidays', name: 'Feiertage', color: '#9ece6a', remind: false, kind: 'file', place: 'feiertage.ics', updatedAt: now - 9 * DAY, events: 31 },
];

/** Every week the same. Weekday from Monday = 1, start as `HH:MM`, minutes. Whole days have no start. */
type Weekly = [weekday: number, start: string, minutes: number, calendar: string, title: string, place?: string, join?: [name: string, host: string]];
const weekly: Weekly[] = [
  [1, '09:30', 30, 'work', 'Wochenstart', '', ['Google Meet', 'meet.google.com']],
  [1, '18:30', 90, 'home', 'Chorprobe', 'Gemeindehaus'],
  [2, '11:00', 60, 'work', 'Entwurf durchsehen', 'Raum 2'],
  [2, '19:00', 120, 'home', 'Lesekreis'],
  [3, '', 0, 'home', 'Müll: Papier'],
  [3, '14:30', 90, 'work', 'Werkstattgespräch', '', ['Zoom', 'zoom.us']],
  [4, '08:15', 45, 'home', 'Zahnarzt', 'Lindenstraße 4'],
  [4, '16:00', 30, 'work', 'Telefonat mit der Druckerei'],
  [5, '10:00', 60, 'work', 'Wochenabschluss', '', ['Microsoft Teams', 'teams.microsoft.com']],
  [6, '20:15', 300, 'home', 'Filmabend mit sehr langem Titel, der nicht in eine Zeile passt'],
  [0, '', 0, 'holidays', 'Ruhetag'],
];

/** One calendar for every problem, which is also as many as there can be. */
const troubled = (now: number): CalendarInfo[] =>
  (['offline', 'timeout', 'certificate', 'denied', 'missing', 'status', 'redirect', 'large', 'format', 'file'] as const).map((problem, i) => ({
    ...blank, id: problem, name: i % 3 ? `Kalender ${i + 1}` : `Kalender ${i + 1} mit einem Namen, der in keine Zeile passt und weitergeht`, color: `hsl(${i * 36} 70% 65%)`, problem,
    kind: problem === 'file' ? 'file' : 'link', place: problem === 'file' ? 'termine.ics' : `kalender-${i + 1}.example.org`, encrypted: i !== 1, updatedAt: now - i * 50 * 60_000, skipped: i === 2 ? 1 : 0, enabled: i !== 4,
  }));

/**
 * A link with the code of a problem in it, such as `https://a.example/denied`, fails that way.
 * `?calendar=due` reports the next appointment a moment after the start, `many` has full days, `problems`
 * has every problem, and with `error` or `loading` nothing can be read.
 */
export function calendarMock(
  emit: Emit,
  empty: boolean,
): Handlers<'calendar_list' | 'calendar_add' | 'calendar_update' | 'calendar_remove' | 'calendar_refresh' | 'calendar_events' | 'appointment_join'> {
  const now = Date.now();
  const mode = param('calendar');
  let list: CalendarInfo[] = empty ? [] : mode === 'problems' ? troubled(now) : samples(now);
  const tell = () => emit('calendars', list);
  const info = (id: string) => {
    const found = list.find((c) => c.id === id);
    if (!found) throw new Error(`not found: ${id}`);
    return found;
  };
  const change = (id: string, fields: Partial<CalendarInfo>) => {
    list = list.map((c) => (c.id === id ? { ...c, ...fields } : c));
    tell();
    return info(id);
  };
  const problemOf = (link: string): CalendarProblem => {
    if (!/^(https?|webcals?):\/\/[^/\s]+/.test(link)) return 'address';
    return CALENDAR_PROBLEMS.find((code) => link.endsWith(`/${code}`)) ?? (link.startsWith('http:') ? 'insecure' : '');
  };

  const appointment = (id: string, calendar: string, title: string, start: Date, minutes: number, place = '', join: [string, string] = ['', '']): Appointment => {
    const allDay = minutes === 0;
    const end = allDay ? addDays(start, 1) : new Date(start.getTime() + minutes * 60_000);
    return {
      id, calendar, color: list.find((c) => c.id === calendar)?.color ?? '', title, place, allDay, start: isoTime(start), end: isoTime(end),
      startAt: start.getTime(), endAt: end.getTime(), joinName: join[0], joinHost: join[1],
    };
  };
  /** Always ten minutes ahead, so there is a countdown to look at. */
  const next = () => appointment('next', 'work', 'Abstimmung zur Ausstellung', new Date(Math.floor(now / 60_000) * 60_000 + 10 * 60_000), 45, '', ['Zoom', 'zoom.us']);
  const onDay = (day: Date): Appointment[] =>
    weekly.flatMap(([weekday, time, minutes, calendar, title, place, join], i) => {
      if (day.getDay() !== weekday) return [];
      const [h = 0, m = 0] = time.split(':').map(Number);
      return [appointment(`${i}-${isoDay(day)}`, calendar, title, new Date(day.getFullYear(), day.getMonth(), day.getDate(), h, m), minutes, place, join)];
    });

  const busy = (day: Date): Appointment[] =>
    mode === 'many' ? Array.from({ length: 24 }, (_, i) => appointment(`many-${i}-${isoDay(day)}`, 'work', `Besprechung ${i + 1}`, new Date(day.getFullYear(), day.getMonth(), day.getDate(), i), 45)) : [];

  if (mode === 'due') {
    setTimeout(() => {
      const { id, title, start, startAt, joinName } = next();
      emit('appointment:due', { id, title, start, startAt, minutes: 10, joinName });
    }, 1500);
  }

  return {
    calendar_list: () => {
      if (mode === 'error') throw new Error('the file is damaged');
      return mode === 'loading' ? new Promise(() => {}) : structuredClone(list);
    },
    calendar_add: async ({ draft }) => {
      await later(null, 900);
      const problem = draft.path ? (/\.ics$/i.test(draft.path) ? '' : 'file') : problemOf(draft.link);
      if (problem) return { calendar: null, problem };
      const place = draft.path ? draft.path.split(/[\\/]/).pop()! : new URL(draft.link.replace(/^webcals?:/, 'https:')).host;
      const calendar: CalendarInfo = {
        ...blank, id: crypto.randomUUID(), name: draft.name || place, color: draft.color || '#bb9af7', kind: draft.path ? 'file' : 'link', place,
        encrypted: !draft.link.startsWith('http:'), updatedAt: Date.now(), events: 42,
      };
      list = [...list, calendar];
      tell();
      return { calendar, problem: '' };
    },
    calendar_update: async ({ id, change: { link, ...fields } }) => {
      if (link === undefined) return { calendar: change(id, fields), problem: '' };
      await later(null, 900);
      const problem = problemOf(link);
      if (problem) return { calendar: null, problem };
      return { calendar: change(id, { ...fields, place: new URL(link.replace(/^webcals?:/, 'https:')).host, problem: '', updatedAt: Date.now() }), problem: '' };
    },
    calendar_remove: ({ id }) => {
      list = list.filter((c) => c.id !== id);
      tell();
    },
    calendar_refresh: async ({ id }) => {
      await later(null, 700);
      list = list.map((c) => (id && c.id !== id ? c : { ...c, updatedAt: Date.now(), problem: '' }));
      tell();
      return structuredClone(list);
    },
    calendar_events: ({ from, to }) => {
      if (mode === 'error') throw new Error('the file is damaged');
      const first = new Date(`${from}T00:00`);
      const days = Math.round((new Date(`${to}T00:00`).getTime() - first.getTime()) / DAY);
      if (!(days >= 0 && days <= 62)) throw new Error('at most 62 days at once');
      const shown = new Set(list.filter((c) => c.enabled).map((c) => c.id));
      const coming = next();
      return [...Array.from({ length: days }, (_, i) => addDays(first, i)).flatMap((day) => [...onDay(day), ...busy(day)]), ...(coming.start >= from && coming.start < to ? [coming] : [])]
        .filter((a) => shown.has(a.calendar))
        .sort((a, b) => a.start.slice(0, 10).localeCompare(b.start.slice(0, 10)) || Number(b.allDay) - Number(a.allDay) || a.startAt - b.startAt);
    },
    appointment_join: () => {},
  };
}
