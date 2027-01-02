import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { defaultSettings } from '$lib/defaults';
import { app } from '$lib/state/app.svelte';
import { setLanguage } from '$lib/state/i18n.svelte';
import { hub } from '../../state/hub.svelte';
import CompanionPage from './CompanionPage.svelte';

vi.mock('$lib/ipc', async (original) => ({
  ...(await original<typeof import('$lib/ipc')>()),
  call: async (cmd: string) => (cmd === 'games_state' ? { running: null, known: [], days: [] } : cmd === 'rewards_state' ? { total: 0, unlocks: [], gained: 0, fresh: [] } : app.settings),
  on: () => () => {},
}));

let page: ReturnType<typeof mount> | undefined;
beforeEach(() => {
  vi.stubGlobal('matchMedia', () => ({ matches: false, addEventListener: () => {}, removeEventListener: () => {} }));
  for (const name of ['ResizeObserver', 'IntersectionObserver']) vi.stubGlobal(name, class { observe() {} unobserve() {} disconnect() {} });
  setLanguage('de');
  app.settings = { ...defaultSettings(), language: 'de' };
  app.env = { monitors: [{ index: 0, x: 0, y: 0, width: 1920, height: 1080, scale: 1, primary: true, name: '' }] } as unknown as typeof app.env;
  delete hub.tabs.companion;
  page = mount(CompanionPage, { target: document.body });
  flushSync();
});
afterEach(async () => {
  if (page) await unmount(page);
});

const tabs = () => [...document.querySelectorAll<HTMLButtonElement>('[role="tab"]')];
const one = (role: string, label: string) => document.querySelector<HTMLElement>(`[role="${role}"][aria-label="${label}"]`)!;
const nameField = () => document.querySelector<HTMLInputElement>('input[maxlength="24"]')!;
const radio = (label: string) => [...document.querySelectorAll<HTMLButtonElement>('[role="radio"]')].find((b) => b.querySelector('strong')?.textContent === label);
function click(element: HTMLElement): void {
  element.click();
  flushSync();
}

it('shows and changes the animal of the open tab', () => {
  expect(tabs()).toHaveLength(0);
  click(one('switch', 'Zweites Tier'));
  expect(tabs().map((b) => b.textContent)).toEqual(['Noble', 'Mia']);
  expect(nameField().value).toBe('Noble');
  click(tabs()[1]!);
  expect(nameField().value).toBe('Mia');
  nameField().value = 'Lotte';
  nameField().dispatchEvent(new Event('input', { bubbles: true }));
  click(radio('Schläft')!);
  const { appearance, companion } = app.settings;
  expect([companion.second.look.name, companion.second.look.behavior]).toEqual(['Lotte', 'sleep']);
  expect([appearance.companion.name, appearance.companion.behavior]).toEqual(['Noble', 'roam']);
  expect(tabs()[1]!.textContent).toBe('Lotte');

  // Without it the page is about the first one again.
  click(one('switch', 'Zweites Tier'));
  expect(tabs()).toHaveLength(0);
  expect(nameField().value).toBe('Noble');
});

it('asks where the second one lives', () => {
  expect(document.body.textContent).not.toContain('Wo Mia lebt');
  click(one('switch', 'Zweites Tier'));
  expect(document.body.textContent).toContain('Mia bleibt dort und läuft nicht von selbst hinüber. Gerade ist nur ein Bildschirm angeschlossen.');
  expect(radio('Zusammen mit Noble')!.getAttribute('aria-checked')).toBe('true');
  click(radio('Eigener Bildschirm')!);
  expect(app.settings.companion.second.apart).toBe(true);
  expect(document.body.textContent).toContain('Hier ist Mia zu Hause.');
  // The one it is meant for is not there.
  expect(document.body.textContent).toContain('Bildschirm 2 (nicht angeschlossen)');
});
