import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import { defaultSettings } from '$lib/defaults';
import { app } from '$lib/state/app.svelte';
import Flyout from './Flyout.svelte';

const call = vi.hoisted(() => vi.fn(async () => undefined));
vi.mock('$lib/ipc', async (original) => ({
  ...(await original<typeof import('$lib/ipc')>()),
  call,
  on: () => () => {},
  // The real one loads the whole simulation, and the test is over before that is there.
  items: () => ({ list: async () => [], onChange: () => () => {} }),
}));

/** The panel loads its content at the same time, so other commands may follow. */
const regions = () => (call.mock.calls as unknown[][]).filter(([command]) => command === 'set_hit_regions').at(-1)?.[1];
let flyout: Record<string, unknown>;
afterEach(async () => {
  await unmount(flyout);
  vi.restoreAllMocks();
});

it('reports the final place of the panel while it is still sliding in, and again when the dock moves', async () => {
  vi.stubGlobal('ResizeObserver', class { observe() {} unobserve() {} disconnect() {} });
  vi.stubGlobal('matchMedia', () => new EventTarget());
  HTMLCanvasElement.prototype.getContext = (() => null) as never;
  const place = { offsetLeft: 230, offsetTop: 60, offsetWidth: 440, offsetHeight: 580, clientWidth: 900, clientHeight: 700 };
  for (const [name, value] of Object.entries(place)) vi.spyOn(HTMLElement.prototype, name as 'offsetLeft', 'get').mockReturnValue(value);
  vi.spyOn(HTMLElement.prototype, 'getBoundingClientRect').mockReturnValue(new DOMRect(230, 70, 440, 580));
  app.settings = defaultSettings();
  app.settings.modules.clipboard = false;
  app.env = { platform: 'windows', version: '1', osBuild: 1, dataDir: '', demo: false, monitors: [], workAreas: [] };
  history.replaceState(null, '', '?view=flyout&panel=clipboard');
  flyout = mount(Flyout, { target: document.body });
  await vi.waitFor(() => {
    flushSync();
    expect(regions()).toEqual({ regions: [{ x: 230, y: 60, w: 440, h: 580 }] });
  });
  // A pinned shelf stays open while the edge is changed in the hub. Only its place changes, not its size.
  vi.spyOn(HTMLElement.prototype, 'offsetLeft', 'get').mockReturnValue(16);
  app.settings.appearance.dock.edge = 'left';
  flushSync();
  expect(regions()).toEqual({ regions: [{ x: 16, y: 60, w: 440, h: 580 }] });
});
