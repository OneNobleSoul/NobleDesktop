import { beforeEach, describe, expect, it, vi } from 'vitest';
import { defaultSettings } from '$lib/defaults';
import { app } from '$lib/state/app.svelte';
import { setLanguage } from '$lib/state/i18n.svelte';
import type { Appointment, DiscreetState, Workspace } from '$lib/types';
import { actions, toJoin, type ActionState } from './actions';

const calls = vi.hoisted(() => [] as unknown[][]);
vi.mock('$lib/ipc', async (original) => ({ ...(await original<typeof import('$lib/ipc')>()), call: async (...args: unknown[]) => void calls.push(args) }));

const MINUTE = 60_000;
const at = (startAt: number, fields: Partial<Appointment> = {}): Appointment => ({
  id: 'a', calendar: '', color: '', title: 'Planning', place: '', allDay: false, start: '', end: '', startAt, endAt: startAt + 60 * MINUTE, joinName: 'Zoom', joinHost: 'zoom.us', ...fields,
});
const state = (fields: Partial<ActionState> = {}): ActionState => ({ focus: null, turbo: null, looks: [], discreet: null, workspaces: [], appointments: [], ...fields });
const find = (id: string, fields?: Partial<ActionState>) => actions(state(fields)).find((a) => a.id === `action:${id}`);

beforeEach(() => {
  app.settings = defaultSettings();
  setLanguage('en');
  calls.length = 0;
});

describe('toJoin', () => {
  it('takes a meeting from ten minutes before until a quarter of an hour after its start', () => {
    const start = 1000 * MINUTE;
    for (const [minutes, found] of [[-11, false], [-10, true], [0, true], [15, true], [16, false]] as const) {
      expect(!!toJoin([at(start)], start + minutes * MINUTE), `${minutes}`).toBe(found);
    }
    expect(toJoin([at(start, { endAt: start + 5 * MINUTE })], start + 6 * MINUTE)).toBeUndefined();
  });
  it('leaves out whole days and appointments without a link', () => {
    expect(toJoin([at(0, { allDay: true }), at(0, { joinName: '' })], 0)).toBeUndefined();
  });
});

it('offers the next meeting only while the calendar is on', () => {
  const appointments = [at(Date.now())];
  expect(find('join', { appointments })?.detail).toContain('Planning');
  app.settings.modules.calendar = false;
  expect(find('join', { appointments })).toBeUndefined();
});

it('switches discreet mode the other way, and not where Windows cannot do it', async () => {
  const discreet = (status: DiscreetState['status']): DiscreetState => ({ status, reason: null, app: '', hidden: [], proven: true });
  await find('discreet', { discreet: discreet('partly') })!.run();
  await find('discreet', { discreet: discreet('off') })!.run();
  expect(calls).toEqual([['discreet_set', { on: false }], ['discreet_set', { on: true }]]);
  expect(find('discreet', { discreet: discreet('unsupported') })).toBeUndefined();
});

it.each([['screen-text', 'screen_text'], ['screenshot', 'screenshot']])('is out of the way before the screen is frozen for %s', async (id, cmd) => {
  await find(id)!.run();
  expect(calls).toEqual([['flyout_hide'], [cmd]]);
});

it('names the toy, and both animals while they are together', () => {
  app.env = { monitors: [{ index: 0 }, { index: 1 }] } as typeof app.env;
  const names = () => ['ball', 'putAway', 'nap'].map((act) => find(`companion-${act}`)!.name);
  const { companion } = app.settings;
  expect(names()).toEqual(['Throw a ball for Noble', 'Put the ball away', 'Put Noble to bed or wake it up']);
  Object.assign(companion, { toy: 'mouse', second: { ...companion.second, enabled: true } });
  expect(names()).toEqual(['Wind up a mouse for Noble and Mia', 'Put the mouse away', 'Put Noble and Mia to bed or wake them up']);
  // A screen of its own, as long as that one is connected.
  Object.assign(companion, { toy: 'tennis', second: { ...companion.second, apart: true } });
  expect(names()[0]).toBe('Throw a tennis ball for Noble');
  companion.second.monitor = 2;
  expect(names()[0]).toBe('Throw a tennis ball for Noble and Mia');
});

it('starts every workspace by its name', async () => {
  const workspaces = [{ id: 'w', name: 'Coding', hotkey: 'Ctrl+Alt+1' } as Workspace];
  const item = find('workspace-w', { workspaces })!;
  expect([item.name, item.hotkey]).toEqual(['Start Coding', 'Ctrl+Alt+1']);
  await item.run();
  expect(calls).toEqual([['workspace_start', { id: 'w' }]]);
  app.settings.modules.workspaces = false;
  expect(find('workspace-w', { workspaces })).toBeUndefined();
});

it('opens the desktop panel only while the icons are hidden', () => {
  expect(find('desktop')).toBeUndefined();
  expect(find('desktop-icons')?.name).toBe('Hide desktop icons');
  void find('desktop-icons')!.run();
  expect(app.settings.desktop.hideIcons).toBe(true);
  expect(find('desktop-icons')?.name).toBe('Show desktop icons');
  expect(find('desktop')!.run()).toBe('stay');
  expect(calls).toContainEqual(['flyout_toggle', { id: 'desktop' }]);
});

it('leaves updates and the report to the hub', async () => {
  await find('update')!.run();
  await find('report')!.run();
  expect(calls).toEqual([['open_hub', { page: 'about', tab: 'check' }], ['open_hub', { page: 'about', tab: 'report' }]]);
});
