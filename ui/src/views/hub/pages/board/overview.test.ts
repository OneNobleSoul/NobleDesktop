import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { defaultSettings } from '$lib/defaults';
import { app } from '$lib/state/app.svelte';
import { setLanguage } from '$lib/state/i18n.svelte';
import { unsaved } from '$lib/state/unsaved.svelte';
import type { BoardDoc } from '$lib/types';
import { OpenBoard } from './openboard.svelte';
import Overview from './Overview.svelte';

const disk = vi.hoisted(() => ({ boards: [] as BoardDoc[], time: 10, fails: false }));
vi.mock('$lib/ipc', async (original) => ({
  ...(await original<typeof import('$lib/ipc')>()),
  // Every call takes a moment, like in the app.
  call: async (name: string, args: { id: string; doc: BoardDoc }) => {
    await new Promise((done) => setTimeout(done, 20));
    const index = disk.boards.findIndex((board) => board.id === (args?.id ?? args?.doc?.id));
    switch (name) {
      case 'board_list': return structuredClone(disk.boards).sort((a, b) => b.updatedAt - a.updatedAt);
      case 'board_load': return structuredClone(disk.boards[index]);
      case 'board_save':
        if (disk.fails) throw new Error('disk full');
        return structuredClone((disk.boards[index < 0 ? disk.boards.length : index] = { ...args.doc, updatedAt: ++disk.time }));
      case 'board_delete': return void disk.boards.splice(index, 1);
    }
    throw new Error(`unexpected ${name}`);
  },
}));

const board = (id: string, updatedAt: number): BoardDoc => ({ id, name: id, paper: 'white', createdAt: 1, updatedAt, preview: '', view: { x: 0, y: 0, zoom: 1 }, items: [] });
const settle = async (ms = 100) => {
  await vi.advanceTimersByTimeAsync(ms);
  flushSync();
};
const labelled = (label: string) => document.querySelector<HTMLElement>(`[aria-label="${label}"]`)!;
const names = () => [...document.querySelectorAll('li strong')].map((name) => name.textContent);

let page: Record<string, unknown>;
const onopen = vi.fn();
beforeEach(async () => {
  vi.useFakeTimers();
  setLanguage('de');
  app.settings = defaultSettings();
  Object.assign(disk, { boards: [board('Garten', 9), board('Reise', 8)], fails: false });
  unsaved.clear();
  onopen.mockClear();
  page = mount(Overview, { target: document.body, props: { onopen } });
  await settle();
});
afterEach(async () => {
  await unmount(page);
  document.body.innerHTML = '';
  vi.useRealTimers();
});

it('opens a board with its new name, and leaves it where it is in the list', async () => {
  labelled('Reise umbenennen').click();
  await settle();
  const field = labelled('Name der Pinnwand') as HTMLInputElement;
  field.value = 'Norden';
  field.dispatchEvent(new FocusEvent('blur'));
  // The click that ended the field opens the board at the same moment.
  const opened = OpenBoard.open('Reise');
  await settle();
  expect((await opened).name).toBe('Norden');
  expect(names()).toEqual(['Garten', 'Norden']);
});

it('shows which board is not saved, and renames and deletes that state of it', async () => {
  disk.fails = true;
  const open = OpenBoard.open('Reise');
  await settle();
  (await open).rename('Norden');
  void (await open).close();
  await settle();
  expect(names()).toEqual(['Garten', 'Norden']);
  expect(document.querySelectorAll('li')[1]!.textContent).toContain('Nicht gesichert');

  labelled('Norden löschen').click();
  await settle();
  expect(names()).toEqual(['Garten']);
  disk.fails = false;
  await settle(60_000);
  // No late attempt brings it back.
  expect(disk.boards.map((other) => other.id)).toEqual(['Garten']);
});
