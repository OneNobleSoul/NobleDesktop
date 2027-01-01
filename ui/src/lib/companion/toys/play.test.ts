import { describe, expect, it } from 'vitest';
import type { CompanionBehavior, Platform } from '../../types';
import { Brain } from '../brain';
import { builds } from '../rig/builds';
import { Play } from './play';

const WIDTH = 1920;
const GROUND = 1040;
const DT = 1 / 60;
function create(mode: CompanionBehavior = 'roam', seed = 5): { pet: Brain; play: Play; run: (seconds: number, each?: () => void) => void } {
  let s = seed;
  const random = () => (s = (s * 16807) % 2147483647) / 2147483647;
  const pet = new Brain(100, mode, random);
  pet.place(WIDTH, GROUND);
  const play = new Play(pet, () => builds.cat, random);
  pet.errand = (dt) => play.steer(dt);
  return {
    pet,
    play,
    run(seconds, each) {
      for (let t = 0; t < seconds; t += DT) {
        play.step(DT);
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
      const { pet, play, run } = create(mode);
      play.throwBall();
      let hits = 0;
      let before = pet.pose;
      run(50, () => {
        if (pet.pose === 'bat' && before !== 'bat') hits++;
        before = pet.pose;
      });
      expect(hits, mode).toBeGreaterThan(4);
      run(60);
      expect(play.ball).toBeNull();
      expect(pet.pose).not.toBe('bat');
    }
  });
  it('can be put away at any time, and the next one is played with again', () => {
    for (const after of [0.2, 1.5, 3, 4.5, 6]) {
      const { pet, play, run } = create();
      play.throwBall();
      run(after);
      play.putAway();
      expect([play.ball, play.moving]).toEqual([null, false]);
      run(4);
      expect(pet.pose, `after ${after} s`).not.toBe('bat');
      play.throwBall();
      let hit = false;
      run(20, () => (hit ||= pet.pose === 'bat'));
      expect(hit, `after ${after} s`).toBe(true);
    }
  });
  it('is only watched while the user holds it', () => {
    const { pet, play, run } = create();
    play.throwBall();
    play.ball!.grab(300, 400);
    run(6);
    const { x } = pet;
    run(20, () => expect(pet.pose).toBe('alert'));
    expect(pet.x).toBe(x);
    expect(pet.facing).toBe('left');
  });
  it('is followed onto a window', () => {
    const { pet, play, run } = create();
    pet.setPlatforms([win(600, 700, 700)]);
    play.throwBall();
    play.ball!.grab(900, 600);
    run(1);
    play.ball!.release();
    let climbed = false;
    run(20, () => (climbed ||= pet.on !== null));
    expect(climbed).toBe(true);
  });
});

describe('treats', () => {
  it('are eaten one after the other', () => {
    for (const mode of ['roam', 'sleep'] as const) {
      const { pet, play, run } = create(mode);
      let fed = 0;
      play.onfed = () => fed++;
      play.drop('fish');
      play.drop('fish');
      const poses = new Set<string>();
      run(40, () => poses.add(pet.pose));
      expect(fed, mode).toBe(2);
      expect(play.treats).toHaveLength(0);
      expect(poses).toContain('eat');
      expect(poses).toContain('happy');
    }
  });
  it('do not pile up', () => {
    const { play } = create();
    for (let i = 0; i < 20; i++) play.drop('bone');
    expect(play.treats.length).toBeLessThanOrEqual(5);
  });
  it('lie in front of the mouth, also in the corners', () => {
    for (const x of [40, WIDTH - 40, 900]) {
      const { pet, play, run } = create();
      pet.x = 900;
      play.drop('fish');
      play.treats[0]!.x = x;
      const gaps: number[] = [];
      run(25, () => {
        const treat = play.treats[0];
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
    const { pet, play, run } = create();
    run(2);
    pet.behavior = 'followMouse';
    play.throwBall();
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
    play.drop('fish');
    pet.wakeUp();
    run(30);
    expect(play.treats).toHaveLength(0);
  });
  it('gets down from a window to what lies below it', () => {
    for (const toy of ['ball', 'treat', 'mouse'] as const) {
      const { pet, play, run } = create('roam', 11);
      pet.setPlatforms([win(300, 500, 1100)]);
      pet.fallFrom(800, 300, 0, 0);
      run(0.6);
      expect(pet.on?.hwnd, toy).toBe(1);
      if (toy === 'mouse') pet.behavior = 'followMouse';
      if (toy === 'treat') play.drop('fish');
      if (toy === 'ball') play.throwBall();
      const lies = play.treats[0] ?? play.ball;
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
    const { pet, play, run } = create('roam', 11);
    const pieces = [win(200, 500, 400), win(1100, 500, 500)];
    pet.setPlatforms(pieces);
    pet.fallFrom(400, 300, 0, 0);
    run(0.6);
    expect(pet.on?.x).toBe(200);
    play.drop('fish');
    Object.assign(play.treats[0]!, { x: 1300, y: 300 });
    run(14);
    expect(play.treats).toHaveLength(0);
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
