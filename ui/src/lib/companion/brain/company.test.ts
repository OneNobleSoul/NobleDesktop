import { describe, expect, it } from 'vitest';
import type { CompanionBehavior, Platform } from '../../types';
import { Brain } from '../brain';
import { Company } from './company';

const WIDTH = 1920;
const GROUND = 1040;
const DT = 1 / 60;
function dice(seed: number): () => number {
  let s = seed;
  return () => {
    s = (s * 1664525 + 1013904223) % 4294967296;
    return s / 4294967296;
  };
}
interface Options { seed?: number; sizes?: [number, number]; modes?: [CompanionBehavior, CompanionBehavior]; width?: number }
function create({ seed = 3, sizes = [100, 80], modes = ['roam', 'roam'], width = WIDTH }: Options = {}) {
  const random = dice(seed);
  const brain = (i: 0 | 1) => {
    const b = new Brain(sizes[i], modes[i], random);
    b.place(width, GROUND);
    return b;
  };
  const [a, b] = [brain(0), brain(1)];
  b.x = a.x - sizes[0] * 2;
  const company = new Company(a, b, random);
  for (const one of [a, b]) one.errand = (dt) => company.steer(one, dt);
  return {
    a, b, company,
    run(seconds: number, each?: () => void) {
      for (let t = 0; t < seconds; t += DT) {
        company.tick(DT);
        a.tick(DT);
        b.tick(DT);
        each?.();
      }
    },
  };
}
const mean = (a: Brain, b: Brain) => (a.size + b.size) / 2;
/** Runs until they chase each other. */
function untilChase(pair: ReturnType<typeof create>): void {
  for (let i = 0; i < 4000 && !pair.company.chasing; i++) pair.run(0.1);
  expect(pair.company.chasing).toBe(true);
}

function everChases(company: Company, run: ReturnType<typeof create>['run']): boolean {
  let chases = false;
  run(600, () => (chases ||= company.chasing));
  return chases;
}

describe('the chase', () => {
  it('comes up by itself, has catches and ends in time', () => {
    for (const seed of [1, 2, 3, 4, 5]) {
      const pair = create({ seed });
      const { a, b, company } = pair;
      untilChase(pair);
      let [seconds, catches, near] = [0, 0, false];
      for (; seconds < 30 && company.chasing; seconds += DT) {
        pair.run(DT / 2);
        const now = Math.abs(a.x - b.x) < mean(a, b) * 0.7 && a.act === 'air' && b.act === 'air';
        if (now && !near) catches++;
        near = now;
      }
      // A jump at the end is finished first.
      expect(seconds, `seed ${seed}`).toBeLessThan(13.5);
      expect(catches, `seed ${seed}`).toBeGreaterThan(0);
      expect(catches, `seed ${seed}`).toBeLessThanOrEqual(4);
    }
  });

  it('happens now and then, not all the time', () => {
    const { company, run } = create();
    let [chasing, chases, before] = [0, 0, false];
    run(1800, () => {
      if (company.chasing) chasing += DT;
      if (company.chasing && !before) chases++;
      before = company.chasing;
    });
    expect(chases).toBeGreaterThan(4);
    expect(chases).toBeLessThan(25);
    expect(chasing / 1800).toBeLessThan(0.12);
  });

  it('ends at once when one of them has something else to do', () => {
    const wishes: Record<string, (b: Brain) => void> = {
      hand: (b) => b.grab(300, 300),
      bubble: (b) => b.listen(5),
      menu: (b) => (b.waiting = true),
      bed: (b) => b.doze(),
      laser: (b) => b.hunt(10),
      focus: (b) => b.setFocus('work'),
      away: (b) => b.leave('left', true),
      motion: (b) => (b.still = true),
    };
    for (const [name, wish] of Object.entries(wishes)) {
      const pair = create();
      untilChase(pair);
      wish(pair.b);
      pair.run(DT * 2.5);
      expect(pair.company.chasing, name).toBe(false);
      pair.run(5);
      expect(pair.a.pose, name).not.toBe('run');
    }
  });

  it('does not begin while there should be quiet', () => {
    const quiet: Record<string, (b: Brain) => void> = {
      focus: (b) => b.setFocus('work'),
      night: (b) => b.setHour(2),
      alone: (b) => b.setPointer(-1, -1, 400_000),
      motion: (b) => (b.still = true),
      asleep: (b) => b.doze(),
    };
    for (const [name, set] of Object.entries(quiet)) {
      const { a, b, company, run } = create();
      for (const one of name === 'asleep' ? [b] : [a, b]) set(one);
      expect(everChases(company, run), name).toBe(false);
    }
    for (const mode of ['sleep', 'followMouse'] as const) {
      const { company, run } = create({ modes: ['roam', mode] });
      expect(everChases(company, run), mode).toBe(false);
    }
  });

  it('stays on the screen and on the same surface', () => {
    for (const sizes of [[100, 80], [48, 240], [240, 48], [240, 240]] as [number, number][]) {
      const pair = create({ sizes, seed: 11 });
      const { a, b, company } = pair;
      let chases = 0;
      let lost = 0;
      pair.run(900, () => {
        if (company.chasing) chases++;
        // Also true for NaN.
        for (const one of [a, b]) if (!(one.x > 0 && one.x < WIDTH && one.y <= GROUND + 0.01)) lost++;
      });
      expect(chases, sizes.join()).toBeGreaterThan(0);
      expect(lost, sizes.join()).toBe(0);
    }
  });

  it('needs room', () => {
    const { company, run } = create({ width: 480 });
    expect(everChases(company, run)).toBe(false);
  });
});

describe('side by side', () => {
  it('lies down next to the one that sleeps already', () => {
    for (const seed of [1, 2, 3, 4, 5, 6]) {
      for (const at of [60, 900, WIDTH - 60]) {
        const { a, b, run } = create({ seed });
        for (const one of [a, b]) one.setHour(23);
        a.x = at;
        a.doze();
        for (let i = 0; i < 3000 && !(b.inBed && a.inBed); i++) run(0.1);
        const gap = Math.abs(a.x - b.x) / mean(a, b);
        expect(gap, `seed ${seed} at ${at}`).toBeGreaterThan(0.69);
        expect(gap, `seed ${seed} at ${at}`).toBeLessThan(1.05);
      }
    }
  });

  it('moves over when both are put to bed on the same spot, but does not walk far', () => {
    const near = create();
    near.b.x = near.a.x + 10;
    for (const one of [near.a, near.b]) one.doze();
    near.run(6);
    expect([near.a.inBed, near.b.inBed]).toEqual([true, true]);
    expect(Math.abs(near.a.x - near.b.x) / mean(near.a, near.b)).toBeGreaterThan(0.69);

    const far = create();
    far.b.x = 300;
    for (const one of [far.a, far.b]) one.doze();
    far.run(6);
    expect(far.b.x).toBe(300);
  });

  const SIZES: [number, number][] = [[100, 80], [200, 60], [250, 50], [50, 250]];
  const apart = (a: Brain, b: Brain) => Math.abs(a.x - b.x) / mean(a, b);

  it('two sleepers share the corner, whatever their size is', () => {
    for (const sizes of SIZES) {
      const { a, b, run } = create({ modes: ['sleep', 'sleep'], sizes });
      run(200);
      expect([a.inBed, b.inBed], sizes.join()).toEqual([true, true]);
      expect(apart(a, b), sizes.join()).toBeGreaterThan(0.69);
    }
  });

  it('one that comes home lies down next to somebody in its corner', () => {
    for (const comes of ['a', 'b'] as const) {
      const pair = create({ modes: comes === 'a' ? ['sleep', 'roam'] : ['roam', 'sleep'] });
      const [home, guest] = comes === 'a' ? [pair.a, pair.b] : [pair.b, pair.a];
      guest.x = home.world.right(null) - 10;
      guest.doze();
      home.x = 900;
      home.rest('sit', 1);
      pair.run(60);
      expect([home.inBed, guest.x], comes).toEqual([true, home.world.right(null) - 10]);
      expect(apart(home, guest), comes).toBeGreaterThan(0.69);
    }
  });

  it('two that follow the mouse find their places and then keep still', () => {
    for (const sizes of SIZES) {
      const { a, b, run } = create({ modes: ['followMouse', 'followMouse'], sizes });
      for (const x of [700, 60, 1500, WIDTH - 60]) {
        const point = () => {
          for (const one of [a, b]) one.setPointer(x, GROUND - 20, 0);
        };
        run(10, point);
        let [close, changes, before] = [0, 0, ''];
        run(10, () => {
          point();
          if (a.act === 'rest' && b.act === 'rest' && apart(a, b) < 0.45) close += DT;
          const now = b.pose + b.act;
          if (now !== before) changes++;
          before = now;
        });
        expect(close, `${sizes} at ${x}`).toBeLessThan(1);
        expect(changes, `${sizes} at ${x}`).toBeLessThan(25);
      }
    }
  });

  it('gets past one that sleeps at the end of a window', () => {
    const { a, b, run } = create({ modes: ['roam', 'followMouse'] });
    for (const one of [a, b]) {
      one.setPlatforms([{ hwnd: 1, x: 400, y: 500, w: 600, h: 300 }]);
      [one.on, one.y] = [one.world.platforms[0]!, 500];
    }
    [a.x, b.x] = [a.world.right(a.on), 800];
    a.doze();
    run(8, () => b.setPointer(1050, 900, 0));
    expect([a.inBed, b.on]).toEqual([true, null]);
  });
});

it('steps aside when both rest on the same spot', () => {
  for (const at of [70, 900, WIDTH - 70]) {
    const { a, b, run } = create();
    a.x = b.x = at;
    a.rest('loaf', 60);
    b.rest('loaf', 60);
    run(5);
    expect(Math.abs(a.x - b.x) / mean(a, b), `at ${at}`).toBeGreaterThan(0.6);
    expect(a.x).toBe(at);
  }
});

it('puts them side by side without a walk when nothing may move', () => {
  for (const at of [70, 900, WIDTH - 70]) {
    const still = create();
    for (const one of [still.a, still.b]) one.still = true;
    still.a.x = still.b.x = at;
    still.run(2);
    expect(Math.abs(still.a.x - still.b.x) / mean(still.a, still.b), `at ${at}`).toBeGreaterThan(0.6);

    const paused = create();
    paused.a.x = paused.b.x = at;
    for (const one of [paused.a, paused.b]) one.nap();
    paused.company.spread();
    expect(Math.abs(paused.a.x - paused.b.x) / mean(paused.a, paused.b), `at ${at}`).toBeGreaterThan(0.6);
    const { x } = paused.b;
    paused.company.spread();
    expect(paused.b.x).toBe(x);
  }
});

it('leaves each other alone on different windows', () => {
  const { a, b, company, run } = create();
  const win = (hwnd: number, x: number): Platform => ({ hwnd, x, y: 500, w: 900, h: 300 });
  for (const one of [a, b]) one.setPlatforms([win(1, 0), win(2, 950)]);
  [a.on, a.x, a.y] = [a.world.platforms[0]!, 500, 500];
  a.doze();
  [b.on, b.x, b.y] = [b.world.platforms[1]!, 1200, 500];
  run(0.5);
  expect(company.chasing).toBe(false);
  expect(b.bedside()).toBeNull();
  company.end();
  expect(a.bedside()).toBeNull();
});
