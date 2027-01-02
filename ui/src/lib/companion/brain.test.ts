import { describe, expect, it } from 'vitest';
import type { CompanionBehavior, Platform } from '../types';
import { Brain } from './brain';
import { choose, isNight, weight, type Mood } from './brain/mood';

const WIDTH = 1920;
const GROUND = 1040;
/** Repeatable numbers, so a failure can be reproduced. */
function dice(seed: number): () => number {
  let s = seed;
  return () => {
    s = (s * 1664525 + 1013904223) % 4294967296;
    return s / 4294967296;
  };
}
function create(mode: CompanionBehavior = 'roam', seed = 7): Brain {
  const b = new Brain(100, mode, dice(seed));
  b.place(WIDTH, GROUND);
  return b;
}
function run(b: Brain, seconds: number, each?: () => void, dt = 1 / 60): void {
  for (let t = 0; t < seconds; t += dt) {
    b.tick(dt);
    each?.();
  }
}
const win = (hwnd: number, x: number, y: number, w = 500): Platform => ({ hwnd, x, y, w, h: 300 });

describe('roam', () => {
  it('walks, rests and stays on the screen', () => {
    const b = create();
    const poses = new Set<string>();
    run(b, 300, () => {
      poses.add(b.pose);
      expect(b.x).toBeGreaterThan(0);
      expect(b.x).toBeLessThan(WIDTH);
      expect(b.y).toBeLessThanOrEqual(GROUND + 0.01);
    });
    for (const pose of ['walk', 'sit', 'loaf']) expect(poses).toContain(pose);
    expect(b.body.walked).toBeGreaterThan(100);
  });

  it('jumps on windows and stands exactly on their edge', () => {
    const b = create();
    b.setPlatforms([win(1, 1100, 700), win(2, 500, 480)]);
    const visited = new Set<number>();
    run(b, 600, () => {
      if (b.on && b.act !== 'air') {
        visited.add(b.on.hwnd);
        expect(b.y).toBe(b.on.y);
        expect(b.x).toBeGreaterThanOrEqual(b.on.x);
        expect(b.x).toBeLessThanOrEqual(b.on.x + b.on.w);
      }
    });
    expect(visited.size).toBe(2);
  });

  it('rides along, falls when the window closes and lands on the ground', () => {
    const b = create();
    b.setPlatforms([win(1, 1200, 600)]);
    b.leap(b.world.platforms[0]!, 1450);
    run(b, 6, undefined);
    while (b.on === null || b.act === 'air') b.tick(1 / 60);
    b.rest('sit', 30);
    const x = b.x;
    expect(b.setPlatforms([win(1, 1230, 630)])).toBe(true);
    expect(b.x).toBe(x + 30);
    expect(b.y).toBe(630);
    expect(b.drawX).toBeCloseTo(x);
    run(b, 1);
    expect(b.drawX).toBeCloseTo(b.x, 0);
    b.setPlatforms([]);
    expect(b.pose).toBe('fall');
    run(b, 1);
    expect(b.y).toBe(GROUND);
    expect(b.act).not.toBe('air');
  });
});

describe('follow the mouse', () => {
  it('runs to the pointer and plays when it rests', () => {
    const b = create('followMouse');
    b.setPointer(300, 900, 0);
    const poses = new Set<string>();
    run(b, 2, () => poses.add(b.pose));
    expect(poses).toContain('run');
    run(b, 6);
    expect(Math.abs(b.x - 300)).toBeLessThan(110);
    let jumped = false;
    run(b, 14, () => (jumped ||= b.act === 'air'));
    expect(jumped).toBe(true);
  });
  it('climbs to the window below the pointer', () => {
    const b = create('followMouse');
    b.setPlatforms([win(1, 1100, 600)]);
    b.setPointer(1350, 560, 0);
    run(b, 5);
    expect(b.on?.hwnd).toBe(1);
  });
});

it('gets off a window when the pointer rests far beside it, without trembling at the edge', () => {
  for (const mode of ['roam', 'followMouse'] as const) {
    for (const [x, pointer] of [[570, 60], [925, 1500]] as const) {
      const b = create(mode);
      b.setPlatforms([win(1, 500, 600)]);
      [b.on, b.x, b.y] = [b.world.platforms[0]!, x, 600];
      if (mode === 'roam') b.hunt(20);
      let [changes, before] = [0, ''];
      run(b, 3, () => {
        b.setPointer(pointer, 1000, 0);
        const now = b.pose + b.act;
        if (b.on && now !== before) changes++;
        before = now;
      });
      expect(b.on, `${mode} ${x}`).toBeNull();
      expect(changes, `${mode} ${x}`).toBeLessThan(8);
    }
  }
});

describe('sleep', () => {
  it('sleeps in its corner, wakes up on petting and goes back', () => {
    const b = create('sleep');
    const home = b.x;
    run(b, 200);
    expect(b.pose).toBe('sleep');
    expect(b.x).toBe(home);
    for (let i = 0; i < 6; i++) b.pet(15);
    expect(b.pose).toBe('happy');
    run(b, 4);
    expect(b.pose).toBe('sit');
    run(b, 40);
    expect(b.pose).toBe('sleep');
  });
  it('walks home after it was carried away', () => {
    const b = create('sleep');
    b.grab(400, 300);
    run(b, 1);
    b.release();
    run(b, 60);
    expect(Math.abs(b.x - b.world.right(null))).toBeLessThan(60);
    expect(b.pose).toBe('sleep');
  });
});

describe('reactions', () => {
  it('shows hearts while it is petted, but not too many', () => {
    const b = create();
    let hearts = 0;
    b.onheart = () => hearts++;
    run(b, 2, () => b.pet(4));
    expect(hearts).toBeGreaterThan(1);
    expect(hearts).toBeLessThan(7);
  });

  it('jumps on the spot and lands where it was', () => {
    const b = create();
    const { x } = b;
    b.jumpForJoy();
    expect(b.pose).toBe('jump');
    let top = GROUND;
    run(b, 1.5, () => (top = Math.min(top, b.y)));
    expect(top).toBeLessThan(GROUND - 80);
    expect(b.y).toBe(GROUND);
    expect(b.x).toBeCloseTo(x);
  });

  it('hangs from the hand and falls when it is released', () => {
    const b = create();
    b.grab(500, 200);
    expect(b.pose).toBe('hang');
    run(b, 1);
    expect(b.x).toBeCloseTo(500, 0);
    b.drag(900, 200);
    b.tick(1 / 60);
    b.tick(1 / 60);
    expect(Math.abs(b.body.tilt)).toBeGreaterThan(1);
    b.release();
    expect(b.pose).toBe('fall');
    run(b, 2);
    expect(b.y).toBe(GROUND);
  });

  it('stays while a bubble is open and moves on afterwards', () => {
    const b = create();
    b.goTo(200, false);
    b.listen(Infinity, true);
    const { x } = b;
    run(b, 60);
    expect(b.x).toBe(x);
    expect(b.pose).toBe('alert');
    b.listen(0);
    run(b, 120);
    expect(b.x).not.toBe(x);
  });

  it('stretches when a break starts and stays calm in a work phase', () => {
    const b = create();
    b.setFocus('work');
    let fast = false;
    run(b, 240, () => (fast ||= b.pose === 'run' || b.act === 'air'));
    expect(fast).toBe(false);
    b.rest('loaf', 100);
    b.setFocus('break');
    expect(b.pose).toBe('stretch');
  });

  it('falls asleep when the user is away and wakes up later', () => {
    const b = create();
    b.setPointer(-1, -1, 400_000);
    run(b, 120, undefined, 0.1);
    expect(b.pose).toBe('sleep');
    b.setPointer(500, 500, 0);
    const poses = new Set<string>();
    run(b, 8, () => poses.add(b.pose));
    expect(poses).toContain('stretch');
  });

  it('never leaves its place with reduced motion', () => {
    const b = create();
    b.still = true;
    b.setPlatforms([win(1, 1100, 700)]);
    const { x } = b;
    run(b, 400, undefined, 0.1);
    expect(b.x).toBe(x);
  });

  it('takes a nap on solid ground when everything pauses in mid-air', () => {
    const b = create();
    b.jumpForJoy();
    run(b, 0.2);
    b.nap();
    expect(b.pose).toBe('sleep');
    expect(b.y).toBe(GROUND);
    expect(b.moving).toBe(false);
  });

  it('takes a nap on the screen when everything pauses on its way in', () => {
    const b = create();
    b.enter('left');
    run(b, 0.5);
    expect(b.x).toBeLessThan(0);
    b.nap();
    expect(b.x).toBeGreaterThan(30);
  });

  it('never falls asleep by itself when it has to stay awake', () => {
    const b = create();
    b.setHour(23);
    b.setPointer(-1, -1, 400_000);
    run(b, 60, undefined, 0.05);
    expect(b.pose).toBe('sleep');
    b.wakeful = true;
    run(b, 4, undefined, 0.05);
    let walked = 0;
    let before = b.x;
    run(b, 1800, () => {
      expect(b.pose).not.toBe('sleep');
      walked += Math.abs(b.x - before);
      before = b.x;
    }, 0.05);
    expect(walked).toBeGreaterThan(5000);
    // A nap the user wants is something else.
    b.doze();
    run(b, 900, undefined, 0.05);
    expect(b.pose).toBe('sleep');
  });

  it('keeps its bed at home also when it has to stay awake', () => {
    const b = create('sleep');
    b.wakeful = true;
    run(b, 300, undefined, 0.1);
    expect(b.pose).toBe('sleep');
  });
});

describe('mood', () => {
  const day: Mood = { calm: false, alone: false, night: false, wakeful: false, awake: 0, windows: true, abroad: false, cosy: false };
  it('sleeps more at night and while nobody is there', () => {
    expect(weight('sleep', { ...day, night: true })).toBeGreaterThan(weight('sleep', { ...day, awake: 900 }));
    expect(weight('run', { ...day, alone: true })).toBe(0);
    expect(weight('climb', { ...day, windows: false })).toBe(0);
  });
  it('never repeats the wish it should avoid', () => {
    const random = dice(3);
    for (let i = 0; i < 200; i++) expect(choose(day, random, 'sit')).not.toBe('sit');
  });
  it('knows the night', () => {
    expect([21, 22, 3, 6].map(isNight)).toEqual([false, true, true, false]);
  });
});
