import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { toasts } from '$lib/components/toast.svelte';
import { defaultSettings } from '$lib/defaults';
import { app } from '$lib/state/app.svelte';
import { setLanguage } from '$lib/state/i18n.svelte';
import { CALENDAR_PROBLEMS, type CalendarInfo } from '$lib/types';
import Calendars from './Calendars.svelte';
import { refusal, trouble } from './problems';

const backend = vi.hoisted(() => ({ call: vi.fn(), tell: undefined as ((list: unknown) => void) | undefined }));
vi.mock('$lib/ipc', async (original) => ({
  ...(await original<typeof import('$lib/ipc')>()),
  call: backend.call,
  on: (event: string, handler: (list: unknown) => void) => {
    if (event === 'calendars') backend.tell = handler;
    return () => {};
  },
}));

const LINK = 'https://calendar.example.org/secret-4711/basic.ics';
const one = (id: string, part: Partial<CalendarInfo> = {}): CalendarInfo => ({
  id, name: id, color: '#123456', enabled: true, remind: true, kind: 'link', place: 'calendar.example.org', encrypted: true, updatedAt: Date.now() - 12 * 60_000, problem: '', events: 3, skipped: 0, ...part,
});
let list: CalendarInfo[];
let answer: unknown;
let page: Record<string, unknown> | undefined;

const settle = async (ms = 0) => {
  await vi.advanceTimersByTimeAsync(ms);
  flushSync();
};
async function open(): Promise<void> {
  page = mount(Calendars, { target: document.body });
  await settle();
}
const text = () => document.body.textContent!.replace(/\s+/g, ' ');
const button = (name: string) => [...document.querySelectorAll('button')].find((b) => (b.getAttribute('aria-label') ?? b.textContent!).trim() === name)!;
const link = () => document.querySelector<HTMLInputElement>('form input')!;
const calls = (command: string) => backend.call.mock.calls.filter(([name]) => name === command).map(([, args]) => args);
function paste(value: string, input = link()): void {
  input.value = value;
  input.dispatchEvent(new InputEvent('input', { bubbles: true }));
  flushSync();
  input.form!.requestSubmit();
  input.form!.requestSubmit();
}

beforeEach(() => {
  vi.useFakeTimers({ now: new Date(2027, 0, 14, 10) });
  setLanguage('de');
  app.settings = defaultSettings();
  toasts.length = 0;
  list = [];
  answer = { calendar: null, problem: 'denied' };
  backend.call.mockReset().mockImplementation(async (command: string) => (command === 'calendar_list' ? list : command === 'pick_file' ? 'C:\\Termine\\x.ics' : answer));
});
afterEach(async () => {
  if (page) await unmount(page);
  page = undefined;
  document.body.innerHTML = '';
  vi.useRealTimers();
});

describe('problems', () => {
  it('have a sentence each, in both languages', () => {
    for (const language of ['de', 'en'] as const) {
      setLanguage(language);
      const texts = CALENDAR_PROBLEMS.filter((code) => code).map((code) => refusal(code));
      expect(texts.every((x) => x.endsWith('.'))).toBe(true);
      expect(new Set(texts).size).toBe(texts.length);
    }
    expect(refusal('')).toBe('');
  });
  it('tell from when the appointments are', () => {
    expect(trouble({ problem: 'offline', kind: 'link' }, '10:12')).toBe('Keine Verbindung. Du siehst den Stand von 10:12.');
    expect(trouble({ problem: 'offline', kind: 'link' }, '')).toBe('Keine Verbindung. Prüfe das Internet und den Link.');
    expect(trouble({ problem: 'format', kind: 'file' }, '10:12')).toBe('In dieser Datei steckt kein Kalender.');
  });
});

describe('calendars', () => {
  it('adds a link once and shows why it does not work', async () => {
    await open();
    expect(text()).toContain('Deine Termine neben deinen Notizen');
    paste(` ${LINK} `);
    await settle();
    expect(calls('calendar_add')).toEqual([{ draft: { link: LINK, path: '', name: '', color: '' } }]);
    expect(document.querySelector('[role="alert"]')!.textContent).toBe('Der Server verlangt eine Anmeldung. Nimm den geheimen Link, nicht die Adresse der Webseite.');
    expect(link().value).toContain(LINK);

    answer = { calendar: one('Arbeit'), problem: '' };
    paste(LINK);
    await settle();
    backend.tell!([one('Arbeit')]);
    flushSync();
    expect(text()).toContain('calendar.example.org · Vor 12 Minuten geladen');
    // The secret is gone from the page.
    expect(link().value).toBe('');
    expect(document.body.innerHTML).not.toContain('secret-4711');
  });

  it('tells apart what is wrong with a file', async () => {
    answer = { calendar: null, problem: 'format' };
    await open();
    button('Datei wählen').click();
    await settle();
    expect(calls('calendar_add')).toEqual([{ draft: { link: '', path: 'C:\\Termine\\x.ics', name: '', color: '' } }]);
    expect(document.querySelector('[role="alert"]')!.textContent).toBe('In dieser Datei steckt kein Kalender.');
    expect(link().getAttribute('aria-invalid')).toBeNull();
  });

  it('shows what is wrong with one and changes it', async () => {
    list = [one('Arbeit', { problem: 'offline', encrypted: false, skipped: 1 }), one('Neu', { updatedAt: 0, skipped: 1200 })];
    await open();
    expect(text()).toContain('Keine Verbindung. Du siehst den Stand von 09:48.');
    expect(text()).toContain('Unverschlüsselt: im selben Netz können andere mitlesen.');
    expect(text()).toContain('1 Eintrag konnte nicht vollständig gelesen werden.');
    expect(text()).toContain('Noch nicht geladen');
    expect(text()).toContain('1.200 Einträge konnten nicht vollständig gelesen werden.');

    button('Arbeit anzeigen').click();
    button('Arbeit bearbeiten').click();
    flushSync();
    paste(LINK, document.querySelector<HTMLInputElement>('.edit form input')!);
    await settle();
    expect(calls('calendar_update')).toEqual([{ id: 'Arbeit', change: { enabled: false } }, { id: 'Arbeit', change: { link: LINK } }]);
    expect(document.querySelector('.edit [role="alert"]')!.textContent).toContain('Anmeldung');
  });

  it('takes no more than ten', async () => {
    list = Array.from({ length: 10 }, (_, i) => one(`k${i}`));
    await open();
    expect(document.querySelector('form')).toBeNull();
    expect(text()).toContain('Mehr als 10 Kalender gehen nicht. Entferne zuerst einen.');
  });

  it('tries again when the list cannot be read', async () => {
    backend.call.mockRejectedValueOnce(new Error('damaged'));
    await open();
    expect(text()).toContain('Die Kalender lassen sich nicht lesen');
    button('Noch einmal').click();
    await settle();
    expect(text()).toContain('Deine Termine neben deinen Notizen');
  });

  it('keeps a reminder time that is not on the list', async () => {
    app.settings = { ...app.settings, calendar: { ...app.settings.calendar, remindMin: 45 } };
    await open();
    const select = document.querySelector('select')!;
    expect([...select.options].map((x) => x.value)).toEqual(['0', '5', '10', '15', '30', '45']);
    expect(select.value).toBe('45');
  });

  it('is empty while it is switched off', async () => {
    app.settings = { ...app.settings, modules: { ...app.settings.modules, calendar: false } };
    await open();
    expect(text()).toContain('Der Kalender ist ausgeschaltet');
    expect(document.querySelector('form')).toBeNull();
  });
});
