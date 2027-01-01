import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { defaultSettings } from '../../defaults';
import { app } from '../../state/app.svelte';
import { setLanguage } from '../../state/i18n.svelte';
import type { Appointment } from '../../types';
import Calendar from './Calendar.svelte';

type Ask = { from: string; to: string };
const backend = vi.hoisted(() => ({
  lists: { tasks: [] as unknown[], reminders: [] as unknown[] } as Record<string, unknown[]>,
  asked: [] as { from: string; to: string }[],
  answer: (_: { from: string; to: string }): Promise<unknown> => Promise.resolve([]),
  listeners: new Set<() => void>(),
}));
vi.mock('../../ipc', async (original) => ({
  ...(await original<typeof import('../../ipc')>()),
  call: async (command: string, args: Ask) => {
    if (command !== 'calendar_events') return {};
    backend.asked.push(args);
    return backend.answer(args);
  },
  on: (event: string, handler: () => void) => {
    if (event === 'calendars') backend.listeners.add(handler);
    return () => backend.listeners.delete(handler);
  },
  items: (kind: string) => ({ list: async () => structuredClone(backend.lists[kind] ?? []), save: async () => {}, remove: async () => {}, onChange: () => () => {} }),
}));

const one = (title: string, start: string, end: string, allDay = false): Appointment => ({
  id: title, calendar: 'c', color: '', title, place: '', allDay, start, end, startAt: new Date(start).getTime(), endAt: new Date(end).getTime(), joinName: '', joinHost: '',
});
let close: () => void;
async function wait(ms = 10): Promise<void> {
  await vi.advanceTimersByTimeAsync(ms);
  flushSync();
}
async function show(config = {}): Promise<void> {
  const view = mount(Calendar, { target: document.body, props: { widget: { id: 'w', kind: 'calendar', monitor: 0, x: 0, y: 0, w: 600, h: 300, config }, onconfig: () => {} } });
  close = () => void unmount(view);
  await wait();
}
const agenda = () => [...document.querySelectorAll('.today li')].map((x) => x.textContent);
const marked = () => [...document.querySelectorAll('.marked')].map((x) => x.textContent);

beforeEach(() => {
  app.settings = defaultSettings();
  setLanguage('de');
  backend.asked = [];
  backend.answer = async () => [];
  backend.lists = {
    tasks: [{ id: 't', title: 'Backup', done: false, due: '2027-01-14', order: 1, createdAt: 0, doneAt: 0 }],
    reminders: [{ id: 'r', text: 'Wasser', at: '2027-01-14T10:30', repeat: 'none', enabled: true, lastFired: 0 }],
  };
  vi.useFakeTimers({ now: new Date(2027, 0, 14, 9) });
});
afterEach(() => {
  close();
  document.body.innerHTML = '';
  vi.useRealTimers();
});

const day = [
  one('Abend', '2027-01-14T19:00', '2027-01-14T20:00'),
  one('Früh', '2027-01-14T07:00', '2027-01-14T08:00'),
  one('Nacht', '2027-01-13T22:00', '2027-01-14T09:30'),
  one('Messe', '2027-01-14T00:00', '2027-01-17T00:00', true),
];

it('lists what is still to come today and marks every day of an appointment', async () => {
  backend.answer = async () => day;
  await show();
  expect(agenda()).toEqual(['Messe', 'bis 09:30 Nacht', '10:30 Wasser', '19:00 Abend']);
  expect(marked()).toEqual(['13', '14', '15', '16']);
  await wait(31 * 60_000);
  expect(agenda()).toEqual(['Messe', '10:30 Wasser', '19:00 Abend', 'Backup']);
  // Nothing of it is asked again for that.
  expect(backend.asked).toEqual([{ from: '2026-12-28', to: '2027-02-01' }]);
});

it('shows appointments and the other entries on their own', async () => {
  backend.answer = async () => day;
  await show({ marks: false });
  expect(agenda()).toEqual(['Messe', 'bis 09:30 Nacht', '19:00 Abend']);
  close();
  backend.asked = [];
  await show({ appointments: false });
  expect(agenda()).toEqual(['10:30 Wasser', 'Backup']);
  expect(backend.asked).toEqual([]);
});

it('keeps the list of today while another month is open', async () => {
  backend.answer = async ({ from, to }) => day.filter((a) => a.end > from && a.start < to);
  await show();
  document.querySelector<HTMLElement>('[aria-label="Nächster Monat"]')!.click();
  document.querySelector<HTMLElement>('[aria-label="Nächster Monat"]')!.click();
  await wait();
  expect(marked()).toEqual([]);
  expect(agenda()).toContain('19:00 Abend');
});

it('reads again after a change and ignores an answer that comes too late', async () => {
  const waiting: ((list: Appointment[]) => void)[] = [];
  backend.answer = () => new Promise((done) => waiting.push(done));
  await show();
  backend.listeners.forEach((fn) => fn());
  waiting[1]!([day[0]!]);
  await wait();
  waiting[0]!([]);
  await wait();
  expect(agenda()).toContain('19:00 Abend');

  app.settings = { ...app.settings, modules: { ...app.settings.modules, calendar: false } };
  await wait();
  expect(agenda()).toEqual(['10:30 Wasser', 'Backup']);
});

it('asks for the next month when it begins', async () => {
  vi.setSystemTime(new Date(2027, 0, 31, 23, 59, 30));
  await show();
  await wait(31_000);
  expect(backend.asked.map((x) => x.from)).toEqual(['2026-12-28', '2027-02-01']);
});
