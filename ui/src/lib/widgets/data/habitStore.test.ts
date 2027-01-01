import { beforeEach, expect, it, vi } from 'vitest';
import type { Habit } from '../../types';
import { clicked, WATER } from './habits';
import { changeDay, changeWater } from './habitStore';

const backend = vi.hoisted(() => ({ habits: [] as Partial<Habit>[], fail: false }));
vi.mock('../../ipc', () => ({
  items: () => ({
    list: async () => structuredClone(backend.habits),
    save: async (patch: Partial<Habit>) => {
      await new Promise((done) => setTimeout(done, 2));
      if (backend.fail) throw new Error('disk full');
      const known = backend.habits.find((h) => h.id === patch.id);
      if (known) Object.assign(known, patch);
      else backend.habits.push(patch);
    },
  }),
}));

beforeEach(() => {
  backend.habits = [{ id: 'h', goal: 2, log: { '2026-01-01': 1 } }];
  backend.fail = false;
});

it('adds up quick clicks and keeps the other days', async () => {
  await Promise.all([1, 2, 3, 4].map(() => changeDay('h', '2026-01-02', (n) => n + 1)));
  expect(backend.habits[0]!.log).toEqual({ '2026-01-01': 1, '2026-01-02': 4 });
  await changeDay('h', '2026-01-01', clicked);
  await changeDay('h', '2026-01-01', clicked);
  expect(backend.habits[0]!.log!['2026-01-01']).toBe(0);
});

it('creates the water habit with the first cup and never counts below zero', async () => {
  await changeWater('2026-01-02', 'Water', 8, (n) => n + 1);
  expect(backend.habits[1]).toEqual({ id: WATER, title: 'Water', icon: 'drop', color: '#6ba6f0', goal: 8, log: { '2026-01-02': 1 } });
  backend.habits[1]!.goal = 5;
  await changeWater('2026-01-02', 'Other', 2, (n) => n - 3);
  expect(backend.habits[1]).toMatchObject({ title: 'Water', goal: 5, log: { '2026-01-02': 0 } });
});

it('does nothing for a deleted habit', async () => {
  await changeDay('gone', '2026-01-02', (n) => n + 1);
  expect(backend.habits).toHaveLength(1);
});

it('reports a failure and goes on with the next click', async () => {
  backend.fail = true;
  await expect(changeDay('h', '2026-01-02', clicked)).rejects.toThrow('disk full');
  backend.fail = false;
  await changeDay('h', '2026-01-02', clicked);
  expect(backend.habits[0]!.log!['2026-01-02']).toBe(1);
});
