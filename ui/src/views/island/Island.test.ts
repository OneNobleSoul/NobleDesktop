import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { defaultSettings } from '$lib/defaults';
import { app } from '$lib/state/app.svelte';
import { setLanguage } from '$lib/state/i18n.svelte';
import type { Appointment, Env, MonitorInfo } from '$lib/types';
import Island from './Island.svelte';

const backend = vi.hoisted(() => ({ call: vi.fn(), listeners: new Map<string, Set<(payload: unknown) => void>>() }));
vi.mock('$lib/ipc', async (original) => ({
  ...(await original<typeof import('$lib/ipc')>()),
  isTauri: true,
  call: backend.call,
  items: () => ({ list: async () => [], save: async () => {}, remove: async () => {}, onChange: () => () => {} }),
  on: (event: string, handler: (payload: unknown) => void) => {
    const handlers = backend.listeners.get(event) ?? new Set();
    backend.listeners.set(event, handlers.add(handler));
    return () => handlers.delete(handler);
  },
}));

const audio = { available: true, device: '', volume: 1, muted: false, sessions: [], mic: { available: true, device: '', volume: 1, muted: false } };
const env: Env = { platform: 'windows', version: '1', osBuild: 1, dataDir: '', demo: false, monitors: [{ height: 1080, scale: 1 } as MonitorInfo], workAreas: [] };
const answers: Record<string, unknown> = { get_env: env, call_state: { active: false, name: '', exe: '', since: 0 }, messages_unread: [], notifications_state: { access: 'allowed', items: [] }, audio_state: audio, calendar_list: [], calendar_events: [], discreet_state: { status: 'off' } };
let island: Record<string, unknown>;

async function wait(ms: number): Promise<void> {
  await vi.advanceTimersByTimeAsync(ms);
  flushSync();
}
async function emit(event: string, payload: unknown): Promise<void> {
  backend.listeners.get(event)?.forEach((handler) => handler(payload));
  flushSync();
  await wait(1000);
}
const pointer = (over: boolean) => emit('pointer', { x: 300, y: over ? 1 : 430, idleMs: 0 });
const inCall = (active: boolean) => emit('call', { active, name: active ? 'Discord' : '', exe: '', since: 0 });
const chosen = () => document.querySelector('[role="tab"][aria-selected="true"]')?.id;
const field = () => document.querySelector<HTMLInputElement>('.panel input');

async function write(text: string): Promise<void> {
  await pointer(true);
  document.getElementById('island-tab-tasks')!.click();
  await wait(1000);
  await vi.waitFor(() => expect(field()).not.toBeNull());
  field()!.focus();
  field()!.value = text;
  field()!.dispatchEvent(new InputEvent('input', { bubbles: true }));
  flushSync();
}

beforeEach(async () => {
  vi.useFakeTimers({ now: new Date('2026-12-31T10:00:00Z') });
  vi.stubGlobal('ResizeObserver', class { observe() {} unobserve() {} disconnect() {} });
  vi.stubGlobal('matchMedia', () => Object.assign(new EventTarget(), { matches: true }));
  HTMLCanvasElement.prototype.getContext = (() => null) as never;
  Element.prototype.animate = ((_: unknown, { duration }: { duration: number }) => {
    const animation = { onfinish: () => {}, cancel: () => {} };
    setTimeout(() => animation.onfinish(), duration);
    return animation;
  }) as never;
  vi.spyOn(HTMLElement.prototype, 'clientWidth', 'get').mockReturnValue(600);
  localStorage.clear();
  backend.call.mockReset().mockImplementation(async (command: string) => answers[command]);
  app.settings = defaultSettings();
  setLanguage('de');
  app.env = env;
  island = mount(Island, { target: document.body });
  await wait(10);
});
afterEach(async () => {
  void unmount(island);
  await wait(1000);
  backend.listeners.clear();
  document.body.innerHTML = '';
  vi.restoreAllMocks();
  vi.useRealTimers();
});

it('shows the call at once, unless somebody is typing', async () => {
  await inCall(true);
  await pointer(true);
  expect(chosen()).toBe('island-tab-call');
  await inCall(false);
  expect(chosen()).not.toBe('island-tab-call');

  await write('Rechnung an Hof');
  const input = field();
  await inCall(true);
  expect(chosen()).toBe('island-tab-tasks');
  expect(document.getElementById('island-tab-call')).not.toBeNull();
  expect(field()).toBe(input);
  await inCall(false);
  expect(field()).toBe(input);
});

it('keeps a half typed task until the panel is opened again', async () => {
  await write('Rechnung an Hof');
  // A click into another program takes the focus away.
  vi.spyOn(document, 'hasFocus').mockReturnValue(false);
  await pointer(false);
  expect(field()).toBeNull();
  await pointer(true);
  await vi.waitFor(() => expect(field()?.value).toBe('Rechnung an Hof'));
  field()!.form!.requestSubmit();
  flushSync();
  expect(field()?.value).toBe('');
});

it('does not unfold over what a click on an announcement has opened', async () => {
  backend.listeners.get('reminder:due')?.forEach((handler) => handler({ id: 'a', text: 'Zahnarzt' }));
  flushSync();
  await pointer(true);
  document.querySelector<HTMLElement>('.capsule button')!.click();
  await wait(3000);
  expect(backend.call).toHaveBeenCalledWith('open_hub', { page: 'focus', tab: 'reminders' });
  expect(document.querySelector('.panel')).toBeNull();
  await pointer(false);
  await pointer(true);
  expect(document.querySelector('.panel')).not.toBeNull();
});

it('offers the way to its settings and closes', async () => {
  await pointer(true);
  document.querySelector<HTMLElement>('.gear')!.click();
  await wait(1000);
  expect(backend.call).toHaveBeenCalledWith('open_hub', { page: 'settings', tab: 'island' });
  expect(document.querySelector('.panel')).toBeNull();
});

it('counts down to an appointment, joins it and does not unfold over the button', async () => {
  vi.spyOn(HTMLElement.prototype, 'offsetWidth', 'get').mockReturnValue(80);
  const startAt = Date.parse('2026-12-31T10:10:00Z');
  const next = { id: 'a', calendar: 'c', title: 'Abstimmung', start: '2026-12-31T10:10', allDay: false, startAt, endAt: startAt + 60_000, joinName: 'Zoom', joinHost: 'zoom.us' } as Appointment;
  backend.call.mockImplementation(async (command: string) => (command === 'calendar_events' ? [next] : answers[command]));
  await emit('calendars', []);
  expect(document.querySelector('.capsule')).toBeNull();

  await emit('appointment:due', { ...next, minutes: 10 });
  expect(document.querySelector('.capsule')!.textContent).toContain('In 10 Minuten');
  await wait(6000);
  const join = () => document.querySelector<HTMLElement>('.capsule .join');
  expect(document.querySelector('.capsule')!.textContent).toContain('Abstimmung in 10 min');
  expect(join()!.title).toBe('zoom.us');

  await pointer(true);
  await wait(3000);
  expect(document.querySelector('.panel')).toBeNull();
  join()!.click();
  await wait(1000);
  expect(backend.call).toHaveBeenCalledWith('appointment_join', { id: 'a' });
  await wait(10 * 60_000);
  expect(document.querySelector('.capsule')!.textContent).toContain('jetzt');
  await wait(60_000);
  expect(document.querySelector('.capsule')).toBeNull();
});

it('tells that discreet mode is on, also beside something else', async () => {
  await emit('discreet', { status: 'partly' });
  expect(document.querySelector('.capsule button')!.getAttribute('aria-label')).toBe('Insel öffnen: Diskret ist an');
  await inCall(true);
  expect(document.querySelector('.capsule button')!.getAttribute('aria-label')).toBe('Insel öffnen: Gespräch mit Discord, Mikrofon ist an, Diskret ist an');
  await inCall(false);
  await emit('discreet', { status: 'off' });
  expect(document.querySelector('.capsule')).toBeNull();
});
