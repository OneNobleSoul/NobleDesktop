import { flushSync } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { app } from '$lib/state/app.svelte';
import { setLanguage } from '$lib/state/i18n.svelte';
import type { AppNotification, Settings } from '$lib/types';
import { watchNews } from './news.svelte';
import { Notes } from './notes.svelte';

const backend = vi.hoisted(() => ({
  listeners: new Map<string, (payload: unknown) => void>(),
  call: vi.fn(async (command: string): Promise<unknown> => (command === 'messages_unread' ? [] : { access: 'allowed', items: [] })),
}));
vi.mock('$lib/ipc', () => ({
  isTauri: true,
  call: backend.call,
  on: (event: string, handler: (payload: unknown) => void) => {
    backend.listeners.set(event, handler);
    return () => backend.listeners.delete(event);
  },
}));

const emit = (event: string, payload: unknown) => backend.listeners.get(event)?.(payload);
/** Every save replaces the whole object. */
function save(announce = true): void {
  app.settings = { island: { announce }, modules: {} } as unknown as Settings;
  flushSync();
}

let notes: Notes;
let stop: () => void;
beforeEach(async () => {
  vi.useFakeTimers({ now: new Date('2026-12-31T10:00:00Z') });
  backend.call.mockClear();
  setLanguage('de');
  save();
  notes = new Notes();
  stop = $effect.root(() => watchNews(notes));
  flushSync();
  await vi.advanceTimersByTimeAsync(0);
});
afterEach(() => {
  stop();
  vi.useRealTimers();
});

it('keeps announcements while other settings are saved', () => {
  emit('reminder:due', { id: 'a', text: 'Wasser' });
  emit('reminder:due', { id: 'b', text: 'Zahnarzt' });
  for (let i = 0; i < 5; i++) save();
  expect(notes.current?.text).toBe('Wasser');
  vi.advanceTimersByTime(5000);
  expect(notes.current?.text).toBe('Zahnarzt');
  expect(backend.call).toHaveBeenCalledTimes(2);
});

it('names an appointment and how long it takes until then', async () => {
  const due = (id: string, title: string, minutes: number) => emit('appointment:due', { id, title, minutes, start: '2026-12-31T10:10', startAt: 0, joinName: '' });
  due('a', 'Zahnarzt', 10);
  due('b', '', 1);
  expect(notes.current).toMatchObject({ kind: 'appointment', title: 'In 10 Minuten', text: 'Zahnarzt' });
  notes.current?.run?.();
  expect(backend.call).toHaveBeenCalledWith('open_hub', { page: 'notes', tab: 'week' });
  notes.next();
  expect(notes.current).toMatchObject({ title: 'In 1 Minute', text: 'Termin ohne Titel' });
});

it('is quiet as soon as announcements are switched off', () => {
  emit('reminder:due', { id: 'a', text: 'Wasser' });
  save(false);
  expect(notes.current).toBeUndefined();
  expect(backend.listeners.size).toBe(0);
});

it('announces what has just arrived, not the old list of Windows', () => {
  const item = (id: number, ageMs: number): AppNotification => ({ id, app: 'Mail', title: `${id}`, text: '', at: Date.now() - ageMs, icon: '' });
  emit('notifications', { access: 'allowed', items: [item(1, 2 * 3600e3), item(2, 5 * 864e5)] });
  expect(notes.current).toBeUndefined();
  emit('notifications', { access: 'allowed', items: [item(3, 2000), item(1, 2 * 3600e3), item(2, 5 * 864e5)] });
  expect(notes.current?.subject).toBe('notification-3');
});
