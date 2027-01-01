import { flushSync, mount, unmount, type Component } from 'svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { toasts } from '$lib/components/toast.svelte';
import { defaultSettings } from '$lib/defaults';
import { app, flushSettings } from '$lib/state/app.svelte';
import { setLanguage } from '$lib/state/i18n.svelte';
import type { Env, InstalledApp, Look, Reminder, Settings, Task } from '$lib/types';
import Onboarding from './onboarding/Onboarding.svelte';
import Apps from './pages/apps/Apps.svelte';
import Messages from './pages/capture/Messages.svelte';
import Reminders from './pages/focus/Reminders.svelte';
import Tasks from './pages/focus/Tasks.svelte';
import { deleteLook } from './pages/looks/actions';
import Hotkeys from './pages/settings/Hotkeys.svelte';
import Widgets from './pages/widgets/Widgets.svelte';

const backend = vi.hoisted(() => ({
  answers: {} as Record<string, (args: never) => unknown>,
  calls: [] as [cmd: string, args: unknown][],
  handlers: new Map<string, (payload: never) => void>(),
}));

vi.mock('$lib/ipc', async () => {
  const call = async (cmd: string, args: unknown) => {
    backend.calls.push([cmd, args]);
    return backend.answers[cmd]?.(args as never);
  };
  const on = (event: string, handler: (payload: never) => void) => (backend.handlers.set(event, handler), () => backend.handlers.delete(event));
  return {
    call, on, isTauri: false,
    items: (kind: string) => ({ list: () => call('items_list', { kind }), save: (item: unknown) => call('items_save', { kind, item }), remove: (id: string) => call('items_delete', { kind, id }), onChange: () => () => {} }),
  };
});

// These pictures of widgets need more of a browser than jsdom has.
vi.mock('./mini/MiniDesk.svelte', () => ({ default: () => ({}) }));
vi.mock('./pages/widgets/WidgetThumb.svelte', () => ({ default: () => ({}) }));

/** Saved settings set the language again, so it has to be in them. */
const german = (): Settings => ({ ...defaultSettings(), language: 'de' });
let page: Record<string, unknown> | undefined;
const show = async (view: Component) => {
  page = mount(view, { target: document.body });
  await settle();
};
const settle = async () => {
  await new Promise((r) => setTimeout(r));
  flushSync();
};
const button = (label: string) => [...document.querySelectorAll('button')].find((b) => b.ariaLabel === label || b.textContent?.trim() === label)!;
const press = async (label: string) => {
  button(label).click();
  await settle();
};
const called = (cmd: string) => backend.calls.filter(([c]) => c === cmd).map(([, args]) => args);

beforeEach(() => {
  setLanguage('de');
  app.settings = german();
  backend.answers = { patch_settings: () => app.settings };
  backend.calls.length = toasts.length = 0;
  HTMLDialogElement.prototype.showModal ??= () => {};
  HTMLDialogElement.prototype.close ??= () => {};
});
afterEach(async () => {
  if (page) await unmount(page);
  page = undefined;
  document.body.innerHTML = '';
});

describe('apps', () => {
  const installed = (name: string, system: boolean): InstalledApp => ({ id: name, name, publisher: 'Microsoft', version: '', bytes: 1, installedAt: '', exe: '', system });

  it('warns about parts other programs need and starts the uninstaller', async () => {
    backend.answers.apps_installed = () => [installed('Visual C++ Runtime', true)];
    await show(Apps);
    expect(document.querySelector('li')!.textContent).toContain('Baustein oder Treiber');
    await press('Deinstallieren');
    expect(document.querySelector('dialog')!.textContent).toContain('Andere Programme oder Geräte brauchen es vielleicht.');
    await press('Deinstallation starten');
    expect(called('app_uninstall')).toEqual([{ id: 'Visual C++ Runtime' }]);
    expect(document.querySelector('dialog')).toBeNull();
  });

  it('does not warn about ordinary programs', async () => {
    backend.answers.apps_installed = () => [installed('Editor', false)];
    await show(Apps);
    expect(document.querySelector('li')!.textContent).not.toContain('Treiber');
    await press('Deinstallieren');
    expect(document.querySelector('dialog')!.textContent).not.toContain('Andere Programme');
  });
});

it('says that removing a message service deletes its login', async () => {
  const service = { id: 'chat', name: 'Chat', url: 'https://chat.example.org/', enabled: true };
  app.settings = { ...german(), messages: [service] };
  backend.answers.messages_unread = () => [];
  await show(Messages);
  await press('Chat entfernen');
  expect(document.querySelector('dialog')!.textContent).toContain('Anmeldung bei Chat auf diesem PC');
  await press('Abbrechen');
  expect(app.settings.messages).toHaveLength(1);
  await press('Chat entfernen');
  await press('Entfernen');
  expect(app.settings.messages).toEqual([]);
});

describe('hotkeys', () => {
  const row = (label: string) => [...document.querySelectorAll('.row')].find((r) => r.textContent!.includes(label))!.textContent;

  it('marks combinations another program holds', async () => {
    const { hotkeys } = app.settings;
    backend.answers.hotkeys_taken = () => [hotkeys.mixer];
    await show(Hotkeys);
    expect(row('Lautstärkemixer')).toContain('Von einem anderen Programm belegt');
    expect(row('Schnellsuche')).not.toContain('belegt');
    expect(button('Lautstärkemixer: von einem anderen Programm belegt, Kürzel ändern')).toBeDefined();
    backend.handlers.get('hotkeys:taken')!([hotkeys.palette] as never);
    flushSync();
    expect(row('Lautstärkemixer')).not.toContain('belegt');
    expect(row('Schnellsuche')).toContain('Von einem anderen Programm belegt');
  });

  it('prefers an event to an answer that comes later', async () => {
    const { hotkeys } = app.settings;
    let answer!: (list: string[]) => void;
    backend.answers.hotkeys_taken = () => new Promise((r) => (answer = r));
    await show(Hotkeys);
    backend.handlers.get('hotkeys:taken')!([] as never);
    answer([hotkeys.mixer]);
    await settle();
    expect(row('Lautstärkemixer')).not.toContain('belegt');
  });
});

it('undo brings a widget back without moving the others', async () => {
  const widget = (id: string, kind: string, x: number) => ({ id, kind, monitor: 0, x, y: 0.1, w: 200, h: 200, config: {} });
  const place = (widgets: Settings['appearance']['widgets']) => (app.settings.appearance = { ...app.settings.appearance, widgets });
  app.env = { monitors: [] } as unknown as Env;
  place([widget('c', 'clock', 0.1), widget('m', 'moon', 0.8)]);
  await show(Widgets);
  await press('Uhr: Entfernen');
  expect(app.settings.appearance.widgets.map((w) => w.id)).toEqual(['m']);
  place([widget('m', 'moon', 0.3)]);
  toasts[0]!.action!.run();
  expect(app.settings.appearance.widgets.map((w) => [w.id, w.x])).toEqual([['c', 0.1], ['m', 0.3]]);
});

describe('the welcome', () => {
  const stored = () => called('patch_settings').map((args) => (args as { patch: Partial<Settings> }).patch);
  beforeEach(async () => {
    backend.answers.list_looks = () => [];
    await show(Onboarding);
    await press('Weiter');
    await press('Weiter');
  });

  it('lets the user keep the pointer of Windows', async () => {
    await press('Mauszeiger');
    expect(app.settings.modules.cursor).toBe(false);
  });

  it('proposes to hide the desktop icons and stores it only at the end', async () => {
    expect(button('Desktop-Symbole ausblenden').ariaChecked).toBe('true');
    await flushSettings();
    expect(app.settings.desktop.hideIcons).toBe(false);
    expect(stored().some((patch) => patch.desktop)).toBe(false);
    await press('Desktop einrichten');
    await vi.waitFor(() => expect(stored().at(-1)).toEqual({ onboarded: true, startup: { checkUpdates: true }, desktop: { hideIcons: true } }));
  });

  it('leaves the icons alone when the user says so', async () => {
    await press('Desktop-Symbole ausblenden');
    await press('Zurück');
    await press('Weiter');
    await press('Desktop einrichten');
    await vi.waitFor(() => expect(stored().at(-1)).toEqual({ onboarded: true, startup: { checkUpdates: true }, desktop: { hideIcons: false } }));
  });
});

it('asks for updates only after the end of the welcome, as the switch shows it', async () => {
  // Changes of the tests before are still waiting.
  await flushSettings();
  backend.calls.length = 0;
  app.settings = { ...german(), onboarded: false };
  backend.answers.list_looks = () => [];
  await show(Onboarding);
  await press('Weiter');
  await press('Weiter');
  expect(button('Nach Updates suchen').getAttribute('aria-checked')).toBe('true');
  // The list above it scrolls in a small window, and what is out of sight is no question.
  expect(button('Nach Updates suchen').closest('.body')).toBeNull();
  await press('Nach Updates suchen');
  await press('Nach Updates suchen');
  expect(called('patch_settings')).toEqual([]);
  await press('Desktop einrichten');
  await settle();
  expect(called('patch_settings')).toEqual([{ patch: { onboarded: true, startup: { checkUpdates: true }, desktop: { hideIcons: true } } }]);
});

describe('deleting', () => {
  const task: Task = { id: 't', title: 'Backup', done: false, due: '2000-01-01', order: 1, createdAt: 1, doneAt: 0 };
  const reminder: Reminder = { id: 'r', text: 'Tee', at: '2030-01-01T09:00', repeat: 'none', enabled: true, lastFired: 0 };
  const look = { id: 'l', name: 'Nacht' } as Look;
  const cases: [string, string, () => Promise<unknown>][] = [
    ['task', 'Aufgabe gelöscht', async () => (await show(Tasks), press('Löschen'))],
    ['reminder', 'Erinnerung gelöscht', async () => (await show(Reminders), press('Tee löschen'))],
    ['look', 'Nacht gelöscht', () => deleteLook(look)],
  ];
  beforeEach(() => {
    backend.answers.items_list = ({ kind }: { kind: string }) => (kind === 'tasks' ? [task] : [reminder]);
    backend.answers.list_looks = () => [];
  });

  it.each(cases)('a %s that stays is not reported as deleted', async (_, text, remove) => {
    backend.answers.items_delete = backend.answers.delete_look = () => Promise.reject(new Error('disk is full'));
    await remove();
    expect(toasts.map((x) => x.text)).toEqual(['Das hat nicht geklappt: disk is full']);
    toasts.length = 0;
    backend.answers.items_delete = backend.answers.delete_look = () => null;
    if (page) await unmount(page);
    document.body.innerHTML = '';
    await remove();
    expect(toasts.map((x) => x.text)).toEqual([text]);
  });
});
