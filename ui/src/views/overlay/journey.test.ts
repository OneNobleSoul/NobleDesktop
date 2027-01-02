import { beforeEach, expect, it } from 'vitest';
import { Journey, type Traveller } from './journey';

/** An animal that only writes down what it is told. */
class Fake implements Traveller {
  act: Traveller['act'] = 'rest';
  size = 100;
  did: string[] = [];
  leave = (side: string, fast?: boolean) => void this.did.push(`leave ${side}${fast ? ' fast' : ''}`);
  stay = () => void this.did.push('stay');
  enter = (side: string, behind = 0) => void this.did.push(`enter ${side} ${behind}`);
}
let a: Fake;
let b: Fake;
let went: number[];
let allowed: boolean;
let group: Fake[];
let journey: Journey;
const done = () => new Promise((r) => setTimeout(r));
beforeEach(() => {
  [a, b] = [new Fake(), new Fake()];
  [went, allowed, group] = [[], true, [a, b]];
  journey = new Journey(() => group, async (to) => {
    went.push(to);
    return allowed;
  });
});

it('crosses once, as soon as both are out', async () => {
  journey.depart(1, 'right', true);
  expect([a.did, b.did]).toEqual([['leave right fast'], ['leave right fast']]);
  journey.left(a, 'right');
  journey.step(3);
  expect(went).toEqual([]);
  journey.left(b, 'right');
  for (let i = 0; i < 20; i++) journey.step(1);
  await done();
  expect(went).toEqual([1]);
  journey.step(20);
  expect([went, journey.told]).toEqual([[1], false]);
});

it('leaves nobody behind who can be seen on the way or in the hand', async () => {
  journey.depart(1, 'left', false);
  journey.left(a, 'left');
  // It wanders slowly, so the other one runs after it.
  expect([a.did, b.did]).toEqual([['leave left'], ['leave left', 'leave left fast']]);
  for (const act of ['go', 'crouch', 'air', 'held'] as const) {
    b.act = act;
    journey.step(300);
  }
  await done();
  expect(went).toEqual([]);
  journey.left(b, 'left');
  await done();
  expect(went).toEqual([1]);
});

it('does not wait for ever for one that stays', async () => {
  journey.depart(1, 'right', false);
  journey.left(a, 'right');
  journey.step(39);
  expect([went, a.did.at(-1)]).toEqual([[], 'leave right']);
  // Nobody has sent them, so they do not go without it.
  journey.step(2);
  expect([went, a.did.at(-1), b.did.at(-1)]).toEqual([[], 'enter right 0', 'stay']);

  journey.depart(1, 'right', true);
  journey.left(a, 'right');
  journey.step(39);
  expect(went).toEqual([]);
  journey.step(2);
  await done();
  expect(went).toEqual([1]);
});

it('comes back when it is called, also from outside', () => {
  journey.depart(1, 'right', true);
  journey.left(a, 'right');
  journey.cancel();
  expect([a.did.at(-1), b.did.at(-1), journey.told]).toEqual(['enter right 0', 'stay', false]);
  journey.step(20);
  expect(went).toEqual([]);
});

it('comes back one after the other when the other monitor is not free', async () => {
  allowed = false;
  journey.depart(1, 'right', true);
  journey.left(a, 'right');
  journey.left(b, 'right');
  await done();
  expect([a.did.at(-1), b.did.at(-1)]).toEqual(['enter right 0', 'enter right 90']);
  // It was told to live there, so putting it down here later still changes its home.
  expect(journey.told).toBe(true);
});

it('goes at once when nobody would see it, and sets off again after a pause', async () => {
  journey.depart(1, 'right', true, true);
  await done();
  expect([went, a.did]).toEqual([[1], []]);
  journey.depart(2, 'left', true);
  journey.left(a, 'right');
  journey.pause();
  expect(a.did).toEqual(['leave left fast', 'leave left fast']);
  journey.left(a, 'right');
  journey.left(b, 'right');
  await done();
  expect(went).toEqual([1, 2]);
});

it('travels alone like before', async () => {
  group = [a];
  journey.depart(1, 'right', false);
  journey.left(a, 'right');
  await done();
  expect([went, b.did]).toEqual([[1], []]);
});

it('fetches one that does not belong to the group any more', async () => {
  journey.depart(1, 'left', true);
  journey.left(b, 'left');
  group = [a];
  journey.step(0.1);
  expect(b.did.at(-1)).toBe('enter left 0');
  expect(went).toEqual([]);
  journey.left(a, 'left');
  await done();
  expect(went).toEqual([1]);
  // It set off with the others, and is outside after they are gone.
  journey.left(b, 'left');
  expect(b.did).toEqual(['leave left fast', 'enter left 0', 'enter left 0']);
});
