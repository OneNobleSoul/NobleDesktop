import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { defaultSettings } from '$lib/defaults';
import { app } from '$lib/state/app.svelte';
import { setLanguage } from '$lib/state/i18n.svelte';
import type { DiscreetState, Workspace, WorkspaceState } from '$lib/types';
import { System } from './system.svelte';
import Tiles from './Tiles.svelte';

const backend = vi.hoisted(() => ({ answers: {} as Record<string, unknown>, sent: [] as [string, unknown][], handlers: new Map<string, (value: never) => void>() }));
vi.mock('$lib/ipc', async (original) => ({
  ...(await original<typeof import('$lib/ipc')>()),
  call: async (cmd: string, args?: unknown) => {
    if (args) backend.sent.push([cmd, args]);
    if (cmd in backend.answers) return backend.answers[cmd];
    throw new Error('only available on Windows');
  },
  on: (event: string, handler: (value: never) => void) => (backend.handlers.set(event, handler), () => {}),
}));

const discreet = (fields: Partial<DiscreetState> = {}): DiscreetState => ({ status: 'off', reason: null, app: '', hidden: [], proven: true, ...fields });
const workspace = { id: 'w', name: 'Coden' } as Workspace;
const last = (id: string): WorkspaceState => ({ running: '', last: id, canUndo: false, results: [] });

const hide = vi.fn();
let tiles: ReturnType<typeof mount>;
const settle = async () => {
  await new Promise((done) => setTimeout(done));
  flushSync();
};
const show = async () => {
  tiles = mount(Tiles, { target: document.body, props: { system: new System(), hide } });
  await settle();
};
const tile = (name: string) => [...document.querySelectorAll('.tile')].find((el) => el.querySelector('b')?.textContent === name);
const text = (name: string) => tile(name)?.querySelector('small')?.textContent;
const press = async (name: string) => {
  tile(name)!.querySelector('button')!.click();
  await settle();
};

beforeEach(() => {
  app.settings = defaultSettings();
  setLanguage('en');
  backend.answers = { discreet_state: discreet(), workspaces_list: [workspace], workspace_state: last('w'), workspace_start: null, open_hub: null };
  backend.sent.length = 0;
  hide.mockClear();
});
afterEach(() => unmount(tiles));

it('switches discreet mode and shows what comes back', async () => {
  await show();
  expect(text('Discreet')).toBe('Off');
  await press('Discreet');
  expect(backend.sent).toEqual([['discreet_set', { on: true }]]);
  const tell = (state: DiscreetState) => (backend.handlers.get('discreet')!(state as never), flushSync());
  tell(discreet({ status: 'on', reason: 'call', app: 'Discord' }));
  expect(text('Discreet')).toBe('On in call');
  tell(discreet({ status: 'partly', reason: 'manual', hidden: ['island'] }));
  expect(text('Discreet')).toBe('Not complete');
  expect(tile('Discreet')!.classList).toContain('warn');
  await press('Discreet');
  expect(backend.sent.at(-1)).toEqual(['discreet_set', { on: false }]);
});

it('leaves discreet mode out where Windows cannot do it, and while nothing is known', async () => {
  backend.answers.discreet_state = discreet({ status: 'unsupported' });
  await show();
  expect(tile('Discreet')).toBeUndefined();
  await unmount(tiles);
  delete backend.answers.discreet_state;
  await show();
  expect(tile('Discreet')).toBeUndefined();
});

it('starts the workspace used last', async () => {
  await show();
  await press('Coden');
  expect(backend.sent).toEqual([['workspace_start', { id: 'w' }]]);
  expect(hide).toHaveBeenCalled();
  backend.handlers.get('workspace:state')!({ ...last('w'), running: 'w' } as never);
  flushSync();
  expect(tile('Coden')!.querySelector('button')!.disabled).toBe(true);
});

it('offers no workspace that is gone, and none while the feature is off', async () => {
  backend.answers.workspace_state = last('old');
  await show();
  expect(tile('Coden')).toBeUndefined();
  await unmount(tiles);
  backend.answers.workspace_state = last('w');
  app.settings.modules.workspaces = false;
  await show();
  expect(tile('Coden')).toBeUndefined();
});
