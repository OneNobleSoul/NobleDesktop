import { expect, it } from 'vitest';
import { isPage } from './pages';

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
