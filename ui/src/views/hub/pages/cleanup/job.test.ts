import { expect, it, vi } from 'vitest';
import type { CleanupCategory } from '$lib/types';
import { cleanup, scan } from './job.svelte';

const category = (id: string, bytes: number, needsAdmin: boolean): CleanupCategory => ({ id, name: id, detail: '', bytes, files: bytes ? 1 : 0, recommended: false, needsAdmin });
const found = vi.hoisted(() => ({ list: [] as CleanupCategory[] }));
vi.mock('$lib/ipc', () => ({ call: async () => found.list }));

it('leaves out a protected folder that shows nothing without administrator rights', async () => {
  found.list = [category('userTemp', 0, false), category('windowsTemp', 0, true), category('browserCache', 5, false)];
  await scan();
  expect(cleanup.categories.map((c) => c.id)).toEqual(['browserCache', 'userTemp']);
  found.list = [category('userTemp', 1, false), category('windowsTemp', 7, true)];
  await scan();
  expect(cleanup.categories.map((c) => c.id)).toEqual(['windowsTemp', 'userTemp']);
});
