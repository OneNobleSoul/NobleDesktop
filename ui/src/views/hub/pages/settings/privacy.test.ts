import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { defaultSettings } from '$lib/defaults';
import { app } from '$lib/state/app.svelte';
import { setLanguage } from '$lib/state/i18n.svelte';
import type { CalendarInfo, Env } from '$lib/types';
import Privacy from './Privacy.svelte';

const backend = vi.hoisted(() => ({ calendars: (): Promise<unknown> => Promise.resolve([]) }));
vi.mock('$lib/ipc', () => ({ call: (cmd: string) => (cmd === 'calendar_list' ? backend.calendars() : Promise.resolve()), on: () => () => {} }));

const calendar = (kind: 'link' | 'file', place: string, enabled = true) => ({ kind, place, enabled }) as CalendarInfo;
let page: ReturnType<typeof mount> | undefined;
/** The line that starts with this word. */
async function line(start: string): Promise<string> {
  page = mount(Privacy, { target: document.body });
  await new Promise((done) => setTimeout(done));
  flushSync();
  return [...document.querySelectorAll('li')].map((li) => li.textContent).find((text) => text.startsWith(start))!;
}

beforeEach(() => {
  setLanguage('de');
  app.settings = defaultSettings();
  app.env = { dataDir: 'C:\\x' } as Env;
  backend.calendars = () => Promise.resolve([]);
});
afterEach(async () => {
  if (page) await unmount(page);
  page = undefined;
});

it('says whether GitHub is asked for updates', async () => {
  expect(await line('Updates')).toContain('gerade ausgeschaltet');
  app.settings.startup.checkUpdates = true;
  flushSync();
  expect([...document.querySelectorAll('li')].some((li) => li.textContent.includes('einmal am Tag eine Anfrage an GitHub') && li.textContent.includes('Gerade eingeschaltet'))).toBe(true);
});

it('names every server a calendar is loaded from once, also of calendars that are hidden', async () => {
  backend.calendars = () => Promise.resolve([calendar('link', 'a.example'), calendar('link', 'a.example'), calendar('link', 'b.example', false), calendar('file', 'feiertage.ics')]);
  const text = await line('Kalender:');
  expect(text).toContain('eine Anfrage an a.example, b.example.');
  expect(text).not.toContain('feiertage');
});

it('says that nothing is loaded without a link, and while the calendar is off', async () => {
  backend.calendars = () => Promise.resolve([calendar('file', 'feiertage.ics')]);
  expect(await line('Kalender:')).toBe('Kalender: kein Link eingetragen, es wird nichts geladen.');
  app.settings.modules.calendar = false;
  flushSync();
  expect([...document.querySelectorAll('li')].map((li) => li.textContent)).toContain('Kalender: gerade ausgeschaltet, es wird nichts geladen.');
});

it('claims nothing about calendars it does not know', async () => {
  backend.calendars = () => Promise.reject(new Error('locked'));
  expect(await line('Kalender:')).toBe('Kalender: geladen werden nur die Links, die du selbst einträgst.');
});
