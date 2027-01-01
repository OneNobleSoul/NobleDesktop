// How the animal plays: runs after the ball and hits it, eats what falls from the sky. Steers a body
// that it gets, knows no DOM and no clock.
import type { Mover } from '../brain/mover';
import type { Build } from '../rig/builds';
import { mouthAt, PAW_REACH } from '../rig/poses';
import { Ball } from './ball';
import type { Toy } from './toy';
import { Treat, type TreatKind } from './treat';

/** Seconds of fun in a ball that was thrown. Every hit takes some of it. */
const FUN = 45;
const HIT_COSTS = 2;
/** Seconds a forgotten ball stays. */
const FORGOTTEN = 25;
const MOST_TREATS = 5;
const MEAL = 2.6;
/** How far the food is in the mouth, in rig units. */
const IN_MOUTH = 5;
/** From the lifted paw to the hit, and from there to the next idea. */
const SWING = 0.34;
const AFTER = 0.5;
/** The drawing is this many units high. */
const UNITS = 200;

export class Play {
  ball: Ball | null = null;
  treats: readonly Treat[] = [];
  /** It has eaten something. */
  onfed: () => void = () => {};

  private fun = 0;
  private idle = 0;
  private swing = 0;
  private struck = false;

  constructor(private readonly pet: Mover, private readonly build: () => Build, private readonly random: () => number = Math.random) {}

  /** True while something moves that has to be drawn. */
  get moving(): boolean {
    return (this.ball?.awake ?? false) || this.treats.some((t) => t.awake);
  }

  /** Throws a ball onto the screen, or the one that lies there once more. */
  throwBall(): void {
    const { size, world } = this.pet;
    const toRight = this.pet.x < world.width / 2;
    this.ball ??= new Ball(world, this.pet.x, this.pet.y - size * 1.1);
    this.ball.kick((toRight ? 1 : -1) * size * (5 + this.random() * 4), -size * (6 + this.random() * 4));
    this.excite();
  }

  /** The user has thrown the ball. */
  excite(): void {
    this.fun = FUN;
    this.idle = 0;
  }

  drop(kind: TreatKind): void {
    if (this.treats.length >= MOST_TREATS) return;
    const { size, world, x, y } = this.pet;
    const away = (this.random() < 0.5 ? -1 : 1) * size * (0.9 + this.random() * 1.6);
    const at = x + away < size || x + away > world.width - size ? x - away : x + away;
    this.treats = [...this.treats, new Treat(world, kind, at, Math.max(size * 0.2, y - size * 2.2))];
  }

  /** Takes the ball off the screen. */
  putAway(): void {
    this.ball = null;
    this.fun = 0;
    this.swing = 0;
  }

  clear(): void {
    this.putAway();
    this.treats = [];
  }

  /** Moves the toys. Also while the animal has no time for them. */
  step(dt: number): void {
    for (const treat of this.treats) treat.step(dt);
    const { ball } = this;
    if (!ball) return;
    ball.step(dt);
    this.fun = Math.max(0, this.fun - dt);
    this.idle = ball.held || this.fun > 0 ? 0 : this.idle + dt;
    if (this.idle > FORGOTTEN) this.ball = null;
  }

  /** Lets the animal do something with the toys. Returns false when there is nothing to do. */
  steer(dt: number): boolean {
    const treat = this.nearest();
    if (!treat && !(this.ball && this.fun > 0)) return this.end();
    const { act, pose } = this.pet;
    if (act !== 'rest' && act !== 'go') return true;
    if (pose === 'sleep') this.pet.rest('stretch', 1.2);
    if (pose === 'sleep' || pose === 'stretch') return true;
    if (treat) this.eat(treat, dt);
    else if (this.ball) this.hunt(this.ball, dt);
    return true;
  }

  private end(): false {
    if (this.pet.act === 'rest' && (this.pet.pose === 'bat' || this.pet.pose === 'eat')) this.pet.rest('sit', 1);
    return false;
  }

  private nearest(): Treat | undefined {
    const far = (t: Treat) => Math.abs(t.x - this.pet.x) + Math.abs(t.y - this.pet.y);
    return this.treats.reduce<Treat | undefined>((best, t) => (!best || t.eaten > best.eaten || (t.eaten === best.eaten && far(t) < far(best)) ? t : best), undefined);
  }

  private eat(treat: Treat, dt: number): void {
    const { pet } = this;
    const reach = ((mouthAt(this.build()).x - IN_MOUTH) / UNITS + treat.toEdge(pet.x)) * pet.size;
    if (!this.reach(treat, reach, 0.12)) return;
    if (pet.pose !== 'eat') pet.rest('eat', 1);
    pet.left = 1;
    treat.pull(pet.x + (pet.facing === 'right' ? reach : -reach), dt);
    treat.bite(pet.x, dt / MEAL);
    if (treat.eaten < 1) return;
    this.treats = this.treats.filter((t) => t !== treat);
    pet.rest('happy', 1.6);
    this.onfed();
  }

  private hunt(ball: Ball, dt: number): void {
    const { pet } = this;
    const { size } = pet;
    if (ball.held) {
      this.swing = 0;
      if (pet.act === 'go' || pet.pose !== 'alert') pet.rest('alert', 0.5);
      pet.left = 0.5;
      pet.face(ball.x);
      return;
    }
    if (this.swing <= 0) {
      if (!this.reach(ball, (PAW_REACH.x / UNITS) * size, 0.22)) return;
      this.swing = SWING + AFTER;
      this.struck = false;
      pet.rest('bat', 1);
    }
    this.swing -= dt;
    pet.left = 0.5;
    if (this.struck || this.swing > AFTER) return;
    this.struck = true;
    if (Math.abs(ball.x - pet.x) > size * 0.7 || Math.abs(ball.y - pet.y) > size) return;
    this.fun = Math.max(0, this.fun - HIT_COSTS);
    // Away from the animal, unless the wall is there.
    const ahead = pet.facing === 'right' ? 1 : -1;
    const room = ahead > 0 ? pet.world.width - ball.x : ball.x;
    const hard = this.random() < 0.3;
    ball.kick((room < size ? -ahead : ahead) * size * (3 + this.random() * (hard ? 9 : 4)), -size * (hard ? 5 + this.random() * 5 : this.random() * 3));
  }

  /** Runs to a toy until it lies `distance` in front of the animal. True when it is there. */
  private reach(toy: Toy, distance: number, slack: number): boolean {
    const { pet } = this;
    const { size, world } = pet;
    const dx = toy.x - pet.x;
    // In the air it only follows with the eyes and runs below.
    // A window that is partly covered has several pieces.
    const beside = pet.on !== null && (toy.x < pet.on.x || toy.x > pet.on.x + pet.on.w);
    if (!toy.air && (toy.on?.hwnd !== pet.on?.hwnd || beside)) {
      pet.leap(toy.on, toy.x - Math.sign(dx || 1) * distance, true);
      return false;
    }
    const here = world.clamp(toy.x - distance, pet.on);
    const there = world.clamp(toy.x + distance, pet.on);
    // Stands on the nearer side, but where it has the room for it.
    const left = Math.abs(toy.x - here - distance) < 1;
    const right = Math.abs(there - toy.x - distance) < 1;
    const goal = left && (!right || Math.abs(here - pet.x) <= Math.abs(there - pet.x)) ? here : there;
    const gap = Math.abs(goal - pet.x);
    if (gap > size * slack) {
      if (pet.act === 'go' || gap > size * slack * 1.5) pet.goTo(goal, gap > size * 1.2 || (pet.pose === 'run' && gap > size * 0.5));
      if (pet.act === 'go') return false;
    }
    if (toy.air) {
      if (pet.act === 'go' || pet.pose !== 'alert') pet.rest('alert', 0.5);
      pet.left = 0.5;
      pet.face(toy.x);
      return false;
    }
    if (pet.act === 'go') pet.rest('alert', 0.3);
    pet.facing = toy.x < pet.x ? 'left' : 'right';
    return true;
  }
}
