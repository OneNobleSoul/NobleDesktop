import { expect, it } from 'vitest';
import type { InstalledApp } from '$lib/types';
import { listApps } from './sort';

const app = (name: string, bytes: number, installedAt = '', publisher = ''): InstalledApp => ({ id: name, name, publisher, version: '', bytes, installedAt, exe: '', system: false });
const list = [app('zip', 5, '2026-01-01'), app('Editor 10', 0, ''), app('Editor 9', 5, '2026-03-01', 'Müller')];
const names = (query: string, order: 'size' | 'name' | 'date') => listApps(list, query, order).map((a) => a.name);

it('sorts and searches', () => {
  expect(names('', 'name')).toEqual(['Editor 9', 'Editor 10', 'zip']);
  expect(names('', 'size')).toEqual(['Editor 9', 'zip', 'Editor 10']);
  expect(names('', 'date')).toEqual(['Editor 9', 'zip', 'Editor 10']);
  expect(names('muller edit', 'name')).toEqual(['Editor 9']);
});
