// What the ball and the treats share: falling, landing, walls and riding on windows.
// No DOM and no chance in here. `x` and `y` are the centre, in px.
import type { Platform } from '../../types';
import type { World } from '../brain/world';

/** Longest step of the physics. Longer frames are split. */
const STEP = 1 / 120;
/** A longer pause is not caught up. */
const LONGEST = 1;
/** Seconds without any movement before a toy falls asleep. */
const CALM = 0.5;

export const clamp = (n: number, min: number, max: number): number => Math.max(min, Math.min(Math.max(min, max), n));

export abstract class Toy {
  vx = 0;
  vy = 0;
  /** Degrees, clockwise. */
  turn = 0;
  /** The window edge it lies on, null on the ground and in the air. */
  on: Platform | null = null;
  air = true;
  /** False while it lies still. `step` wakes it when the window below moves or closes. */
  awake = true;
  /** Degrees per second. */
  protected spin = 0;
  private calm = 0;
  private lagX = 0;
  private lagY = 0;

  constructor(protected readonly world: World, public x: number, public y: number) {
    this.confine();
  }

  /** Distance from the centre to the surface it lies on. */
  abstract get r(): number;
  /** Part of the speed that is left after a bounce. */
  protected abstract readonly bounce: number;
  /** One step on a surface. */
  protected abstract lie(dt: number): void;

  /** Position to draw at. After a window moved, the toy catches up as smoothly as the animal. */
  get drawX(): number {
    return this.x + this.lagX;
  }
  get drawY(): number {
    return this.y + this.lagY;
  }
  /** The same pull as on the animal, see mover.ts. */
  protected get gravity(): number {
    return Math.max(1900, this.world.size * 24);
  }

  step(dt: number): void {
    if (!(dt > 0)) return;
    this.ride();
    const time = Math.min(dt, LONGEST);
    const steps = Math.ceil(time / STEP);
    for (let i = 0; i < steps && this.awake; i++) this.advance(time / steps);
  }

  protected advance(dt: number): void {
    const ease = Math.exp(-20 * dt);
    this.lagX *= ease;
    this.lagY *= ease;
    if (this.air) this.fly(dt);
    else this.lie(dt);
    this.confine();
    if (this.on) this.edge(this.on);
    this.calm = this.air || this.vx !== 0 ? 0 : this.calm + dt;
    if (this.calm > CALM) {
      this.awake = false;
      this.lagX = this.lagY = this.spin = 0;
    }
  }

  protected wake(): void {
    this.awake = true;
    this.calm = 0;
  }

  /** Loses the surface below. */
  protected fall(): void {
    this.on = null;
    this.air = true;
    this.wake();
  }

  /** Falls when the centre is past the end, a little outwards, so it does not scrape along the window. */
  private edge(on: Platform): void {
    const side = this.x < on.x ? -1 : this.x > on.x + on.w ? 1 : 0;
    if (!side) return;
    this.vx = side * Math.max(this.r * 5, side * this.vx);
    this.fall();
  }

  /** The window below may have moved or closed, and the ground or the size may have changed. */
  private ride(): void {
    if (this.air) return;
    let dx = 0;
    if (this.on && !this.world.platforms.includes(this.on)) {
      const next = this.world.follow(this.on, this.x);
      if (!next) return this.fall();
      this.on = next.on;
      dx = next.dx;
    }
    const dy = this.world.top(this.on) - this.r - this.y;
    if (Math.abs(dx) + Math.abs(dy) > 0.01) this.carry(dx, dy);
    if (this.on) this.edge(this.on);
  }

  /** Moves along with the window. What is drawn catches up. */
  protected carry(dx: number, dy: number): void {
    this.x += dx;
    this.y += dy;
    this.lagX -= dx;
    this.lagY -= dy;
    this.wake();
  }

  private confine(): void {
    const { r, world } = this;
    const x = clamp(this.x, r, world.width - r);
    if (x !== this.x) this.hitWall();
    this.x = x;
    this.y = clamp(this.y, r, world.ground - r);
  }

  private hitWall(): void {
    const inwards = this.x < this.r ? 1 : -1;
    this.vx = inwards * Math.abs(this.vx) * 0.6;
    this.spin *= -0.6;
  }

  private fly(dt: number): void {
    const from = this.y + this.r;
    this.vy = Math.min(this.vy + this.gravity * dt, this.world.size * 26);
    this.x += this.vx * dt;
    this.y += this.vy * dt;
    this.turn += this.spin * dt;
    if (this.y < this.r) this.vy = Math.abs(this.vy) * 0.4;
    if (this.vy <= 0) return;
    const on = this.world.landing(this.x, from, this.y + this.r);
    if (on === undefined) return;
    this.y = this.world.top(on) - this.r;
    const up = this.vy * this.bounce;
    this.touch();
    // Bounces that last less than a tenth of a second only look like trembling.
    if (up > this.gravity * 0.05) {
      this.vy = -up;
      return;
    }
    this.vy = 0;
    this.on = on;
    this.air = false;
  }

  /** Hits a surface. */
  protected touch(): void {
    this.vx *= 0.86;
  }
}
