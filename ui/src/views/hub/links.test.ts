import { expect, it } from 'vitest';
import { isPage } from './pages';

const commands = import.meta.glob<string>('../../../../src-tauri/src/commands/*.rs', { query: '?raw', import: 'default', eager: true });

const sources = import.meta.glob<string>(['../../**/*.{svelte,ts}', '!../../**/*.test.ts'], { query: '?raw', import: 'default', eager: true });

it('opens tabs that exist from outside of the hub', () => {
  const links = Object.values(sources).flatMap((code) => [...code.matchAll(/(?:'open_hub', \{ page: |hub\(t\('\w+'\), )'(\w+)', (?:tab: )?'([\w-]+)'/g)].map(([, page, tab]) => [page!, tab!] as const));
  expect(links).toContainEqual(['focus', 'night']);
  expect(links).toContainEqual(['focus', 'habits']);
  expect(links.length).toBeGreaterThan(5);
  for (const [page, tab] of links) {
    expect(isPage(page)).toBe(true);
    expect(Object.entries(sources).some(([path, code]) => path.startsWith(`./pages/${page}/`) && code.includes(`'${tab}'`)), `${page} ${tab}`).toBe(true);
    // The backend refuses everything else.
    expect(tab).toMatch(/^[a-z-]+$/);
  }
});

it('calls nothing from another window that the backend refuses there', () => {
  const guards = new Map<string, string[]>();
  for (const code of Object.values(commands)) {
    for (const [, name, labels] of code.matchAll(/pub async fn (\w+)\([^)]*\)[^{]*\{\s*only_(?:hub\(&window\)|in\(&window, &\[([\w, ]+)\]\))/g)) guards.set(name!, labels?.toLowerCase().split(', ') ?? ['hub']);
  }
  expect(guards.get('update_check')).toEqual(['hub']);
  expect(guards.get('discreet_set')).toEqual(['hub', 'flyout', 'island']);
  const refused = Object.entries(sources).flatMap(([path, code]) => {
    const view = /^\.\.\/(\w+)\//.exec(path)?.[1];
    if (!view) return [];
    return [...code.matchAll(/\bcall\('(\w+)'/g)].filter(([, name]) => guards.get(name!)?.includes(view) === false).map(([, name]) => `${view} ${name}`);
  });
  expect(refused).toEqual([]);
});
