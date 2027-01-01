import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { toasts } from '$lib/components/toast.svelte';
import { defaultSettings } from '$lib/defaults';
import { app } from '$lib/state/app.svelte';
import { setLanguage } from '$lib/state/i18n.svelte';
import { unsaved } from '$lib/state/unsaved.svelte';
import type { Appointment, CollectionName, Note } from '$lib/types';
import { finishWork } from '../../state/closing';
import { hub } from '../../state/hub.svelte';
import { autoCover } from './cover';
import Notes from './Notes.svelte';

type Item = { id: string } & Record<string, unknown>;
const disk = vi.hoisted(() => ({
  lists: { notes: [], tasks: [], reminders: [] } as Record<string, Item[]>,
  time: 1000,
  fails: false,
  listeners: new Set<() => void>(),
  appointments: [] as Appointment[],
  call: vi.fn(async (command: string): Promise<unknown> => ({ calendar_list: [], calendar_events: disk.appointments })[command] ?? {}),
}));

vi.mock('$lib/ipc', async (original) => ({
  ...(await original<typeof import('$lib/ipc')>()),
  call: disk.call,
  items: (kind: CollectionName) => ({
    list: async () => structuredClone(disk.lists[kind]),
    save: async (part: Partial<Item>) => {
      if (disk.fails) throw new Error('disk is full');
      const old = disk.lists[kind]!.find((x) => x.id === part.id);
      const saved = { ...(old ?? { createdAt: ++disk.time }), ...part, updatedAt: ++disk.time } as unknown as Item;
      disk.lists[kind] = old ? disk.lists[kind]!.map((x) => (x === old ? saved : x)) : [...disk.lists[kind]!, saved];
      disk.listeners.forEach((fn) => fn());
      return structuredClone(saved);
    },
    remove: async (id: string) => {
      disk.lists[kind] = disk.lists[kind]!.filter((x) => x.id !== id);
      disk.listeners.forEach((fn) => fn());
    },
    onChange: (fn: () => void) => (disk.listeners.add(fn), () => disk.listeners.delete(fn)),
  }),
}));

const note = (id: string, part: Partial<Note> = {}): Item => ({ id, title: id, body: '', color: '', pinned: false, createdAt: 1, updatedAt: ++disk.time, day: '', stage: 'none', cover: '', ...part });
const stored = (id: string) => disk.lists.notes!.find((n) => n.id === id);
const settle = async (ms = 0) => {
  await vi.advanceTimersByTimeAsync(ms);
  flushSync();
};
/** Titles of the cards of a day. Without a day those below the week. */
const cards = (day = '') => [...document.querySelectorAll(`[data-day="${day}"] [data-plan]`)].map((x) => x.getAttribute('title'));
const card = (id: string) => document.querySelector<HTMLElement>(`[data-plan="${id}"]`)!;
const labelled = (label: string) => document.querySelector<HTMLElement>(`[aria-label="${label}"]`)!;
const press = async (target: Element, key: string, ctrlKey = false) => {
  target.dispatchEvent(new KeyboardEvent('keydown', { key, ctrlKey, bubbles: true, cancelable: true }));
  await settle();
};

// jsdom has neither of them.
Element.prototype.animate ??= () => ({ cancel() {} }) as unknown as Animation;
vi.stubGlobal('IntersectionObserver', class { observe() {} disconnect() {} });

let page: Record<string, unknown>;
beforeEach(async () => {
  // A Thursday, so the week reaches into the next year.
  vi.useFakeTimers({ now: new Date(2026, 11, 31, 10) });
  setLanguage('de');
  app.settings = defaultSettings();
  disk.fails = false;
  disk.appointments = [];
  disk.call.mockClear();
  disk.lists = {
    notes: [note('Party', { day: '2026-12-31', stage: 'ready' }), note('Regal', { stage: 'idea' }), note('Nur Text'), note('Neujahr', { day: '2027-01-01' })],
    tasks: [{ id: 't', title: 'Backup', due: '2027-01-02', done: false, order: 1, doneAt: 0 }],
    reminders: [],
  };
  toasts.length = 0;
  unsaved.clear();
  hub.tabs.notes = 'week';
  page = mount(Notes, { target: document.body });
  await settle();
});
afterEach(async () => {
  await unmount(page);
  document.body.innerHTML = '';
  hub.tabs = {};
  vi.useRealTimers();
});

describe('week', () => {
  it('shows plans on their day and those without one below', () => {
    expect(document.querySelector('.week h2')!.textContent).toBe('28. Dezember bis 3. Januar 2027KW 53');
    expect(cards('2026-12-31')).toEqual(['Party']);
    expect(cards('2027-01-01')).toEqual(['Neujahr']);
    expect(cards()).toEqual(['Regal']);
    expect(labelled('Donnerstag, 31. Dezember, heute')).not.toBeNull();
  });

  it('moves a plan with the keyboard and follows it into the next week', async () => {
    card('Neujahr').focus();
    for (let i = 0; i < 3; i++) await press(card('Neujahr'), 'ArrowRight', true);
    expect(stored('Neujahr')!.day).toBe('2027-01-04');
    expect(cards('2027-01-04')).toEqual(['Neujahr']);
    expect(document.activeElement).toBe(card('Neujahr'));
    expect(document.querySelector('[role="status"]')!.textContent).toBe('Neujahr: Montag, 4. Januar');
    await press(card('Neujahr'), 'ArrowDown', true);
    // Without a stage it would be a plain note again.
    expect(stored('Neujahr')).toMatchObject({ day: '', stage: 'idea' });
    await press(card('Neujahr'), 'ArrowRight');
    expect(stored('Neujahr')!.day).toBe('');
  });

  it('puts a plan back when the move cannot be saved', async () => {
    disk.fails = true;
    card('Party').dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowLeft', ctrlKey: true, bubbles: true }));
    flushSync();
    expect(cards('2026-12-30')).toEqual(['Party']);
    await settle();
    expect(cards('2026-12-31')).toEqual(['Party']);
    expect(toasts.at(-1)!.text).toBe('Das hat nicht geklappt: disk is full');
  });

  it('creates a plan with a picture and keeps its title through a failure', async () => {
    labelled('Plan für Samstag, 2. Januar anlegen').click();
    await settle();
    const created = disk.lists.notes!.at(-1)!;
    expect(created).toMatchObject({ day: '2027-01-02', stage: 'idea', cover: autoCover(created.id) });
    const title = labelled('Titel des Plans') as HTMLInputElement;
    expect(document.activeElement).toBe(title);
    title.value = 'Neujahrslauf';
    title.dispatchEvent(new InputEvent('input', { bubbles: true }));
    disk.fails = true;
    await press(title, 'Enter');
    expect(labelled('Titel des Plans')).not.toBeNull();
    disk.fails = false;
    await finishWork();
    expect(stored(created.id)!.title).toBe('Neujahrslauf');
    await press(title, 'Enter');
    expect(cards('2027-01-02')).toEqual(['Neujahrslauf']);
    expect(document.activeElement).toBe(card(created.id));
  });

  it('hands an unsaved title over to the editor', async () => {
    labelled('Plan für Samstag, 2. Januar anlegen').click();
    await settle();
    const { id } = disk.lists.notes!.at(-1)!;
    const title = labelled('Titel des Plans') as HTMLInputElement;
    title.value = 'Zahnarzt';
    title.dispatchEvent(new InputEvent('input', { bubbles: true }));
    disk.fails = true;
    hub.tabs.notes = 'write';
    hub.note = id;
    await settle();
    expect(document.querySelector<HTMLInputElement>('.sheet input')!.value).toBe('Zahnarzt');
    // The note is on show, so there is nothing to ask about.
    expect(unsaved.get(`note ${id}`)!.place).toBe('open');
  });

  it('forgets a new plan without a title after Escape', async () => {
    labelled('Plan ohne Tag anlegen').click();
    await settle();
    expect(cards()).toHaveLength(2);
    await press(labelled('Titel des Plans'), 'Escape');
    expect(document.activeElement).toBe(labelled('Plan ohne Tag anlegen'));
    await settle(1000);
    expect(cards()).toEqual(['Regal']);
    expect(disk.lists.notes).toHaveLength(4);
  });

  it('shows appointments above the rest of their day and joins the next meeting', async () => {
    const one = (id: string, day: string, from: string, to: string, part: Partial<Appointment> = {}): Appointment => ({
      id, calendar: 'c', color: '#123456', title: id, place: '', allDay: false, start: `${day}T${from}`, end: `${day}T${to}`,
      startAt: new Date(`${day}T${from}`).getTime(), endAt: new Date(`${day}T${to}`).getTime(), joinName: 'Zoom', joinHost: 'zoom.us', ...part,
    });
    disk.appointments = [
      one('Vorbei', '2026-12-31', '08:00', '09:00'),
      one('Jetzt', '2026-12-31', '09:30', '10:30', { place: 'Raum 2' }),
      one('Später', '2026-12-31', '12:00', '13:00'),
      one('Messe', '2026-12-31', '00:00', '00:00', { allDay: true, end: '2027-01-02T00:00', endAt: new Date('2027-01-02T00:00').getTime(), joinName: '' }),
      one('', '2027-01-02', '09:00', '10:00', { joinName: '' }),
    ];
    await unmount(page);
    page = mount(Notes, { target: document.body });
    await settle();
    const of = (day: string) => [...document.querySelectorAll(`[data-day="${day}"] .date`)];
    expect(of('2026-12-31').map((x) => x.querySelector('span')!.textContent!.trim())).toEqual(['Messe', '08:00 Vorbei', '09:30 Jetzt', '12:00 Später']);
    expect(of('2027-01-01').map((x) => x.textContent!.trim())).toEqual(['Messe']);
    // Above the task of that day.
    expect([...document.querySelectorAll('[data-day="2027-01-02"] li')].map((x) => x.classList.contains('date'))).toEqual([true, false]);
    expect(of('2027-01-02')[0]!.textContent).toContain('Termin ohne Titel');
    expect(of('2026-12-31')[2]!.getAttribute('title')).toBe('Jetzt\n09:30 bis 10:30\nRaum 2');
    expect(of('2026-12-31')[0]!.getAttribute('title')).toBe('Messe\n31. Dezember bis 1. Januar');

    const buttons = [...document.querySelectorAll<HTMLButtonElement>('.date button')];
    expect(buttons.map((b) => b.getAttribute('aria-label'))).toEqual(['Jetzt beitreten mit Zoom']);
    buttons[0]!.click();
    buttons[0]!.click();
    await settle();
    expect(disk.call.mock.calls.filter(([command]) => command === 'appointment_join')).toEqual([['appointment_join', { id: 'Jetzt' }]]);
  });

  it('asks for no appointments while the calendar is switched off', async () => {
    const asked = () => disk.call.mock.calls.filter(([command]) => command === 'calendar_events');
    expect(asked()).toEqual([['calendar_events', { from: '2026-12-28', to: '2027-01-04' }]]);
    app.settings = { ...app.settings, modules: { ...app.settings.modules, calendar: false } };
    await settle();
    labelled('Nächste Woche').click();
    await settle();
    expect(asked()).toHaveLength(1);
  });

  it('ticks off a task and opens a note', async () => {
    labelled('Backup').click();
    await settle();
    expect(disk.lists.tasks![0]).toMatchObject({ title: 'Backup', done: true });
    card('Party').click();
    await settle();
    expect(document.querySelector<HTMLInputElement>('.sheet input')!.value).toBe('Party');
  });

  it('gives a note its picture when it gets a stage while writing', async () => {
    hub.tabs.notes = 'write';
    flushSync();
    [...document.querySelectorAll<HTMLElement>('.side li button')].find((b) => b.textContent!.includes('Nur Text'))!.click();
    flushSync();
    const stage = labelled('Status') as HTMLSelectElement;
    stage.value = 'doing';
    stage.dispatchEvent(new Event('change', { bubbles: true }));
    await settle(500);
    expect(stored('Nur Text')).toMatchObject({ stage: 'doing', cover: autoCover('Nur Text') });
  });
});
