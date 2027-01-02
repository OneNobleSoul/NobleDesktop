// The toys of one window. All animals in it share the ball and take turns, a treat belongs to one of them.
// Knows no DOM and no clock.
import type { CompanionToy } from '../../types';
import { World } from '../brain/world';
import type { Ball } from './ball';
import { createToy } from './create';
import type { Play } from './play';
import { Treat, type TreatKind } from './treat';

/** Seconds of fun in a ball that was thrown. Every hit takes some of it. */
const FUN = 45;
const HIT_COSTS = 2;
/** Seconds a forgotten ball stays. */
const FORGOTTEN = 25;
const MOST_TREATS = 5;
/** Seconds without a hit until the turn is given away. */
const TURN = 6;

class Meal extends Treat {
  constructor(readonly owner: Play, world: World, kind: TreatKind, x: number, y: number) {
    super(world, kind, x, y);
  }
}

export class Toybox {
  /** Not the one of an animal, because toys stay when that one leaves. */
  readonly world = new World(1);
  ball: Ball | null = null;
  treats: readonly Meal[] = [];
  /** Counts the steps. A player that was not steered in the last one has no time for the ball. */
  steps = 0;

  private players: readonly Play[] = [];
  private fun = 0;
  private idle = 0;
  private turn: Play | null = null;
  /** Seconds since the last hit or since somebody else got the turn. */
  private waited = 0;

  constructor(private readonly random: () => number = Math.random) {}

  /** True while something moves that has to be drawn. */
  get moving(): boolean {
    return (this.ball?.awake ?? false) || this.treats.some((t) => t.awake);
  }
  /** The ball, as long as it is fun. */
  get fresh(): Ball | null {
    return this.fun > 0 ? this.ball : null;
  }

  /** An animal comes to play. The toys fit the one at the front. The returned function takes it away again, with its treats. */
  join(play: Play, atFront = false): () => void {
    this.players = atFront ? [play, ...this.players] : [...this.players, play];
    return () => {
      this.players = this.players.filter((p) => p !== play);
      this.treats = this.treats.filter((t) => t.owner !== play);
      if (this.turn === play) this.turn = null;
    };
  }

  /** Throws a ball onto the screen, or the one that lies there once more. */
  throwBall(by: Play, toy: CompanionToy = 'yarn'): void {
    const { x, y, size, world } = by.pet;
    this.fit();
    if (this.ball?.kind !== toy) this.ball = createToy(toy, this.world, x, y - size * 1.1);
    this.ball.kick((x < world.width / 2 ? 1 : -1) * size * (5 + this.random() * 4), -size * (6 + this.random() * 4));
    this.excite();
  }

  /** The user has thrown the ball. */
  excite(): void {
    this.fun = FUN;
    this.idle = 0;
    this.turn = null;
  }

  drop(kind: TreatKind, owner: Play): void {
    if (this.treats.filter((t) => t.owner === owner).length >= MOST_TREATS) return;
    const { size, world, x, y } = owner.pet;
    this.fit();
    const away = (this.random() < 0.5 ? -1 : 1) * size * (0.9 + this.random() * 1.6);
    const at = x + away < size || x + away > world.width - size ? x - away : x + away;
    this.treats = [...this.treats, new Meal(owner, this.world, kind, at, Math.max(size * 0.2, y - size * 2.2))];
  }

  remove(treat: Treat): void {
    this.treats = this.treats.filter((t) => t !== treat);
  }

  /** Takes the ball off the screen. */
  putAway(): void {
    this.ball = null;
    this.fun = 0;
  }

  clear(): void {
    this.putAway();
    this.treats = [];
  }

  /** Moves the toys. Also while the animals have no time for them. */
  step(dt: number): void {
    this.steps++;
    if (!this.ball && !this.treats.length) return;
    this.fit();
    for (const treat of this.treats) treat.step(dt);
    const { ball } = this;
    if (!ball) return;
    ball.step(dt);
    this.fun = Math.max(0, this.fun - dt);
    this.waited += dt;
    this.idle = ball.held || this.fun > 0 ? 0 : this.idle + dt;
    if (this.idle > FORGOTTEN) this.ball = null;
  }

  /** True for the animal that goes after the ball. */
  isTurnOf(play: Play): boolean {
    if (!this.ball) return false;
    if (!this.turn?.ready || this.waited > TURN) {
      const { x, y } = this.ball;
      const far = ({ pet }: Play) => Math.hypot(pet.x - x, pet.y - y) + (pet.pose === 'sleep' ? 1e6 : 0);
      this.turn = this.players.filter((p) => p.ready).reduce((best, p) => (far(p) < far(best) ? p : best), play);
      this.waited = 0;
    }
    return this.turn === play;
  }

  /** Another animal that would play the ball back. */
  partner(of: Play): Play | undefined {
    return this.players.find((p) => p !== of && p.ready && p.pet.pose !== 'sleep');
  }

  /** `by` has hit the ball, and now it is the turn of somebody else. */
  hit(by: Play): void {
    this.fun = Math.max(0, this.fun - HIT_COSTS);
    this.waited = 0;
    this.turn = this.partner(by) ?? by;
  }

  /** The screen as the animals know it. Toys only lie where all of them can go. */
  private fit(): void {
    const [first, ...others] = this.players;
    if (!first) return;
    const { size, width, ground, platforms } = first.pet.world;
    Object.assign(this.world, { size, width, ground });
    this.world.platforms = others.length ? platforms.filter((p) => others.every((o) => o.pet.world.platforms.includes(p))) : platforms;
  }
}
