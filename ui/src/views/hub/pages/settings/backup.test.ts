import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { toasts, translated } from '$lib/components/toast.svelte';
import { setLanguage } from '$lib/state/i18n.svelte';
import type { BackupNote, BackupPreview, BackupResult, BackupState, BackupUndo } from '$lib/types';
import Backup from './Backup.svelte';
import { counted, noteText, remarksFor } from './backup';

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

const MB = 1024 ** 2;
const note = (id: BackupNote['id'], count: number, ...items: string[]): BackupNote => ({ id, count, items });
const state = (fields: Partial<BackupState> = {}): BackupState => ({
  parts: [{ id: 'settings', items: 1, bytes: 2048 }, { id: 'notes', items: 3, bytes: 4096 }, { id: 'lists', items: 0, bytes: 2 }, { id: 'media', items: 2, bytes: 600 * MB }],
  lastAt: 0, undo: null, result: null, ...fields,
});
const preview: BackupPreview = {
  createdAt: Date.UTC(2026, 11, 26, 12), version: '1.0.0', parts: state().parts,
  leftOut: [note('calendars', 1)], remarks: [note('services', 1, 'Matrix (matrix.example.org)'), note('damaged', 2)],
};
const result = (fields: Partial<BackupResult> = {}): BackupResult => ({ ok: true, undone: false, pending: false, parts: [], notes: [], ...fields });
const undo: BackupUndo = { importedAt: Date.UTC(2026, 11, 26, 12), undone: false, bytes: 5 * MB };

let page: Record<string, unknown> | undefined;
const settle = async () => {
  await new Promise((r) => setTimeout(r));
  flushSync();
};
const show = async (fields: Partial<BackupState> = {}) => {
  backend.answers.backup_state = () => state(fields);
  page = mount(Backup, { target: document.body });
  await settle();
};
const button = (label: string) => [...document.querySelectorAll('button')].filter((b) => b.ariaLabel === label || b.textContent?.trim() === label).at(-1)!;
const press = async (label: string) => {
  button(label).click();
  await settle();
};
const called = (cmd: string) => backend.calls.filter(([name]) => name === cmd).map(([, args]) => args);
const text = () => document.body.textContent ?? '';
const dialog = () => document.querySelector('dialog');
/** An answer that waits until the test wants it. */
function pending<T>() {
  let give!: (value: T) => void;
  let fail!: (error: Error) => void;
  const answer = new Promise<T>((done, no) => ((give = done), (fail = no)));
  return { answer, give, fail };
}

beforeEach(() => {
  setLanguage('de');
  backend.answers = {};
  backend.calls = [];
  HTMLDialogElement.prototype.showModal ??= () => {};
  HTMLDialogElement.prototype.close ??= () => {};
});
afterEach(async () => {
  if (page) await unmount(page);
  page = undefined;
  toasts.length = 0;
});

it('says what a remark means', () => {
  expect(noteText(note('modulesOn', 2, 'guard', 'messages'))).toBe('Wird eingeschaltet: Wächter, Nachrichten');
  expect(noteText(note('modulesOn', 1, 'future'))).toBe('Wird eingeschaltet: future');
  expect(noteText(note('services', 23, 'A', 'B'))).toBe('Neue Nachrichtendienste: A, B und 21 weitere');
  expect(noteText(note('services', 1, '{n} {items}'))).toBe('Neue Nachrichtendienste: {n} {items}');
  expect(noteText(note('kept', 1))).toBe('1 Eintrag war hier schon aktuell.');
  expect(noteText(note('kept', 2000))).toBe('2.000 Einträge waren hier schon aktuell.');
  expect(counted({ id: 'notes', items: 1 })).toBe('1 Notiz');
  expect(counted({ id: 'notes', items: 0 })).toBe('0 Notizen');
  expect([1, 3].map((items) => counted({ id: 'snippets', items }))).toEqual(['1 Textbaustein', '3 Textbausteine']);
});

it('only warns about parts that are chosen', () => {
  const remarks = [note('services', 1), note('iconsHidden', 1), note('pointerChanged', 1), note('widgets', 1), note('damaged', 1)];
  expect(remarksFor(remarks, ['widgets']).map((r) => r.id)).toEqual(['widgets', 'damaged']);
});

it('writes the chosen parts and leaves out large videos at first', async () => {
  await show();
  expect(text()).toContain('Noch keine Sicherung');
  await press('Sicherung erstellen');
  expect([...document.querySelectorAll('[role=checkbox]')].map((box) => box.ariaChecked)).toEqual(['true', 'true', 'false']);
  const work = pending();
  backend.answers.backup_create = () => work.answer;
  await press('Speichern unter');
  expect(called('backup_create')).toEqual([{ parts: ['settings', 'notes'] }]);
  backend.handlers.get('backup:progress')!({ stage: 'write', done: MB, total: 4 * MB } as never);
  await settle();
  expect(document.querySelector('[role=progressbar]')?.ariaValueNow).toBe('25');
  // While it runs, cancelling stops it and the dialog waits for that.
  await press('Abbrechen');
  expect(called('backup_cancel')).toHaveLength(1);
  work.fail(new Error('cancelled'));
  await settle();
  expect(dialog()?.querySelector('[role=alert]')).toBeNull();
  backend.answers.backup_create = () => ({ path: 'D:\\a.zip', bytes: 6144, leftOut: [note('calendars', 2)] });
  await press('Speichern unter');
  expect(text()).toContain('Sicherung gespeichert, 6,0 KB');
  expect(text()).toContain('2 Kalender sind nicht in der Datei');
});

it('keeps errors in the dialog, which covers a toast', async () => {
  await show();
  await press('Sicherung erstellen');
  backend.answers.backup_create = () => Promise.reject(new Error('another backup is running'));
  await press('Speichern unter');
  expect(dialog()?.querySelector('[role=alert]')?.textContent).toBe(translated('another backup is running'));
  expect(toasts).toHaveLength(0);
  await press('Abbrechen');
  expect(dialog()).toBeNull();
});

it('imports what is chosen and closes the file afterwards', async () => {
  await show();
  backend.answers.backup_open = () => preview;
  await press('Sicherung einspielen');
  expect(text()).toContain('Sicherung vom 26. Dezember 2026');
  expect(text()).toContain('Matrix (matrix.example.org)');
  await press('Einstellungen und aktuelles Aussehen');
  expect(text()).not.toContain('Matrix');
  expect(text()).toContain('2 beschädigte Einträge');
  await press('Ersetzen');
  backend.answers.backup_import = () => Promise.reject(new Error('the hub has unsaved work'));
  await press('Einspielen und neu starten');
  expect(called('backup_import')).toEqual([{ parts: ['notes', 'media'], mode: 'replace' }]);
  expect(dialog()?.querySelector('[role=alert]')?.textContent).toBe(translated('the hub has unsaved work'));
  expect(called('backup_close')).toHaveLength(0);
  await press('Abbrechen');
  expect(dialog()).toBeNull();
  expect(called('backup_close')).toHaveLength(1);
});

it('asks for another file when one cannot be used', async () => {
  await show();
  backend.answers.backup_open = () => Promise.reject(new Error('this is not a backup of NobleDesktop'));
  await press('Sicherung einspielen');
  expect(dialog()?.querySelector('[role=alert]')?.textContent).toContain(translated('this is not a backup of NobleDesktop'));
  backend.answers.backup_open = () => null;
  await press('Andere Datei wählen');
  expect(called('backup_open')).toHaveLength(2);
  expect(dialog()).toBeNull();
});

it('tells how an import has ended', async () => {
  await show({ undo, result: result({ parts: [{ id: 'notes', items: 3, bytes: 1 }], notes: [note('paths', 4)] }) });
  expect(text()).toContain('Sicherung eingespielt: 3 Notizen.');
  expect(text()).toContain('4 Apps oder Ordner gibt es hier nicht.');
  await press('Rückgängig machen');
  expect(called('backup_undo')).toHaveLength(0);
  await press('Rückgängig machen und neu starten');
  expect(called('backup_undo')).toHaveLength(1);
  await press('Jetzt löschen');
  await press('Jetzt löschen');
  expect(called('backup_undo_delete')).toHaveLength(1);
});

it('offers to give up an import that is still waiting', async () => {
  await show({ undo, result: result({ ok: false, pending: true }) });
  expect(text()).toContain('Noch nicht eingespielt.');
  expect(button('Sicherung einspielen').disabled).toBe(true);
  // The way back belongs to an older import and would take the place of the waiting one.
  expect(button('Rückgängig machen')).toBeUndefined();
  await press('Nicht mehr versuchen');
  expect(called('backup_close')).toHaveLength(1);
});
