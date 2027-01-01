import { beforeEach, expect, it, vi } from 'vitest';
import { defaultSettings } from '$lib/defaults';
import { app } from '$lib/state/app.svelte';
import { setLanguage } from '$lib/state/i18n.svelte';
import { actions } from './actions';

const call = vi.hoisted(() => vi.fn(async () => undefined));
vi.mock('$lib/ipc', async (original) => ({ ...(await original<typeof import('$lib/ipc')>()), call, on: () => () => {} }));

const find = (id: string) => actions({ focus: null, turbo: null, looks: [] }).find((x) => x.id === `action:${id}`);

beforeEach(() => {
  app.settings = defaultSettings();
  setLanguage('en');
});

it('opens the desktop panel only while the icons are hidden', () => {
  expect(find('desktop')).toBeUndefined();
  expect(find('desktop-icons')?.name).toBe('Hide desktop icons');
  void find('desktop-icons')!.run();
  expect(app.settings.desktop.hideIcons).toBe(true);
  expect(find('desktop-icons')?.name).toBe('Show desktop icons');
  expect(find('desktop')!.run()).toBe('stay');
  expect(call).toHaveBeenCalledWith('flyout_toggle', { id: 'desktop' });
});
