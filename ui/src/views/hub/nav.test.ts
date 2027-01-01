import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { setLanguage } from '$lib/state/i18n.svelte';
import type { UpdateState } from '$lib/types';
import Nav from './Nav.svelte';
import { pages } from './pages';

const backend = vi.hoisted(() => ({ tell: (_: unknown): void => {}, calls: [] as string[] }));
vi.mock('$lib/ipc', () => ({
  call: async (cmd: string) => (backend.calls.push(cmd), { version: '', canInstall: false, page: '', checkedAt: 0, step: 'idle' }),
  on: (_: string, handler: (state: unknown) => void) => ((backend.tell = handler), () => {}),
}));

let nav: ReturnType<typeof mount>;
beforeEach(async () => {
  setLanguage('en');
  backend.calls.length = 0;
  nav = mount(Nav, { target: document.body });
  await new Promise((done) => setTimeout(done));
  flushSync();
});
afterEach(() => unmount(nav));

it('has a link for every page', () => {
  expect([...document.querySelectorAll('.link')].map((link) => link.textContent.trim())).toHaveLength(pages.length);
});

it('marks the page that tells about an update, and only reads what is known already', () => {
  const marked = () => document.querySelector('[role="img"]')?.closest('button')?.textContent.trim();
  expect(marked()).toBeUndefined();
  backend.tell({ version: '9.0.0', canInstall: true, page: '', checkedAt: 1, step: 'idle' } satisfies UpdateState);
  flushSync();
  expect(marked()).toBe('About NobleDesktop');
  expect(document.querySelector('[role="img"]')!.getAttribute('aria-label')).toBe('Update available');
  expect(backend.calls).toEqual(['update_state']);
});
