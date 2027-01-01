import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { toasts } from '$lib/components/toast.svelte';
import { setLanguage } from '$lib/state/i18n.svelte';
import { unsaved } from '$lib/state/unsaved.svelte';
import type { Note } from '$lib/types';
import NoteWidget, { NoteDraft } from '$lib/widgets/kinds/Note.svelte';
import { finishWork } from '../../state/closing';
import { open } from '../../state/hub.svelte';
import Notes from './Notes.svelte';

/** Stored notes. Saving merges the given fields and sets the time, like the backend does. */
const disk = vi.hoisted(() => ({
  notes: [] as Note[],
  time: 100,
  fails: false,
  /** Holds saves back until it resolves. */
  slow: undefined as Promise<void> | undefined,
  sent: [] as Partial<Note>[],
  removed: [] as string[],
  listeners: new Set<() => void>(),
}));

vi.mock('$lib/ipc', async (original) => {
  const changed = () => disk.listeners.forEach((fn) => fn());
  return {
    ...(await original<typeof import('$lib/ipc')>()),
    call: async () => ({}),
    items: () => ({
      list: async () => structuredClone(disk.notes),
      save: async (part: Partial<Note>) => {
        disk.sent.push(structuredClone(part));
        await disk.slow;
        if (disk.fails) throw new Error('disk is full');
        const old = disk.notes.find((n) => n.id === part.id);
        const saved = { ...(old ?? note('new')), ...part, updatedAt: ++disk.time };
        disk.notes = [...disk.notes.filter((n) => n.id !== saved.id), saved];
        changed();
        return structuredClone(saved);
      },
      remove: async (id: string) => {
        if (disk.fails) throw new Error('disk is full');
        disk.removed.push(id);
        disk.notes = disk.notes.filter((n) => n.id !== id);
        changed();
      },
      onChange: (fn: () => void) => (disk.listeners.add(fn), () => disk.listeners.delete(fn)),
    }),
  };
});

const note = (id: string, part: Partial<Note> = {}): Note => ({ id, title: 'Alt', body: 'Text', color: '', pinned: false, createdAt: 1, updatedAt: 1, day: '', stage: 'none', cover: '', ...part });
/** A change made by another window. */
const elsewhere = (id: string, part: Partial<Note>) => {
  disk.notes = disk.notes.map((n) => (n.id === id ? { ...n, ...part, updatedAt: ++disk.time } : n));
  disk.listeners.forEach((fn) => fn());
};
const settle = async () => {
  await vi.advanceTimersByTimeAsync(0);
  flushSync();
};
const field = (selector: string) => document.querySelector<HTMLTextAreaElement>(selector)!;
const type = (selector: string, value: string) => {
  field(selector).value = value;
  field(selector).dispatchEvent(new InputEvent('input', { bubbles: true }));
  flushSync();
};
const button = (label: string) => [...document.querySelectorAll('button')].find((b) => b.ariaLabel === label || b.textContent === label)!;

beforeEach(() => {
  vi.useFakeTimers();
  setLanguage('de');
  // The list outlives a test, so the time has to go on.
  Object.assign(disk, { notes: [note('a', { updatedAt: ++disk.time })], fails: false, slow: undefined, sent: [], removed: [] });
  disk.listeners.clear();
  unsaved.clear();
  toasts.length = 0;
});
afterEach(() => vi.useRealTimers());

describe('NoteDraft', () => {
  it('sends only what was changed', async () => {
    const draft = new NoteDraft(note('a'));
    draft.change({ body: 'n' });
    draft.change({ body: 'neu' });
    expect(disk.sent).toEqual([]);
    await vi.advanceTimersByTimeAsync(500);
    expect(disk.sent).toEqual([{ id: 'a', body: 'neu' }]);
    draft.change({ pinned: true });
    await draft.flush();
    expect(disk.sent[1]).toEqual({ id: 'a', pinned: true });
    expect(draft.dirty).toBe(false);
  });

  it('keeps a title that was changed elsewhere while the text was written', async () => {
    const draft = new NoteDraft(note('a'));
    draft.change({ body: 'neu' });
    elsewhere('a', { title: 'Vom Desktop' });
    draft.take(disk.notes[0]!);
    expect(draft.note.title).toBe('Alt');
    await draft.flush();
    expect(draft.note).toMatchObject({ title: 'Vom Desktop', body: 'neu' });
  });

  it('takes over newer versions only', async () => {
    const draft = new NoteDraft(note('a'));
    draft.take(note('a', { body: 'neuer', updatedAt: 5 }));
    expect(draft.note.body).toBe('neuer');
    draft.take(note('a', { body: 'alt', updatedAt: 4 }));
    expect(draft.note.body).toBe('neuer');
    draft.change({ body: 'meins' });
    await draft.flush();
    // A list that was loaded before the save arrives late.
    draft.take(note('a', { body: 'neuer', updatedAt: 5 }));
    expect(draft.note.body).toBe('meins');
  });

  it('does not take over while a save is running, and saves one after the other', async () => {
    let release!: () => void;
    disk.slow = new Promise((r) => (release = r));
    const draft = new NoteDraft(note('a'));
    draft.change({ body: 'eins' });
    const saving = draft.flush();
    draft.take(note('a', { body: 'fremd', updatedAt: 50 }));
    draft.change({ body: 'zwei' });
    void draft.flush();
    expect(draft.dirty).toBe(true);
    expect(draft.note.body).toBe('zwei');
    expect(disk.sent).toHaveLength(1);
    release();
    await saving;
    expect(disk.sent.map((s) => s.body)).toEqual(['eins', 'zwei']);
    expect(draft.note.body).toBe('zwei');
  });

  it('tries again after a failure, also when it is closed', async () => {
    disk.fails = true;
    const draft = new NoteDraft(note('a'));
    draft.change({ title: 'Neu' });
    await vi.advanceTimersByTimeAsync(500);
    draft.change({ body: 'neu' });
    await draft.flush();
    expect(draft.dirty).toBe(true);
    disk.fails = false;
    await vi.advanceTimersByTimeAsync(10_000);
    expect(disk.sent.at(-1)).toEqual({ id: 'a', title: 'Neu', body: 'neu' });
    expect(draft.dirty).toBe(false);

    disk.fails = true;
    draft.change({ body: 'gerade noch' });
    await draft.close();
    expect(draft.dirty).toBe(true);
    // Whoever opens the note again goes on with it.
    expect(NoteDraft.open(note('a'))).toBe(draft);
    await draft.close();
    disk.fails = false;
    await vi.advanceTimersByTimeAsync(10_000);
    expect(disk.notes[0]!.body).toBe('gerade noch');
    expect(NoteDraft.open(disk.notes[0]!)).not.toBe(draft);
    const { length } = disk.sent;
    await vi.advanceTimersByTimeAsync(60_000);
    expect(disk.sent).toHaveLength(length);
  });

  it('waits for the next attempt while saving fails, instead of trying with every letter', async () => {
    disk.fails = true;
    const draft = new NoteDraft(note('a'));
    for (const body of ['n', 'ne', 'neu']) {
      draft.change({ body });
      await vi.advanceTimersByTimeAsync(600);
    }
    expect(disk.sent).toHaveLength(1);
    expect(toasts).toHaveLength(1);
    disk.fails = false;
    await vi.advanceTimersByTimeAsync(10_000);
    expect(disk.notes[0]!.body).toBe('neu');
  });

  it('forgets what was thrown away, also in the middle of a save', async () => {
    let release!: () => void;
    disk.slow = new Promise((r) => (release = r));
    disk.fails = true;
    const draft = new NoteDraft(note('a'));
    draft.change({ body: 'neu' });
    const saving = draft.close();
    draft.discard();
    // What is shown is what the backend has.
    expect(draft.note.body).toBe(note('a').body);
    release();
    await saving;
    await vi.advanceTimersByTimeAsync(60_000);
    expect(disk.sent).toHaveLength(1);
    expect(unsaved.size).toBe(0);
  });

  it('waits for a running save before the note is deleted', async () => {
    let release!: () => void;
    disk.slow = new Promise((r) => (release = r));
    const draft = new NoteDraft(note('a'));
    draft.change({ body: 'neu' });
    void draft.flush();
    const paused = vi.fn();
    void draft.pause().then(paused);
    await vi.advanceTimersByTimeAsync(0);
    expect(paused).not.toHaveBeenCalled();
    disk.fails = true;
    release();
    await vi.advanceTimersByTimeAsync(60_000);
    expect(paused).toHaveBeenCalled();
    draft.resume(true);
    await draft.close();
    expect(disk.sent).toHaveLength(1);
  });
});

describe('notes page', () => {
  let page: Record<string, unknown>;
  beforeEach(async () => {
    page = mount(Notes, { target: document.body });
    await settle();
  });
  afterEach(async () => {
    await unmount(page);
    document.body.innerHTML = '';
  });

  it('shows what the desktop widget wrote and does not write the old text back', async () => {
    expect(field('textarea').value).toBe('Text');
    elsewhere('a', { body: 'Vom Desktop' });
    await settle();
    expect(field('textarea').value).toBe('Vom Desktop');
    button('Anheften').click();
    await vi.advanceTimersByTimeAsync(500);
    expect(disk.sent).toEqual([{ id: 'a', pinned: true }]);
  });

  it('saves when a field loses the focus and when the window closes', async () => {
    type('textarea', 'WICHTIG');
    field('textarea').dispatchEvent(new FocusEvent('blur'));
    await settle();
    expect(disk.notes[0]!.body).toBe('WICHTIG');
    type('.sheet input', 'Titel');
    await finishWork();
    expect(disk.notes[0]!.title).toBe('Titel');
  });

  it('only reports a deletion that worked', async () => {
    disk.fails = true;
    button('Notiz löschen').click();
    await settle();
    expect(toasts.map((x) => x.text)).toEqual(['Das hat nicht geklappt: disk is full']);
    expect(field('textarea').value).toBe('Text');
    disk.fails = false;
    button('Notiz löschen').click();
    await settle();
    expect(toasts[1]!.text).toBe('Notiz gelöscht');
    toasts[1]!.action!.run();
    await settle();
    expect(disk.notes[0]).toMatchObject({ id: 'a', title: 'Alt', body: 'Text' });
  });

  it('keeps unsaved text when the note cannot be deleted', async () => {
    disk.fails = true;
    type('textarea', 'WICHTIG');
    await vi.advanceTimersByTimeAsync(500);
    button('Notiz löschen').click();
    await settle();
    expect(field('.bar > span').textContent).toBe('Nicht gesichert');
    disk.fails = false;
    await vi.advanceTimersByTimeAsync(10_000);
    flushSync();
    expect(disk.notes[0]!.body).toBe('WICHTIG');
    expect(field('.bar > span').textContent).toBe('Gesichert');
  });

  it('keeps the text of a note that was left before it could be saved', async () => {
    disk.notes.push(note('b', { title: 'Andere', updatedAt: ++disk.time }));
    disk.listeners.forEach((fn) => fn());
    await settle();
    const row = (title: string) => [...document.querySelectorAll<HTMLElement>('.side li button')].find((b) => b.textContent!.includes(title))!;
    row('Alt').click();
    flushSync();
    disk.fails = true;
    type('textarea', 'WICHTIG');
    row('Andere').click();
    await settle();
    expect(unsaved.get('note a')).toMatchObject({ place: 'left', problem: 'disk is full', title: 'Alt' });
    // The question of the hub leads back like this.
    open('notes', { tab: 'write', note: 'a' });
    flushSync();
    expect(field('textarea').value).toBe('WICHTIG');
    expect(field('.bar > span').textContent).toBe('Nicht gesichert');
    disk.fails = false;
    await vi.advanceTimersByTimeAsync(10_000);
    expect(disk.notes.find((n) => n.id === 'a')!.body).toBe('WICHTIG');
    expect(unsaved.size).toBe(0);
  });

  it('keeps an edited note open when it moves down the list', async () => {
    elsewhere('a', { pinned: true });
    disk.notes.push(note('b', { body: 'Andere', pinned: true }));
    disk.listeners.forEach((fn) => fn());
    await settle();
    expect(field('textarea').value).toBe('Text');
    button('Lösen').click();
    await vi.advanceTimersByTimeAsync(500);
    flushSync();
    expect(document.querySelector('.side li')!.textContent).toContain('Andere');
    expect(field('textarea').value).toBe('Text');
  });
});

describe('note widget', () => {
  let widget: Record<string, unknown>;
  beforeEach(async () => {
    widget = mount(NoteWidget, { target: document.body, props: { widget: { id: 'w', kind: 'note', monitor: 0, x: 0, y: 0, w: 300, h: 300, config: {} }, onconfig: () => {} } });
    await settle();
    button('Notiz bearbeiten').click();
    flushSync();
  });
  afterEach(async () => {
    await unmount(widget);
    document.body.innerHTML = '';
  });

  it('follows changes from the notes page while it is open', async () => {
    elsewhere('a', { body: 'Vom Hub' });
    await settle();
    type('textarea', 'Vom Hub, ergänzt');
    await vi.advanceTimersByTimeAsync(500);
    expect(disk.sent).toEqual([{ id: 'a', body: 'Vom Hub, ergänzt' }]);
  });

  it('stays open until the text is saved', async () => {
    const leave = () => field('textarea').dispatchEvent(new FocusEvent('focusout', { bubbles: true }));
    disk.fails = true;
    type('textarea', 'neu');
    leave();
    await settle();
    expect(field('textarea').value).toBe('neu');
    disk.fails = false;
    leave();
    await settle();
    expect(field('textarea')).toBeNull();
    expect(disk.notes[0]!.body).toBe('neu');
  });

  it('stays open when the focus comes back before the text is saved', async () => {
    let release!: () => void;
    disk.slow = new Promise((r) => (release = r));
    type('textarea', 'neu');
    field('textarea').blur();
    field('textarea').focus();
    release();
    await settle();
    expect(disk.notes[0]!.body).toBe('neu');
    expect(document.activeElement).toBe(field('textarea'));
    field('textarea').blur();
    await settle();
    expect(field('textarea')).toBeNull();
  });
});
