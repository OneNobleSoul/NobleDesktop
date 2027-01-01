import { describe, expect, it } from 'vitest';
import { SCENE_IDS } from '$lib/scenes';
import type { Appointment, Note, Reminder, Task } from '$lib/types';
import { autoCover, otherSeed, parseCover } from './cover';
import { nextCall, placed, planned, planWeek, steered, withoutDay } from './plan';

const note = (id: string, over: Partial<Note> = {}): Note => ({ id, title: id, body: '', color: '', pinned: false, createdAt: 0, updatedAt: 0, day: '', stage: 'none', cover: '', ...over });
const task = (id: string, over: Partial<Task> = {}): Task => ({ id, title: id, done: false, due: '', order: 0, createdAt: 0, doneAt: 0, ...over });
const bell = (id: string, over: Partial<Reminder> = {}): Reminder => ({ id, text: id, at: '2026-12-31T09:00', repeat: 'none', enabled: true, lastFired: 0, ...over });
const ids = (list: { id: string }[]) => list.map((x) => x.id);

describe('covers', () => {
  it('reads scenes and files, and nothing else', () => {
    expect(parseCover('scene:aurora:7')).toEqual({ kind: 'scene', scene: 'aurora', seed: 7 });
    expect(parseCover('file:C:\\Bilder\\a:b.png')).toEqual({ kind: 'file', path: 'C:\\Bilder\\a:b.png' });
    for (const bad of ['', 'file:', 'scene:aurora', 'scene::1', 'scene:aurora:x', 'scene:aurora:-1', 'https://example.org/a.png']) expect(parseCover(bad), bad).toBeNull();
  });
  it('gives the same id the same picture and spreads over the scenes', () => {
    const covers = Array.from({ length: 400 }, (_, i) => autoCover(`note-${i}`));
    expect(autoCover('note-7')).toBe(covers[7]);
    const parsed = covers.map((c) => parseCover(c)!);
    expect(new Set(parsed.map((c) => c.kind === 'scene' && c.scene)).size).toBeGreaterThan(SCENE_IDS.length - 3);
    expect(parsed.every((c) => c.kind === 'scene' && c.seed >= 1 && c.seed <= 9999)).toBe(true);
  });
  it('always finds another variant', () => {
    for (const seed of [1, 2, 5000, 9999]) {
      for (const random of [0, 0.5, 0.999999]) {
        const next = otherSeed(seed, random);
        expect(next).not.toBe(seed);
        expect(next >= 1 && next <= 9999).toBe(true);
      }
    }
  });
});

describe('plans', () => {
  it('gives a note a picture when it becomes a plan, and only then', () => {
    expect(planned(note('a'), { day: '2026-12-31' })).toEqual({ day: '2026-12-31', cover: autoCover('a') });
    expect(planned(note('a'), { stage: 'idea' })).toEqual({ stage: 'idea', cover: autoCover('a') });
    expect(planned(note('a', { cover: 'scene:silk:1' }), { stage: 'idea' })).toEqual({ stage: 'idea' });
    // Someone removed the picture of this plan.
    expect(planned(note('a', { stage: 'idea' }), { day: '2026-12-31' })).toEqual({ day: '2026-12-31' });
    expect(planned(note('a'), { day: '' })).toEqual({ day: '' });
  });
  it('keeps a plan without a stage visible when it loses its day', () => {
    expect(placed(note('a'), '')).toEqual({ day: '', stage: 'idea' });
    expect(placed(note('a', { stage: 'ready' }), '')).toEqual({ day: '' });
    expect(placed(note('a'), '2026-12-31')).toEqual({ day: '2026-12-31' });
  });
  it('is steered by the arrow keys', () => {
    expect(steered('2026-12-31', 'ArrowRight', '2026-12-28')).toBe('2027-01-01');
    expect(steered('2027-01-01', 'ArrowLeft', '2026-12-28')).toBe('2026-12-31');
    expect(steered('2026-12-31', 'ArrowDown', '2026-12-28')).toBe('');
    expect(steered('', 'ArrowUp', '2026-12-28')).toBe('2026-12-28');
    for (const [day, key] of [['', 'ArrowDown'], ['', 'ArrowRight'], ['2026-12-31', 'ArrowUp'], ['2026-12-31', 'c']] as const) expect(steered(day, key, '2026-12-28')).toBeNull();
  });
});

describe('planWeek', () => {
  it('sorts everything into its day', () => {
    const week = planWeek(
      '2026-12-28',
      [note('later', { day: '2027-01-01', createdAt: 2 }), note('first', { day: '2027-01-01', createdAt: 1 }), note('next week', { day: '2027-01-04' }), note('loose', { stage: 'idea' })],
      [task('done', { due: '2026-12-31', done: true }), task('open', { due: '2026-12-31', order: 9 }), task('some day')],
      [bell('noon', { at: '2026-12-31T12:00' }), bell('morning', { at: '2026-12-31T08:00' })],
    );
    expect(week.map((d) => d.day)).toHaveLength(7);
    expect(ids(week[4]!.notes)).toEqual(['first', 'later']);
    expect(ids(week[3]!.tasks)).toEqual(['open', 'done']);
    expect(ids(week[3]!.reminders)).toEqual(['morning', 'noon']);
    expect(week.flatMap((d) => d.notes)).toHaveLength(2);
  });
  it('shows a reminder that rang, but none that repeats or was switched off', () => {
    const list = [bell('rang', { enabled: false, lastFired: 5 }), bell('off', { enabled: false }), bell('daily', { repeat: 'daily' })];
    expect(ids(planWeek('2026-12-28', [], [], list)[3]!.reminders)).toEqual(['rang']);
  });
  it('lists plans without a day by stage and leaves plain notes out', () => {
    expect(ids(withoutDay([note('plain'), note('done', { stage: 'done' }), note('idea', { stage: 'idea' }), note('doing', { stage: 'doing' }), note('dated', { stage: 'doing', day: '2026-12-31' })]))).toEqual(['doing', 'idea', 'done']);
  });
});

it('finds the meeting to join next, also one that is going on', () => {
  const one = (id: string, startAt: number, endAt: number, part: Partial<Appointment> = {}) => ({ id, startAt, endAt, allDay: false, joinName: 'Zoom', ...part }) as Appointment;
  const list = [one('later', 50, 60), one('now', 10, 30), one('dinner', 12, 40, { joinName: '' }), one('trip', 0, 99, { allDay: true }), one('over', 0, 10)];
  expect(nextCall(list, 20)?.id).toBe('now');
  expect(nextCall(list, 30)?.id).toBe('later');
  expect(nextCall(list, 60)).toBeUndefined();
});
