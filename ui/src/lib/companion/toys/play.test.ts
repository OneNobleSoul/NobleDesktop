import { describe, expect, it } from 'vitest';
import type { CompanionBehavior, Platform } from '../../types';
import { Brain } from '../brain';
import { builds } from '../rig/builds';
import { Play } from './play';
import { Toybox } from './toybox';

const WIDTH = 1920;
const GROUND = 1040;
const DT = 1 / 60;
function create(mode: CompanionBehavior = 'roam', seed = 5): { pet: Brain; play: Play; box: Toybox; run: (seconds: number, each?: () => void) => void } {
  let s = seed;
  const random = () => (s = (s * 16807) % 2147483647) / 2147483647;
  const pet = new Brain(100, mode, random);
  pet.place(WIDTH, GROUND);
  const box = new Toybox(random);
  const play = new Play(pet, () => builds.cat, box, random);
  box.join(play);
  pet.errand = (dt) => play.steer(dt);
  return {
    pet,
    play,
    box,
    run(seconds, each) {
      for (let t = 0; t < seconds; t += DT) {
        box.step(DT);
        pet.tick(DT);
        each?.();
      }
    },
  };
}
const win = (x: number, y: number, w: number): Platform => ({ hwnd: 1, x, y, w, h: 300 });

describe('the ball', () => {
  it('is hunted and hit again and again, then forgotten', () => {
    for (const mode of ['roam', 'sleep', 'followMouse'] as const) {
      const { pet, play, box, run } = create(mode);
      box.throwBall(play);
      let hits = 0;
      let before = pet.pose;
      run(50, () => {
        if (pet.pose === 'bat' && before !== 'bat') hits++;
        before = pet.pose;
      });
      expect(hits, mode).toBeGreaterThan(4);
      run(60);
      expect(box.ball).toBeNull();
      expect(pet.pose).not.toBe('bat');
    }
  });
  it('can be put away at any time, and the next one is played with again', () => {
    for (const after of [0.2, 1.5, 3, 4.5, 6]) {
      const { pet, play, box, run } = create();
      box.throwBall(play);
      run(after);
      box.putAway();
      expect([box.ball, box.moving]).toEqual([null, false]);
      run(4);
      expect(pet.pose, `after ${after} s`).not.toBe('bat');
      box.throwBall(play);
      let hit = false;
      run(20, () => (hit ||= pet.pose === 'bat'));
      expect(hit, `after ${after} s`).toBe(true);
    }
  });
  it('is only watched while the user holds it', () => {
    const { pet, play, box, run } = create();
    box.throwBall(play);
    box.ball!.grab(300, 400);
    run(6);
    const { x } = pet;
    run(20, () => expect(pet.pose).toBe('alert'));
    expect(pet.x).toBe(x);
    expect(pet.facing).toBe('left');
  });
  it('is followed onto a window', () => {
    const { pet, play, box, run } = create();
    pet.setPlatforms([win(600, 700, 700)]);
    box.throwBall(play);
    box.ball!.grab(900, 600);
    run(1);
    box.ball!.release();
    let climbed = false;
    run(20, () => (climbed ||= pet.on !== null));
    expect(climbed).toBe(true);
  });
});

describe('treats', () => {
  it('are eaten one after the other', () => {
    for (const mode of ['roam', 'sleep'] as const) {
      const { pet, play, box, run } = create(mode);
      let fed = 0;
      play.onfed = () => fed++;
      box.drop('fish', play);
      box.drop('fish', play);
      const poses = new Set<string>();
      run(40, () => poses.add(pet.pose));
      expect(fed, mode).toBe(2);
      expect(box.treats).toHaveLength(0);
      expect(poses).toContain('eat');
      expect(poses).toContain('happy');
    }
  });
  it('do not pile up', () => {
    const { play, box } = create();
    for (let i = 0; i < 20; i++) box.drop('bone', play);
    expect(box.treats.length).toBeLessThanOrEqual(5);
  });
  it('lie in front of the mouth, also in the corners', () => {
    for (const x of [40, WIDTH - 40, 900]) {
      const { pet, play, box, run } = create();
      pet.x = 900;
      box.drop('fish', play);
      box.treats[0]!.x = x;
      const gaps: number[] = [];
      run(25, () => {
        const treat = box.treats[0];
        if (pet.pose !== 'eat' || !treat) return;
        const gap = (treat.x - pet.x) * (pet.facing === 'right' ? 1 : -1);
        gaps.push(gap - treat.toEdge(pet.x) * pet.size);
      });
      // The bitten edge stays at the mouth until the last bite.
      expect(gaps.length).toBeGreaterThan(100);
      expect(Math.min(...gaps)).toBeGreaterThan(20);
      expect(Math.max(...gaps)).toBeLessThan(62);
    }
  });
});

describe('the red dot', () => {
  it('is hunted until the time is up', () => {
    const { pet, run } = create('sleep');
    run(1);
    let angle = 0;
    pet.hunt(10);
    let ran = 0;
    run(10, () => {
      angle += DT;
      pet.setPointer(960 + Math.cos(angle) * 700, 900, 0);
      if (pet.pose === 'run') ran++;
    });
    expect(ran).toBeGreaterThan(60);
    expect(pet.hunting).toBe(false);
  });
});

describe('lying down on request', () => {
  it('sleeps until it is woken', () => {
    const { pet, run } = create();
    pet.doze();
    run(120, () => expect(pet.pose).toBe('sleep'));
    pet.wakeUp();
    expect(pet.pose).toBe('stretch');
    run(8);
    expect(pet.pose).not.toBe('sleep');
  });
  it('sleeps on when it was put to bed, whatever happens around it', () => {
    const { pet, play, box, run } = create();
    run(2);
    pet.behavior = 'followMouse';
    box.throwBall(play);
    run(3);
    pet.doze();
    let at = 0;
    run(1500, () => {
      pet.setPointer(200 + 150 * Math.sin((at += 0.1)), 300, 0);
      expect(pet.pose).toBe('sleep');
    });
    pet.setFocus('work');
    pet.setFocus('break');
    pet.listen(3);
    run(4);
    run(20, () => expect(pet.pose).toBe('sleep'));
    box.drop('fish', play);
    pet.wakeUp();
    run(30);
    expect(box.treats).toHaveLength(0);
  });
  it('gets down from a window to what lies below it', () => {
    for (const toy of ['ball', 'treat', 'mouse'] as const) {
      const { pet, play, box, run } = create('roam', 11);
      pet.setPlatforms([win(300, 500, 1100)]);
      pet.fallFrom(800, 300, 0, 0);
      run(0.6);
      expect(pet.on?.hwnd, toy).toBe(1);
      if (toy === 'mouse') pet.behavior = 'followMouse';
      if (toy === 'treat') box.drop('fish', play);
      if (toy === 'ball') box.throwBall(play);
      const lies = box.treats[0] ?? box.ball;
      if (lies) Object.assign(lies, { x: 800, y: GROUND - 30, vx: 0, vy: 0 });
      let jumps = 0;
      let before = pet.act;
      run(8, () => {
        if (toy === 'mouse') pet.setPointer(800, 900, 0);
        if (pet.act === 'crouch' && before !== 'crouch') jumps++;
        before = pet.act;
      });
      expect(pet.on, toy).toBeNull();
      expect(jumps, toy).toBeLessThan(4);
    }
  });
  it('changes to the other piece of a partly covered window', () => {
    const { pet, play, box, run } = create('roam', 11);
    const pieces = [win(200, 500, 400), win(1100, 500, 500)];
    pet.setPlatforms(pieces);
    pet.fallFrom(400, 300, 0, 0);
    run(0.6);
    expect(pet.on?.x).toBe(200);
    box.drop('fish', play);
    Object.assign(box.treats[0]!, { x: 1300, y: 300 });
    run(14);
    expect(box.treats).toHaveLength(0);
    expect(pet.on?.x).toBe(1100);
  });
  it('never falls asleep half outside the screen', () => {
    const { pet, run } = create('roam', 11);
    run(3);
    pet.leave('right');
    while (pet.x < WIDTH + 5) run(DT);
    pet.stay();
    pet.doze();
    run(20);
    expect(pet.pose).toBe('sleep');
    expect(pet.x).toBeLessThanOrEqual(WIDTH - 31);
  });
  it('waits while the menu is open', () => {
    const { pet, run } = create();
    run(5);
    pet.waiting = true;
    run(2);
    const { x } = pet;
    run(30);
    expect(pet.x).toBe(x);
    pet.waiting = false;
    run(60);
    expect(pet.x).not.toBe(x);
  });
});

it('forgets the ball for the red dot, and comes back to it', () => {
  const { pet, play, box, run } = create();
  box.throwBall(play);
  run(3);
  box.ball!.x = 200;
  pet.hunt(6);
  pet.setPointer(1500, GROUND - 20, 0);
  run(5);
  expect(Math.abs(pet.x - 1500)).toBeLessThan(200);
  run(8);
  expect(pet.x).toBeLessThan(1000);
});

describe('two animals', () => {
  function two(seed = 5, sizes: [number, number] = [100, 80]) {
    let s = seed;
    const random = () => (s = (s * 16807) % 2147483647) / 2147483647;
    const box = new Toybox(random);
    const players = sizes.map((size, i) => {
      const pet = new Brain(size, 'roam', random);
      pet.place(WIDTH, GROUND);
      pet.x = 600 + i * 500;
      const play = new Play(pet, () => builds.cat, box, random);
      pet.errand = (dt) => play.steer(dt);
      return { pet, play, leave: box.join(play) };
    }) as [Player, Player];
    return {
      box, a: players[0], b: players[1],
      run(seconds: number, each?: () => void) {
        for (let t = 0; t < seconds; t += DT) {
          box.step(DT);
          for (const { pet } of players) pet.tick(DT);
          each?.();
        }
      },
    };
  }
  interface Player { pet: Brain; play: Play; leave: () => void }
  function swats({ a, b, run }: ReturnType<typeof two>, seconds: number): [number, number] {
    const count: [number, number] = [0, 0];
    const before = ['', ''];
    run(seconds, () =>
      [a, b].forEach(({ pet }, i) => {
        if (pet.pose === 'bat' && before[i] !== 'bat') count[i as 0 | 1]++;
        before[i] = pet.pose;
      }),
    );
    return count;
  }

  it('play the ball to each other', () => {
    for (const toy of ['yarn', 'tennis', 'mouse'] as const) {
      for (const sizes of [[100, 80], [60, 200]] as [number, number][]) {
        const pair = two(7, sizes);
        pair.box.throwBall(pair.a.play, toy);
        const [first, second] = swats(pair, 45);
        expect(first, `${toy} ${sizes}`).toBeGreaterThan(1);
        expect(second, `${toy} ${sizes}`).toBeGreaterThan(1);
      }
    }
  });
  it('only one of them goes after it, the other one watches', () => {
    const { a, b, box, run } = two();
    box.throwBall(a.play);
    let both = 0;
    run(30, () => (both += a.pet.pose === 'bat' && b.pet.pose === 'bat' ? DT : 0));
    expect(both).toBeLessThan(2);
  });
  it('the turn goes on when one is in the hand', () => {
    const pair = two();
    const { a, b, box } = pair;
    box.throwBall(a.play);
    pair.run(1);
    a.pet.grab(300, 300);
    const [held, free] = swats(pair, 25);
    expect(held).toBe(0);
    expect(free).toBeGreaterThan(1);
    expect(b.pet.act).not.toBe('held');
  });
  it('a treat is only for one of them, and both get their own', () => {
    const { a, b, box, run } = two();
    const fed = { a: 0, b: 0 };
    a.play.onfed = () => fed.a++;
    b.play.onfed = () => fed.b++;
    box.drop('fish', b.play);
    run(20);
    expect([fed, box.treats.length]).toEqual([{ a: 0, b: 1 }, 0]);
    box.drop('fish', a.play);
    box.drop('fish', b.play);
    run(25);
    expect([fed, box.treats.length]).toEqual([{ a: 1, b: 2 }, 0]);
  });
  it('putting the ball away in the middle of a swing leaves nobody with a lifted paw', () => {
    for (const after of [1, 2, 3, 4, 5]) {
      const { a, b, box, run } = two();
      box.throwBall(a.play);
      run(after);
      box.putAway();
      run(4);
      expect([a.pet.pose, b.pet.pose], `after ${after} s`).not.toContain('bat');
    }
  });
  it('the ball stays when one leaves, its treats do not', () => {
    const { a, b, box, run } = two();
    box.throwBall(a.play);
    box.drop('fish', a.play);
    box.drop('fish', b.play);
    a.leave();
    run(0.1);
    expect([box.ball !== null, box.treats.length]).toEqual([true, 1]);
  });
});
