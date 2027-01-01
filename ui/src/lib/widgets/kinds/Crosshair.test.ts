import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { defaultSettings } from '../../defaults';
import { app } from '../../state/app.svelte';
import { setLanguage } from '../../state/i18n.svelte';
import type { Crosshair as Saved, WidgetInstance } from '../../types';
import Crosshair from './Crosshair.svelte';

const call = vi.hoisted(() => vi.fn(async () => undefined));
vi.mock('../../ipc', () => ({ isTauri: false, on: () => () => {}, call }));
const writeText = vi.fn(async (_: string) => {});

const list: Saved[] = ['0;P;c;5', '0;P;c;1', 'damaged'].map((code, i) => ({ id: `id${i}`, name: `Kreuz ${i + 1}`, code }));
const onconfig = vi.fn();

let view: Record<string, unknown> | undefined;
const show = (crosshairs: Saved[], config: WidgetInstance['config'] = {}) => {
  app.settings = { ...defaultSettings(), language: 'de' };
  app.settings.games.crosshairs = crosshairs;
  view = mount(Crosshair, { target: document.body, props: { widget: { id: 'w', kind: 'crosshair', monitor: 0, x: 0, y: 0, w: 224, h: 224, config }, onconfig } });
  flushSync();
};
const press = (label: string) => document.querySelector<HTMLButtonElement>(`button[aria-label="${label}"]`)!.click();

beforeEach(() => {
  vi.stubGlobal('ResizeObserver', class { observe() {} unobserve() {} disconnect() {} });
  vi.stubGlobal('navigator', { language: 'de', clipboard: { writeText } });
  setLanguage('de');
  onconfig.mockClear();
});
afterEach(async () => {
  if (view) await unmount(view);
  document.body.innerHTML = '';
  vi.unstubAllGlobals();
});

it('copies the code and says so', async () => {
  show(list);
  press('Code von „Kreuz 1“ kopieren');
  await vi.waitFor(() => expect(document.querySelector('[role="status"]')?.textContent).toBe('Kopiert'));
  expect(writeText).toHaveBeenLastCalledWith('0;P;c;5');
});

it('steps through the list and around its ends', () => {
  show(list);
  press('Weiter');
  press('Zurück');
  expect(onconfig.mock.calls).toEqual([[{ shown: 'id1' }], [{ shown: 'id2' }]]);
});

it('remembers the chosen one, also one that cannot be drawn', () => {
  show(list, { shown: 'id2' });
  expect(document.querySelector('.name')?.textContent).toBe('Kreuz 3');
});

it('starts at the front when the chosen one is gone', () => {
  show(list.slice(0, 1), { shown: 'id2' });
  expect(document.querySelector('.name')?.textContent).toBe('Kreuz 1');
  expect(document.querySelectorAll('button')).toHaveLength(1);
});

it('leads to the page when there is none', () => {
  show([]);
  document.querySelector('button')!.click();
  expect(call).toHaveBeenCalledWith('open_hub', { page: 'games', tab: 'crosshair' });
});
