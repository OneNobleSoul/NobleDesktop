import { describe, expect, it } from 'vitest';
import type { Platform } from '../../types';
import { Brain } from '../brain';
import { World } from '../brain/world';
import { builds } from '../rig/builds';
import { SKIN_IDS, skinDef } from '../skins';
import { Ball } from './ball';
import { createToy } from './create';
import { Play } from './play';
import type { Toy } from './toy';
import { Toybox } from './toybox';
import { Treat, treatFor } from './treat';
import { bitesOf, bittenAt, TREAT_ART } from './treat-art';

const SIZE = 100;
const GROUND = 1040;
const p = (hwnd: number, x: number, y: number, w: number): Platform => ({ hwnd, x, y, w, h: 300 });
function world(...list: Platform[]): World {
  const w = new World(SIZE);
  w.ground = GROUND;
  w.setPlatforms(list);
  return w;
}
function run(toy: Toy, seconds: number, each: () => void = () => {}, dt = 1 / 60): void {
  for (let t = 0; t < seconds; t += dt) {
    toy.step(dt);
    each();
  }
}
const inside = (toy: Toy, w: World): boolean => toy.x >= toy.r && toy.x <= w.width - toy.r && toy.y >= toy.r && toy.y <= w.ground - toy.r;
const finite = (toy: Ball): boolean => [toy.x, toy.y, toy.vx, toy.vy, toy.turn].every(Number.isFinite) && !/NaN|Infinity/.test(toy.thread);
const points = (ball: Ball, axis: 0 | 1): number[] => ball.thread.match(/-?[\d.]+/g)!.map(Number).filter((_, i) => i % 2 === axis);
const lowest = (ball: Ball): number => Math.max(...points(ball, 1));

describe('ball', () => {
  it('bounces lower and lower and comes to rest', () => {
    const ball = new Ball(world(), 400, 500);
    const peaks: number[] = [];
    let up = false;
    run(ball, 6, () => {
      if (up && ball.vy >= 0) peaks.push(ball.y);
      up = ball.vy < 0;
    });
    expect(peaks.length).toBeGreaterThan(1);
    expect(peaks.length).toBeLessThan(8);
    expect(peaks).toEqual(peaks.toSorted((a, b) => a - b));
    expect(ball).toMatchObject({ awake: false, air: false, vx: 0, vy: 0, y: GROUND - ball.r });
  });

  it('turns with the distance it rolls', () => {
    const ball = new Ball(world(), 400, GROUND);
    run(ball, 1);
    const from = { x: ball.x, turn: ball.turn };
    ball.kick(450, 0);
    run(ball, 5);
    expect(ball.x - from.x).toBeGreaterThan(SIZE);
    expect(ball.turn - from.turn).toBeCloseTo(((ball.x - from.x) / ball.r) * (180 / Math.PI));
    expect(ball.awake).toBe(false);
  });

  it('never leaves the screen', () => {
    for (const [vx, vy] of [[9000, 0], [-9000, -200], [3000, -9000], [-50, -9000]] as const) {
      const w = world(p(1, 200, 500, 1700));
      const ball = new Ball(w, 960, 700);
      ball.kick(vx, vy);
      run(ball, 10, () => expect(inside(ball, w)).toBe(true));
      expect(ball.awake).toBe(false);
    }
  });

  it('bounces back from the edge of the screen', () => {
    const ball = new Ball(world(), 1850, GROUND);
    run(ball, 1);
    ball.kick(900, 0);
    run(ball, 0.2);
    expect(ball.vx).toBeLessThan(0);
  });

  it('survives any time step', () => {
    for (const dt of [0, -1, NaN, 1, 30, 1e-9]) {
      const w = world(p(1, 100, 500, 600));
      const ball = new Ball(w, 400, 300);
      ball.kick(700, -400);
      for (let i = 0; i < 20; i++) ball.step(dt);
      expect(finite(ball)).toBe(true);
      expect(inside(ball, w)).toBe(true);
      ball.grab(500, 400);
      for (let i = 0; i < 5; i++) ball.step(dt);
      ball.release();
      ball.step(dt);
      expect(finite(ball)).toBe(true);
    }
  });

  it('falls the same way with long and short frames', () => {
    const [a, b] = [new Ball(world(), 400, 300), new Ball(world(), 400, 300)];
    run(a, 0.5, undefined, 1 / 120);
    b.step(0.5);
    expect(b.y).toBeCloseTo(a.y, 3);
  });

  it('lands on a window, rolls off its end and falls to the ground', () => {
    const w = world(p(7, 300, 600, 400));
    const ball = new Ball(w, 600, 400);
    run(ball, 3);
    expect(ball.on?.hwnd).toBe(7);
    expect(ball.y).toBeCloseTo(600 - ball.r);
    ball.kick(600, 0);
    run(ball, 5);
    expect(ball.on).toBeNull();
    expect(ball.x).toBeGreaterThan(700);
    expect(ball.y).toBeCloseTo(GROUND - ball.r);
  });

  it('follows a moving window and catches up smoothly', () => {
    const w = world(p(7, 300, 600, 400));
    const ball = new Ball(w, 500, 500);
    run(ball, 3);
    expect(ball.awake).toBe(false);
    w.setPlatforms([p(7, 340, 570, 400)]);
    ball.step(1 / 60);
    expect(ball).toMatchObject({ x: 540, y: 570 - ball.r, awake: true });
    expect(ball.drawX).toBeGreaterThan(500);
    expect(ball.drawX).toBeLessThan(540);
    // The thread stays on the edge, it does not hang through the window.
    expect(lowest(ball)).toBeLessThanOrEqual(ball.r + 0.1);
    run(ball, 1);
    expect(ball.drawX).toBe(540);
    expect(ball.awake).toBe(false);
  });

  it('falls when the window closes or ends before it', () => {
    for (const next of [[], [p(7, 300, 600, 180)]]) {
      const w = world(p(7, 300, 600, 400));
      const ball = new Ball(w, 500, 500);
      run(ball, 3);
      w.setPlatforms(next);
      run(ball, 4);
      expect(ball.on).toBeNull();
      expect(ball.y).toBeCloseTo(GROUND - ball.r);
    }
  });

  it('keeps touching the ground when the ground or the size changes', () => {
    const w = world();
    const ball = new Ball(w, 500, 900);
    run(ball, 3);
    w.ground = 1000;
    w.size = 200;
    run(ball, 1);
    expect(ball.y).toBe(1000 - 26);
    expect(ball.awake).toBe(false);
  });

  it('is thrown with the speed of the hand, within limits', () => {
    const ball = new Ball(world(), 300, 800);
    ball.grab(300, 800);
    let x = 300;
    run(ball, 0.3, () => ball.drag((x += 8), 700));
    expect(ball.held).toBe(true);
    ball.release();
    expect(ball.held).toBe(false);
    expect(ball.vx).toBeGreaterThan(300);
    expect(ball.vx).toBeLessThan(600);

    ball.grab(300, 800);
    run(ball, 0.05);
    ball.drag(1900, 20);
    run(ball, 0.05);
    ball.release();
    expect(Math.hypot(ball.vx, ball.vy)).toBeLessThanOrEqual(ball.limit + 0.001);
    expect(ball.vy).toBeLessThan(0);
  });

  it('cannot be carried off the screen', () => {
    const w = world();
    const ball = new Ball(w, 300, 800);
    ball.grab(-500, 5000);
    run(ball, 1, () => expect(inside(ball, w)).toBe(true));
  });

  it('drags its loose end over the ground and not through it', () => {
    const ball = new Ball(world(), 600, GROUND);
    run(ball, 2);
    ball.kick(500, 0);
    run(ball, 5);
    expect(lowest(ball)).toBeLessThanOrEqual(ball.r + 0.1);
    expect(Math.min(...points(ball, 0))).toBeLessThan(-ball.r * 1.8);
  });
});

describe('tennis ball', () => {
  it('jumps higher than the ball of yarn and has no loose end', () => {
    const after = (ball: Ball): number => {
      let top = GROUND;
      let landed = false;
      run(ball, 6, () => {
        landed ||= ball.vy < 0;
        if (landed) top = Math.min(top, ball.y);
      });
      expect(ball.awake).toBe(false);
      return top;
    };
    const tennis = createToy('tennis', world(), 400, 500);
    expect(after(tennis)).toBeLessThan(after(createToy('yarn', world(), 400, 500)) - SIZE * 0.5);
    expect(tennis.drawn).toMatchObject({ kind: 'tennis', thread: '', r: 11, y: GROUND - 11 });
  });
});

describe('wind-up mouse', () => {
  it('runs until the spring is empty and stays upright', () => {
    const mouse = createToy('mouse', world(), 1000, GROUND);
    run(mouse, 1);
    expect(mouse.awake).toBe(false);
    mouse.kick(-60, 0);
    const way: number[] = [];
    const keys: number[] = [];
    run(mouse, 5, () => {
      way.push(mouse.x);
      keys.push(mouse.drawn.key!);
      expect(Math.abs(mouse.turn)).toBeLessThan(3);
      expect(Math.abs(mouse.vx)).toBeLessThanOrEqual(SIZE * 1.6);
    });
    expect(mouse.drawn.side).toBe(-1);
    expect(1000 - way.at(-1)!).toBeGreaterThan(SIZE * 4);
    expect(way.every((x, i) => i === 0 || x < way[i - 1]!)).toBe(true);
    expect(keys.every((key, i) => i === 0 || key < keys[i - 1]!)).toBe(true);
    run(mouse, 3);
    expect(mouse).toMatchObject({ awake: false, vx: 0, turn: 0, y: GROUND - mouse.r });
    expect(mouse.drawn.key).toBe(0);
  });

  it('turns around at the edge of the screen', () => {
    const mouse = createToy('mouse', world(), 1850, GROUND);
    run(mouse, 1);
    mouse.kick(200, 0);
    run(mouse, 4);
    expect(mouse.drawn.side).toBe(-1);
    expect(mouse.x).toBeLessThan(1850);
  });

  it('runs on a window to its end and on the ground below', () => {
    const mouse = createToy('mouse', world(p(1, 300, 700, 500)), 500, 600);
    mouse.kick(100, 0);
    run(mouse, 1);
    expect(mouse.on?.hwnd).toBe(1);
    run(mouse, 6);
    expect(mouse.on).toBeNull();
    expect(mouse.y).toBeCloseTo(GROUND - mouse.r);
    expect(mouse.x).toBeGreaterThan(900);
  });

  it('is wound up by hand and looks where the hand goes', () => {
    const mouse = createToy('mouse', world(), 800, GROUND);
    mouse.grab(800, 800);
    let x = 800;
    run(mouse, 0.5, () => mouse.drag((x -= 6), 800));
    expect(mouse.drawn.side).toBe(-1);
    mouse.release();
    const from = mouse.x;
    run(mouse, 9);
    expect(mouse.awake).toBe(false);
    expect(from - mouse.x).toBeGreaterThan(SIZE * 3);
  });

  it('is caught by the animal while it runs or soon after', () => {
    for (let seed = 1; seed < 9; seed++) {
      let s = seed * 77;
      const random = () => (s = (s * 16807) % 2147483647) / 2147483647;
      const pet = new Brain(SIZE, 'roam', random);
      pet.place(1920, GROUND);
      const box = new Toybox(random);
      const play = new Play(pet, () => builds.cat, box, random);
      box.join(play);
      pet.errand = (dt) => play.steer(dt);
      box.throwBall(play, 'mouse');
      // A hit winds it up again.
      let wound = 0;
      let key = 0;
      for (let t = 0; t < 45; t += 1 / 60) {
        box.step(1 / 60);
        pet.tick(1 / 60);
        const now = box.ball!.drawn.key!;
        if (now > key + 1) wound++;
        key = now;
      }
      expect(wound, `seed ${seed}`).toBeGreaterThan(4);
    }
  });

  it('survives any time step', () => {
    for (const dt of [0, -1, 0.0001, 0.5, 30, Number.NaN]) {
      const w = world(p(1, 300, 700, 500));
      const mouse = createToy('mouse', w, 700, 600);
      mouse.kick(900, -900);
      for (let i = 0; i < 50; i++) mouse.step(dt);
      expect([mouse.x, mouse.y, mouse.vx, mouse.vy, mouse.turn].every(Number.isFinite)).toBe(true);
      expect(inside(mouse, w)).toBe(true);
    }
  });
});

describe('treat', () => {
  it('is known for every animal', () => {
    for (const id of SKIN_IDS) expect(treatFor(skinDef(id).species)).toBeTruthy();
    expect(treatFor('rabbit')).toBe('carrot');
  });

  it('falls onto a window, bounces a little and lies flat', () => {
    const treat = new Treat(world(p(3, 300, 700, 400)), 'bone', 500, 300);
    let bounced = false;
    run(treat, 3, () => (bounced ||= treat.vy < 0));
    expect(bounced).toBe(true);
    expect(treat).toMatchObject({ awake: false, y: 700 - treat.r, x: 500 });
    expect(treat.on?.hwnd).toBe(3);
    expect(treat.turn).toBeCloseTo(0, 1);
  });

  it('falls on when the window closes', () => {
    const w = world(p(3, 300, 700, 400));
    const treat = new Treat(w, 'fish', 500, 300);
    run(treat, 3);
    w.setPlatforms([]);
    run(treat, 3);
    expect(treat.y).toBe(GROUND - treat.r);
  });

  it('gets smaller from the side of the animal until nothing is left', () => {
    const treat = new Treat(world(), 'carrot', 500, 1000);
    treat.bite(460);
    treat.bite(540);
    expect(treat).toMatchObject({ side: -1, eaten: 0.5 });
    for (let i = 0; i < 5; i++) treat.bite(460);
    expect(treat.eaten).toBe(1);
  });

  it('is drawn smaller bite by bite', () => {
    expect([0, 0.01, 0.2, 0.21, 0.99, 1].map(bitesOf)).toEqual([0, 1, 1, 2, 5, 5]);
    for (const art of Object.values(TREAT_ART)) {
      const ends = [0, 1, 2, 3, 4, 5].map((n) => bittenAt(art, n, 1));
      expect(ends[0]).toBe(art.ends[1]);
      expect(ends).toEqual(ends.toSorted((a, b) => b - a));
      expect(ends[5]).toBeGreaterThan(art.ends[0]);
    }
  });
});
