import { flushSync, mount, unmount, type Component } from 'svelte';
import { afterAll, afterEach, beforeAll, beforeEach, expect, it, vi } from 'vitest';
import { defaultSettings } from '../../defaults';
import { app } from '../../state/app.svelte';
import type { Habit } from '../../types';
import Words from '../parts/Words.svelte';
import type { WidgetProps } from '../registry';
import Habits from './Habits.svelte';
import Quote from './Quote.svelte';
import Water from './Water.svelte';

const backend = vi.hoisted(() => ({ habits: [] as unknown[] }));
vi.mock('../../ipc', async (original) => {
  const real = await original<typeof import('../../ipc')>();
  return { ...real, items: () => ({ list: async () => structuredClone(backend.habits), save: async () => {}, remove: async () => {}, onChange: () => () => {} }) };
});

const habit = (part: Partial<Habit>): Habit => ({ id: 'h', title: 'h', icon: '', color: '', goal: 1, log: {}, order: 1, createdAt: 0, ...part });
let close: (() => void) | undefined;
async function show(View: Component<WidgetProps>, kind: string, config = {}): Promise<void> {
  const view = mount(View, { target: document.body, props: { widget: { id: 'w', kind, monitor: 0, x: 0, y: 0, w: 300, h: 300, config }, onconfig: () => {} } });
  close = () => void unmount(view);
  await vi.advanceTimersByTimeAsync(10);
  flushSync();
}
const text = () => document.body.textContent?.replace(/\s+/g, ' ') ?? '';

beforeAll(() => {
  vi.stubGlobal('ResizeObserver', class { observe() {} unobserve() {} disconnect() {} });
  Element.prototype.animate = vi.fn();
});
afterAll(() => vi.unstubAllGlobals());
beforeEach(() => {
  app.settings = defaultSettings();
  vi.useFakeTimers({ now: new Date(2026, 11, 31, 23, 59, 30) });
});
afterEach(() => {
  close?.();
  close = undefined;
  document.body.innerHTML = '';
  vi.useRealTimers();
});

it('starts a new day at midnight without being touched', async () => {
  backend.habits = [habit({ id: 'water', title: 'Wasser', goal: 8, log: { '2026-12-31': 5 } }), habit({ id: 'read', title: 'Lesen', log: { '2026-12-31': 1 } })];
  await show(Water, 'water');
  expect(document.querySelector('.count')?.textContent).toMatch(/^5/);
  await vi.advanceTimersByTimeAsync(31_000);
  flushSync();
  expect(document.querySelector('.count')?.textContent).toMatch(/^0/);
  close?.();
  document.body.innerHTML = '';

  vi.setSystemTime(new Date(2027, 0, 3, 23, 59, 30));
  await show(Habits, 'habits');
  const today = () => document.querySelector('[aria-current="date"]')?.getAttribute('aria-label');
  const first = today();
  await vi.advanceTimersByTimeAsync(31_000);
  flushSync();
  expect(today()).not.toBe(first);
  expect(document.querySelectorAll('li')[0]!.querySelectorAll('button:disabled')).toHaveLength(6);
});

it('starts with about two litres a day, also with a large glass', async () => {
  backend.habits = [];
  await show(Water, 'water', { cup: '1000' });
  expect(text()).toContain('0 of 2 litres');
  close?.();
  await show(Water, 'water');
  expect(text()).toContain('0 of 8');
  expect(text()).toContain('0 of 2 litres');
});

it('counts litres in a goal of your own', async () => {
  backend.habits = [habit({ id: 'water', title: 'Wasser', goal: 3, log: { '2026-12-31': 2 } })];
  await show(Water, 'water', { cup: '1000' });
  expect(text()).toContain('2 of 3 litres');
});

it('leaves water out of the habits when asked to', async () => {
  backend.habits = [habit({ id: 'water', title: 'Wasser' }), habit({ id: 'read', title: 'Lesen' })];
  await show(Habits, 'habits', { water: false });
  expect(text()).toContain('Lesen');
  expect(text()).not.toContain('Wasser');
});

it('offers to go on only when there is another line', async () => {
  await show(Quote, 'quote', { lines: 'Nur diese eine.' });
  expect(text()).toContain('Nur diese eine.');
  expect(document.querySelector('button')).toBeNull();
});

it('shows song texts as text, whatever they contain', () => {
  const evil = '<img src=x onerror=alert(1)>';
  const lyrics = { status: 'ready' as const, lines: [{ at: 0, text: evil }, { at: 5000, text: '' }], plain: evil };
  const jumped: number[] = [];
  const timed = mount(Words, { target: document.body, props: { lyrics, line: 0, onseek: (ms: number) => jumped.push(ms) } });
  flushSync();
  expect(document.querySelector('img')).toBeNull();
  expect(document.querySelector('[aria-current]')?.textContent).toBe(evil);
  document.querySelectorAll('button')[1]!.click();
  expect(jumped).toEqual([5000]);
  void unmount(timed);
  const plain = mount(Words, { target: document.body, props: { lyrics: { ...lyrics, lines: [] }, line: -1, onseek: () => {} } });
  expect(document.querySelector('img')).toBeNull();
  expect(text()).toContain(evil);
  void unmount(plain);
});
