import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { flushSettings } from '$lib/state/app.svelte';
import { setLanguage } from '$lib/state/i18n.svelte';
import { Draft, unsaved } from '$lib/state/unsaved.svelte';
import TitleBar from '../TitleBar.svelte';
import Unsaved from '../Unsaved.svelte';
import { finishWork } from './closing';
import { hub } from './hub.svelte';

const frame = vi.hoisted(() => ({ closing: undefined as ((e: { preventDefault: () => void }) => Promise<void>) | undefined, destroy: vi.fn(async () => {}), call: vi.fn(async () => {}) }));
vi.mock('$lib/state/app.svelte', () => ({ flushSettings: vi.fn(async () => {}) }));
vi.mock('$lib/ipc', () => ({ isTauri: true, call: frame.call }));
vi.mock('@tauri-apps/api/window', () => ({
  getCurrentWindow: () => ({
    isMaximized: async () => false,
    onResized: async () => () => {},
    destroy: frame.destroy,
    onCloseRequested: async (handler: typeof frame.closing) => ((frame.closing = handler), () => (frame.closing = undefined)),
  }),
}));

/** A board whose save is up to the test. */
class Fake extends Draft {
  readonly kind = 'board';
  readonly title = 'Garten';
  constructor(readonly id: string, public work: () => Promise<unknown>) {
    super();
    this.touched();
  }
  async flush(): Promise<void> {
    if (await this.try(this.work)) this.settled();
  }
  discard(): void {
    this.settled();
  }
}
const fails = () => Promise.reject(new Error('no space (os error 112)'));
const question = () => document.querySelector('dialog');
const press = (label: string) => [...document.querySelectorAll('dialog button')].find((b) => b.textContent === label)!.dispatchEvent(new MouseEvent('click', { bubbles: true }));

// jsdom knows no dialogs and no animations.
HTMLDialogElement.prototype.showModal ??= () => {};
HTMLDialogElement.prototype.close ??= () => {};
Element.prototype.animate ??= () => ({ cancel() {} }) as unknown as Animation;

beforeEach(() => {
  vi.useFakeTimers();
  setLanguage('de');
  frame.destroy.mockClear();
  frame.call.mockClear();
});
afterEach(() => {
  unsaved.clear();
  hub.closing = false;
  vi.useRealTimers();
});

it('waits for open work and for the settings', async () => {
  let end!: () => void;
  new Fake('a', () => new Promise<void>((r) => (end = r)));
  const done = vi.fn();
  void finishWork().then(done);
  await vi.advanceTimersByTimeAsync(100);
  expect(flushSettings).toHaveBeenCalled();
  expect(done).not.toHaveBeenCalled();
  end();
  await vi.advanceTimersByTimeAsync(0);
  expect(done).toHaveBeenCalled();
});

it('comes to an end when work fails or never ends', async () => {
  new Fake('a', fails);
  new Fake('b', () => { throw new Error('no'); });
  new Fake('c', () => new Promise(() => {}));
  const done = vi.fn();
  void finishWork().then(done);
  await vi.advanceTimersByTimeAsync(1999);
  expect(done).not.toHaveBeenCalled();
  await vi.advanceTimersByTimeAsync(1);
  expect(done).toHaveBeenCalled();
});

it('runs whenever Windows asks the hub to close', async () => {
  const bar = mount(TitleBar, { target: document.body });
  await vi.waitFor(() => expect(frame.closing).toBeDefined());
  const job = vi.fn(async () => true);
  new Fake('a', job);
  const preventDefault = vi.fn();
  await frame.closing!({ preventDefault });
  expect(job).toHaveBeenCalledOnce();
  expect(preventDefault).not.toHaveBeenCalled();
  await unmount(bar);
  await vi.waitFor(() => expect(frame.closing).toBeUndefined());
});

it('asks before the window takes something unsaved along', async () => {
  const parts = [mount(TitleBar, { target: document.body }), mount(Unsaved, { target: document.body })];
  await vi.waitFor(() => expect(frame.closing).toBeDefined());
  const draft = new Fake('a', fails);
  const preventDefault = vi.fn();
  const close = async () => {
    await frame.closing!({ preventDefault });
    flushSync();
  };
  await close();
  expect(preventDefault).toHaveBeenCalledOnce();
  expect(frame.call).toHaveBeenCalledWith('hub_stays');
  expect(question()!.textContent).toContain('Garten');
  expect(question()!.textContent).toContain('Der Datenträger ist voll.');

  press('Hier bleiben');
  flushSync();
  expect(question()).toBeNull();
  expect(unsaved.size).toBe(1);

  await close();
  press('Noch einmal');
  await vi.advanceTimersByTimeAsync(600);
  expect(question()).not.toBeNull();
  expect(frame.destroy).not.toHaveBeenCalled();

  draft.work = async () => true;
  press('Noch einmal');
  await vi.advanceTimersByTimeAsync(600);
  await vi.waitFor(() => expect(frame.destroy).toHaveBeenCalledOnce());

  hub.closing = false;
  new Fake('b', fails);
  await close();
  press('Trotzdem schließen');
  await vi.waitFor(() => expect(frame.destroy).toHaveBeenCalledTimes(2));
  for (const part of parts) await unmount(part);
});

it('asks before the window closes in the middle of a save, and closes when that has ended', async () => {
  const parts = [mount(TitleBar, { target: document.body }), mount(Unsaved, { target: document.body })];
  await vi.waitFor(() => expect(frame.closing).toBeDefined());
  let end!: (saved: boolean) => void;
  new Fake('a', () => new Promise((r) => (end = r)));
  const preventDefault = vi.fn();
  void frame.closing!({ preventDefault });
  await vi.advanceTimersByTimeAsync(2000);
  flushSync();
  expect(preventDefault).toHaveBeenCalledOnce();
  expect(question()).not.toBeNull();
  end(true);
  await vi.waitFor(() => expect(frame.destroy).toHaveBeenCalledOnce());
  for (const part of parts) await unmount(part);
});

it('asks once when somebody leaves a board that cannot be saved', async () => {
  const part = mount(Unsaved, { target: document.body });
  const draft = new Fake('a', fails);
  await draft.flush();
  flushSync();
  // As long as it is open, its own page says so.
  expect(question()).toBeNull();
  draft.place = 'left';
  flushSync();
  expect(question()!.textContent).toContain('Garten');

  press('Zurück zur Pinnwand');
  expect(hub).toMatchObject({ page: 'board', tabs: { board: 'a' } });

  press('Weiter versuchen');
  flushSync();
  expect(question()).toBeNull();
  await draft.flush();
  flushSync();
  expect(question()).toBeNull();
  expect(unsaved.size).toBe(1);

  draft.place = 'left';
  flushSync();
  press('Verwerfen');
  flushSync();
  expect(question()).toBeNull();
  expect(unsaved.size).toBe(0);
  await unmount(part);
});
