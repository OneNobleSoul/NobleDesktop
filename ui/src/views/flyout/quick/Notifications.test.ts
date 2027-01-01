import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { defaultSettings } from '$lib/defaults';
import { app } from '$lib/state/app.svelte';
import { setLanguage } from '$lib/state/i18n.svelte';
import type { NotificationState } from '$lib/types';
import Notifications from './Notifications.svelte';

const windows = vi.hoisted(() => ({ tell: undefined as ((state: NotificationState) => void) | undefined }));
vi.mock('$lib/ipc', async (original) => ({
  ...(await original<typeof import('$lib/ipc')>()),
  call: async () => ({ access: 'unknown', items: [] }),
  on: (event: string, set: (state: NotificationState) => void) => {
    if (event === 'notifications') windows.tell = set;
    return () => {};
  },
}));

const button = () => document.querySelector<HTMLElement>('.message button')!;
let list: ReturnType<typeof mount>;
beforeEach(async () => {
  app.settings = defaultSettings();
  setLanguage('en');
  list = mount(Notifications, { target: document.body, props: { hide: () => {} } });
  await vi.waitFor(() => {
    flushSync();
    expect(button().textContent).toBe('Allow');
  });
});
afterEach(() => unmount(list));

it('leads to the settings when Windows stays undecided after the question', async () => {
  button().click();
  await vi.waitFor(() => {
    flushSync();
    expect(button().textContent).toBe('Open settings');
  });
  windows.tell!({ access: 'unknown', items: [] });
  flushSync();
  expect(button().textContent).toBe('Open settings');
  windows.tell!({ access: 'allowed', items: [] });
  flushSync();
  expect(document.querySelector('.message h3')?.textContent).toBe('Nothing new');
});
