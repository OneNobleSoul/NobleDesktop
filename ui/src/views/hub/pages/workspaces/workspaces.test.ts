import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { toasts, translated } from '$lib/components/toast.svelte';
import { defaultSettings } from '$lib/defaults';
import { app } from '$lib/state/app.svelte';
import { setLanguage } from '$lib/state/i18n.svelte';
import type { Env, Workspace, WorkspaceEntry, WorkspaceState } from '$lib/types';
import { hub, open } from '../../state/hub.svelte';
import Workspaces from './Workspaces.svelte';

const backend = vi.hoisted(() => ({
  answers: {} as Record<string, (args: never) => unknown>,
  calls: [] as [cmd: string, args: unknown][],
  handlers: new Map<string, (payload: never) => void>(),
}));
vi.mock('$lib/ipc', () => ({
  isTauri: false,
  on: (event: string, handler: (payload: never) => void) => (backend.handlers.set(event, handler), () => backend.handlers.delete(event)),
  call: async (cmd: string, args: unknown) => {
    backend.calls.push([cmd, args]);
    return backend.answers[cmd]?.(args as never);
  },
}));

const entry = (id: string, fields: Partial<WorkspaceEntry> = {}): WorkspaceEntry => ({
  id, kind: 'app', name: `Programm ${id}`, target: `C:\\${id}.exe`, args: '', identity: '', window: { monitor: { name: 'Dell', nth: 0, index: 0, primary: true }, x: 0, y: 0, w: 0.5, h: 1, state: 'normal' }, ...fields,
});
const workspace = (id: string, fields: Partial<Workspace> = {}): Workspace => ({ id, name: id, entries: [entry('a'), entry('b')], look: '', hotkey: '', confirmed: true, ...fields });
const progress = (fields: Partial<WorkspaceState> = {}): WorkspaceState => ({ running: '', last: '', canUndo: false, results: [], ...fields });

let page: Record<string, unknown> | undefined;
const settle = async () => {
  await new Promise((r) => setTimeout(r));
  flushSync();
};
const show = async (list: Workspace[], state = progress()) => {
  backend.answers.workspaces_list = () => list;
  backend.answers.workspace_state = () => state;
  page = mount(Workspaces, { target: document.body });
  await settle();
};
const emit = async (event: string, payload: unknown) => {
  backend.handlers.get(event)?.(payload as never);
  await settle();
};
const button = (label: string) => [...document.querySelectorAll('button')].find((b) => b.ariaLabel === label || b.textContent?.trim() === label)!;
const press = async (label: string) => {
  button(label).click();
  await settle();
};
const called = (cmd: string) => backend.calls.filter(([c]) => c === cmd).map(([, args]) => args);
const text = () => document.body.textContent;

beforeEach(() => {
  setLanguage('de');
  app.settings = { ...defaultSettings(), language: 'de' };
  app.env = { monitors: [] } as unknown as Env;
  hub.tabs = {};
  backend.answers = { patch_settings: () => app.settings, hotkeys_taken: () => [], list_looks: () => [] };
  backend.calls.length = toasts.length = 0;
  HTMLDialogElement.prototype.showModal ??= () => {};
  HTMLDialogElement.prototype.close ??= () => {};
});
afterEach(async () => {
  if (page) await unmount(page);
  page = undefined;
  document.body.innerHTML = '';
});

it('starts one and tells what did not work', async () => {
  await show([workspace('Coden'), workspace('Schreiben')]);
  await press('Coden starten');
  expect(called('workspace_start')).toEqual([{ id: 'Coden' }]);

  await emit('workspace:state', progress({ running: 'Coden', last: 'Coden', results: [{ entry: 'a', name: 'Programm a', outcome: 'moved' }] }));
  expect(text()).toContain('Wird eingerichtet, 1 von 2 fertig');
  expect(button('Schreiben starten').disabled).toBe(true);

  const results = [{ entry: 'a', name: 'Programm a', outcome: 'moved' }, { entry: 'b', name: 'Programm b', outcome: 'denied' }] as WorkspaceState['results'];
  await emit('workspace:state', progress({ last: 'Coden', canUndo: true, results }));
  expect(text()).toContain('Programm b läuft als Administrator. Windows lässt es nicht verschieben.');
  expect(text()).not.toContain('Coden steht.');
  await press('Rückgängig');
  expect(called('workspace_undo')).toHaveLength(1);

  await emit('workspace:state', progress({ last: 'Coden', canUndo: true, results: results.slice(0, 1) }));
  expect(text()).toContain('Coden steht.');
});

it('never starts a workspace from a file, but shows everything it would run', async () => {
  await show([workspace('Fremd', { confirmed: false, hotkey: '', entries: [entry('a', { target: 'C:\\Windows\\cmd.exe', args: '/c "del x"\u202e' })] })]);
  expect(button('Fremd starten')).toBeUndefined();
  await press('Fremd prüfen');
  expect([...document.querySelectorAll('code')].map((c) => c.textContent)).toEqual(['C:\\Windows\\cmd.exe', '/c "del x"[U+202E]']);
  await press('Passt, freigeben');
  expect(called('workspace_confirm')).toEqual([{ id: 'Fremd' }]);
  expect(called('workspace_start')).toEqual([]);
});

it('asks when a start from elsewhere needs an answer, and only once', async () => {
  await show([workspace('Fremd', { confirmed: false })]);
  open('workspaces', { tab: 'Fremd' });
  await settle();
  expect(document.querySelector('dialog')?.ariaLabel ?? document.querySelector('dialog')?.getAttribute('aria-label')).toBe('Dieser Arbeitsbereich kommt aus einer Datei');
  await press('Später');
  expect(document.querySelector('dialog')).toBeNull();
  await press('Fremd prüfen');
  await press('Löschen');
  expect(called('workspace_remove')).toEqual([{ id: 'Fremd' }]);
  expect(document.querySelector('dialog')).toBeNull();
});

it('stays as it is when a start from elsewhere failed for another reason', async () => {
  open('workspaces', { tab: 'Coden' });
  await show([workspace('Coden')]);
  expect(document.querySelector('dialog')).toBeNull();
  expect(hub.tabs.workspaces).toBeUndefined();
});

it('says why nothing is shown and tries again', async () => {
  backend.answers.workspaces_list = () => Promise.reject(new Error('broken'));
  page = mount(Workspaces, { target: document.body });
  await settle();
  expect(text()).toContain('broken');
  backend.answers.workspaces_list = () => [];
  await press('Noch einmal');
  expect(text()).toContain('Noch kein Arbeitsbereich');
});

it('remembers the windows that are open', async () => {
  await show([]);
  backend.answers.workspace_capture = () => [{ ...entry('a'), title: 'Brief', minimized: false }, { ...entry('b'), title: 'Musik', minimized: true }];
  backend.answers.workspace_save = ({ workspace }: { workspace: Workspace }) => workspace;
  await press('Jetzige Anordnung merken');
  const name = document.querySelector<HTMLInputElement>('dialog input:not([type=checkbox])')!;
  name.value = '  Briefe ';
  name.dispatchEvent(new Event('input', { bubbles: true }));
  await settle();
  await press('Speichern');
  const [saved] = called('workspace_save') as [{ workspace: Workspace }];
  expect(saved.workspace).toMatchObject({ id: '', name: 'Briefe', entries: [{ target: 'C:\\a.exe' }] });
  expect(saved.workspace.entries).toHaveLength(1);
  expect(JSON.stringify(saved)).not.toContain('Brief"');
});

it('does not lose changes without asking', async () => {
  await show([workspace('Coden')]);
  await press('Coden bearbeiten');
  await press('Programm b entfernen');
  await press('Abbrechen');
  expect(text()).toContain('Änderungen verwerfen?');
  await press('Verwerfen');
  expect(called('workspace_save')).toEqual([]);
  expect(document.querySelector('dialog')).toBeNull();
});

it('puts the cursor into the field for a web page and the focus back afterwards', async () => {
  await show([]);
  await press('Selbst zusammenstellen');
  document.querySelector('dialog')!.open = true;
  button('Webseite').focus();
  await press('Webseite');
  const address = document.querySelector<HTMLInputElement>('.page input')!;
  expect(document.activeElement).toBe(address);
  address.value = 'example.org';
  address.dispatchEvent(new Event('input', { bubbles: true }));
  address.form!.requestSubmit();
  await settle();
  expect(document.querySelectorAll('dialog li')).toHaveLength(1);
  expect(document.activeElement).toBe(button('Webseite'));
});

it('keeps a dialog open with what went wrong', async () => {
  await show([workspace('Coden')]);
  backend.answers.workspace_save = () => Promise.reject(new Error('these start parameters do not work'));
  await press('Coden bearbeiten');
  await press('Speichern');
  expect(document.querySelector('dialog [role=alert]')?.textContent).toBe(translated('these start parameters do not work'));
  expect(button('Speichern').disabled).toBe(false);
  expect(toasts).toHaveLength(0);
});
