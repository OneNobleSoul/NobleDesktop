// What two animals do together: chase each other, lie down side by side, and not stand inside each other.
// Steers the brains of both, knows no DOM and no clock.
import type { Brain } from '../brain';
import type { Mover } from './mover';

/** Seconds of spare time between two chases, at least and at most. */
const PAUSE = [70, 200] as const;
const LONGEST = 12;
const CATCHES = 3;
/** Distances as a share of the mean size. */
const CATCH = 0.7;
/** Two that lie next to each other. */
const SIDE_BY_SIDE = 0.85;
const CROWDED = 0.45;
/** A chase needs so much room. */
const ROOM = 6;

interface Chase {
  runner: Brain;
  left: number;
  catches: number;
  /** Seconds the catcher still waits, so the other one gets away first. */
  start: number;
  /** Seconds until the runner stops and looks back. */
  brave: number;
  /** So close it lets the other one come then, as a share of the mean size. */
  dares: number;
  /** Seconds it has been standing at the wall. */
  cornered: number;
}

const both = (a: Mover): boolean => a.act === 'rest' || a.act === 'go';

export class Company {
  private chase: Chase | null = null;
  private pause: number;
  private crowded = 0;
  /** Who had time for the other one since the last tick. */
  private readonly free = new Set<Brain>();

  /** `b` is the one that makes room. */
  constructor(private readonly a: Brain, private readonly b: Brain, private readonly random: () => number = Math.random) {
    this.pause = this.between(20, PAUSE[1]);
    a.bedside = () => this.bedside(a);
    b.bedside = () => this.bedside(b);
    a.beside = (x) => this.beside(a, x);
    b.beside = (x) => this.beside(b, x);
  }

  /** One of them goes away. */
  end(): void {
    this.stop();
    for (const one of [this.a, this.b]) {
      one.bedside = () => null;
      one.beside = (x) => x;
      one.cosy = false;
    }
  }

  get chasing(): boolean {
    return this.chase !== null;
  }
  private get size(): number {
    return (this.a.size + this.b.size) / 2;
  }
  private get gap(): number {
    return Math.abs(this.a.x - this.b.x);
  }
  /** Both are on the ground, or on the same piece of the same window. */
  private get level(): boolean {
    const [a, b] = [this.a.on, this.b.on];
    return a?.hwnd === b?.hwnd && a?.x === b?.x;
  }
  private between(min: number, max: number): number {
    return min + this.random() * (max - min);
  }
  private other(me: Brain): Brain {
    return me === this.a ? this.b : this.a;
  }

  /** To be called before the animals decide what to do. */
  tick(dt: number): void {
    const { a, b, chase } = this;
    const level = this.level;
    a.cosy = level && b.inBed;
    b.cosy = level && a.inBed;
    const play = a.available && b.available && this.free.size === 2;
    this.free.clear();
    if (chase) {
      chase.left -= dt;
      chase.start -= dt;
      const flies = !both(a) || !both(b);
      if (!play || !level && !flies || chase.left <= 0 && !flies) this.stop();
      return;
    }
    if (play) this.pause -= dt;
    if (this.pause <= 0 && play && level && both(a) && both(b) && !a.inBed && !b.inBed && a.world.right(a.on) - a.world.left(a.on) > this.size * ROOM) this.start();
    else this.makeRoom(dt, level);
  }

  /** Starts a chase right now. */
  start(): void {
    this.chase = { runner: this.random() < 0.5 ? this.a : this.b, left: LONGEST, catches: 0, start: 0, brave: 0, dares: 0, cornered: 0 };
    this.change(this.chase, this.chase.runner);
    // It lets the other one come closer first.
    this.chase.brave = 0;
  }

  /** Puts them side by side at once when they are in the same place, while nobody can walk. */
  spread(): void {
    const { a, b, size } = this;
    if (!this.level || this.gap >= size * CROWDED) return;
    const way = size * SIDE_BY_SIDE;
    b.x = [a.x + way, a.x - way].map((x) => b.world.clamp(x, b.on)).reduce((best, x) => (Math.abs(x - a.x) > Math.abs(best - a.x) + 1 ? x : best));
  }

  private stop(): void {
    if (!this.chase) return;
    this.chase = null;
    this.pause = this.between(...PAUSE);
    for (const one of [this.a, this.b]) {
      if (one.act !== 'go') continue;
      one.rest('sit', this.between(1.5, 4));
      one.face(this.other(one).x);
    }
  }

  private change(chase: Chase, runner: Brain): void {
    Object.assign(chase, { runner, start: this.between(0.4, 0.8), cornered: 0 });
    this.takeHeart(chase);
  }
  private takeHeart(chase: Chase): void {
    chase.brave = this.between(0.8, 2);
    chase.dares = this.between(0.75, 1.5);
  }

  /** Lets `me` take part. Returns false when there is nothing to do with the other one. */
  steer(me: Brain, dt: number): boolean {
    this.free.add(me);
    const { chase } = this;
    if (!chase) return false;
    // In the air and on the sprung paws nothing can be changed.
    if (!both(me)) return true;
    if (me === chase.runner) this.flee(chase, me, dt);
    else this.hunt(chase, me);
    return true;
  }

  private hunt(chase: Chase, me: Brain): void {
    const { runner } = chase;
    if (chase.start > 0) return this.look(me, runner);
    if (this.gap < this.size * CATCH && both(runner)) {
      chase.catches++;
      me.hop(me.size * 0.5);
      runner.hop(runner.size * 0.4);
      if (chase.catches >= CATCHES) chase.left = 0;
      else this.change(chase, me);
      return;
    }
    me.goTo(runner.x, true);
  }

  private flee(chase: Chase, me: Brain, dt: number): void {
    const { size, gap } = this;
    const hunter = this.other(me);
    const { world, on } = me;
    const away = Math.sign(me.x - hunter.x) || (me.facing === 'right' ? 1 : -1);
    const wall = away > 0 ? world.right(on) : world.left(on);
    if (Math.abs(wall - me.x) < me.size * 0.3) {
      chase.cornered += dt;
      this.look(me, hunter);
      // There is only one way out: over the other one.
      if (chase.cornered > 0.5 && gap < size * 2.2 && gap > size * CATCH && both(hunter)) {
        chase.cornered = 0;
        me.hop(me.size * 0.5 + hunter.size * 0.7, hunter.x - away * size * 1.8);
      }
      return;
    }
    chase.cornered = 0;
    chase.brave -= dt;
    if (chase.brave <= 0 && gap > size * (me.act === 'go' ? chase.dares + 0.4 : chase.dares)) return this.look(me, hunter);
    if (chase.brave <= 0 && me.act === 'rest') this.takeHeart(chase);
    me.goTo(wall, true);
  }

  private look(me: Brain, at: Brain): void {
    if (me.act === 'go' || me.pose !== 'alert') me.rest('alert', 0.5);
    me.left = 0.5;
    me.face(at.x);
  }

  /** A place next to the other one, on the near side if there is room. */
  private next(me: Brain): number | null {
    const mate = this.other(me);
    const away = this.size * SIDE_BY_SIDE * (me.x < mate.x ? -1 : 1);
    const places = [mate.x + away, mate.x - away];
    return places.find((x) => Math.abs(me.world.clamp(x, me.on) - x) < 1) ?? null;
  }
  private bedside(me: Brain): number | null {
    return this.other(me).inBed && this.level ? this.next(me) : null;
  }
  /** Nobody gets one that sleeps out of its place. Otherwise `b` makes room. */
  private beside(me: Brain, x: number): number {
    const mate = this.other(me);
    if (!(mate.inBed || me === this.b) || !this.level || Math.abs(mate.x - x) >= this.size * SIDE_BY_SIDE) return x;
    return this.next(me) ?? x;
  }

  /** Two that rest on the same spot look like one animal with eight legs. */
  private makeRoom(dt: number, level: boolean): void {
    const { a, b, size } = this;
    const rest = a.act === 'rest' && b.act === 'rest';
    this.crowded = level && rest && this.gap < size * CROWDED ? this.crowded + dt : 0;
    if (this.crowded < 1.5) return;
    if (b.still) return this.spread();
    const goes = [b, a].find((one) => one.canStroll);
    if (!goes) return;
    this.crowded = 0;
    const mate = this.other(goes);
    const { world, on } = goes;
    const way = Math.sign(goes.x - mate.x) || 1;
    const room = (to: number) => Math.abs(world.clamp(to, on) - mate.x);
    const [near, far] = [mate.x + way * size, mate.x - way * size];
    // On a narrow window there is no room for two.
    if (Math.max(room(near), room(far)) >= size * CROWDED) goes.goTo(room(near) >= room(far) * 0.9 ? near : far, false);
  }
}
