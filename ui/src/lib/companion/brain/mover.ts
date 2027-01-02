// The body on the screen: walking, jumping, falling, riding on windows and being carried.
// Decides nothing by itself. Positions are the paws, in px.
import type { Platform } from '../../types';
import type { BodyMotion } from '../rig/body-motion';
import type { Pose } from '../skins';
import { arc, World } from './world';

export type Act = 'rest' | 'go' | 'crouch' | 'air' | 'held';
/** An edge of the screen. */
export type Side = 'left' | 'right';

/** Where the hand holds the neck, as part of the height above the paws. */
const GRIP = 0.54;
const CROUCH = 0.26;
const clamp = (n: number, min: number, max: number): number => Math.max(min, Math.min(max, n));

export class Mover {
  x = 0;
  y = 0;
  act: Act = 'rest';
  pose: Pose = 'sit';
  facing: Side = 'left';
  /** The window edge under the paws, null on the ground. */
  on: Platform | null = null;
  readonly world: World;
  readonly body: BodyMotion = { walked: 0, tilt: 0, squash: 0, nod: false };
  /** Seconds the current rest still lasts. */
  left = 1;
  /** Called when a rest is over or a target is reached. */
  protected idle: () => void = () => {};

  private lagX = 0;
  private lagY = 0;
  private vx = 0;
  private vy = 0;
  private toX = 0;
  private fast = false;
  private speed = 0;
  private flight = 0;
  private dropped = false;
  private jump: { hwnd: number | null; x: number } | null = null;
  /** Where a jump has to end. Otherwise it would land on the edge it has just left. */
  private aim: { hwnd: number | null } | undefined;
  private handX = 0;
  private handY = 0;
  private swing = 0;

  constructor(size: number) {
    this.world = new World(size);
  }

  get size(): number {
    return this.world.size;
  }
  /** Position to draw at. After a window moved, the animal catches up smoothly. */
  get drawX(): number {
    return this.x + this.lagX;
  }
  get drawY(): number {
    return this.y + this.lagY;
  }
  /** True while every frame counts. */
  get moving(): boolean {
    return this.act !== 'rest' || Math.abs(this.lagX) + Math.abs(this.lagY) > 0.4 || this.body.squash > 0.004;
  }
  /** It walks to a place from where it jumps. */
  protected get leaps(): boolean {
    return this.jump !== null && this.act === 'go';
  }
  private get gravity(): number {
    return Math.max(1900, this.size * 24);
  }

  setSize(size: number): void {
    this.world.size = size;
    if (this.act === 'rest' || this.act === 'go') this.x = this.world.clamp(this.x, this.on);
  }

  setWorld(width: number, ground: number): void {
    this.world.width = width;
    this.world.ground = ground;
    if (!this.on && this.act !== 'air' && this.act !== 'held') {
      this.x = this.world.clamp(this.x, null);
      this.y = ground;
    }
  }

  /** New window edges. Returns true when the animal was carried along. */
  setPlatforms(list: readonly Platform[]): boolean {
    this.world.setPlatforms(list);
    if (!this.on || this.act === 'air' || this.act === 'held') return false;
    const next = this.world.follow(this.on, this.x);
    if (!next) {
      this.drop();
      return false;
    }
    this.on = next.on;
    this.x += next.dx;
    this.toX += next.dx;
    this.y = next.on.y;
    this.lagX -= next.dx;
    this.lagY -= next.dy;
    return Math.abs(next.dx) + Math.abs(next.dy) > 2;
  }

  rest(pose: Pose, seconds: number): void {
    this.act = 'rest';
    this.pose = pose;
    this.left = seconds;
    this.jump = null;
  }

  face(x: number): void {
    if (Math.abs(x - this.x) > this.size * 0.2) this.facing = x < this.x ? 'left' : 'right';
  }

  goTo(x: number, fast: boolean): void {
    if (this.act !== 'go') this.speed = 0;
    this.jump = null;
    this.toX = this.world.clamp(x, this.on);
    this.fast = fast;
    this.act = 'go';
    this.pose = fast ? 'run' : 'walk';
    this.face(this.toX);
  }

  /** Far enough off the screen that nothing of the animal is left to see. */
  protected outside(side: Side): number {
    return side === 'left' ? -this.size * 0.6 : this.world.width + this.size * 0.6;
  }

  /** Keeps walking where the screen ends. */
  protected walkOut(side: Side, fast: boolean): void {
    this.goTo(this.x, fast);
    this.toX = this.outside(side);
    this.face(this.toX);
  }

  /** Jumps to another edge. Walks closer first when it is far away. */
  leap(on: Platform | null, x: number, fast = false): void {
    const target = this.world.clamp(x, on);
    const reach = this.size * 3.4;
    const start = this.world.clamp(target - Math.sign(target - this.x) * reach * 0.7, this.on);
    const near = Math.abs(target - this.x) <= reach || Math.abs(start - this.x) <= this.size * 0.3;
    if (!near) this.goTo(start, fast);
    this.jump = { hwnd: on?.hwnd ?? null, x: target };
    if (near) this.crouch();
  }

  /** Jumps up on the spot or towards `x`. */
  hop(height: number, x = this.x): void {
    if (this.act === 'air' || this.act === 'held') return;
    this.jump = null;
    this.takeOff(this.world.clamp(x, this.on), this.y, height);
  }

  /** Lets go of the edge. */
  drop(vx = 0, vy = 0): void {
    this.act = 'air';
    this.pose = 'fall';
    this.dropped = true;
    this.aim = undefined;
    this.on = null;
    this.flight = 0;
    this.vx = vx;
    this.vy = vy;
  }

  grab(x: number, y: number): void {
    this.act = 'held';
    this.pose = 'hang';
    this.on = null;
    this.vx = this.vy = this.swing = 0;
    this.drag(x, y);
  }
  drag(x: number, y: number): void {
    this.handX = x;
    this.handY = y + this.size * GRIP;
  }
  /** Speed it gets when the hand lets go now. */
  get swung(): { vx: number; vy: number } {
    return { vx: clamp(this.vx * 0.7, -900, 900), vy: clamp(this.vy * 0.6, -1100, 500) };
  }
  release(): void {
    if (this.act === 'held') this.drop(this.swung.vx, this.swung.vy);
  }

  step(dt: number): void {
    const ease = Math.exp(-20 * dt);
    this.lagX *= ease;
    this.lagY *= ease;
    const flat = this.act === 'crouch' ? 0.2 : 0;
    this.body.squash += (flat - this.body.squash) * (1 - Math.exp(-13 * dt));
    if (this.act !== 'air' && this.act !== 'held') this.body.tilt *= Math.exp(-14 * dt);

    if (this.act === 'rest') {
      this.left -= dt;
      if (this.left <= 0) this.idle();
    } else if (this.act === 'go') this.walk(dt);
    else if (this.act === 'air') this.fly(dt);
    else if (this.act === 'held') this.carry(dt);
    else {
      this.left -= dt;
      if (this.left <= 0) this.launch();
    }
  }

  private walk(dt: number): void {
    const top = this.size * (this.fast ? 2.5 : 0.52);
    this.speed += (top - this.speed) * (1 - Math.exp(-7 * dt));
    const gap = this.toX - this.x;
    const step = Math.min(Math.abs(gap), this.speed * dt);
    this.x += Math.sign(gap) * step;
    this.body.walked += step;
    if (Math.abs(this.toX - this.x) > 0.5) return;
    if (this.jump) this.crouch();
    else this.idle();
  }

  private crouch(): void {
    if (this.jump) this.face(this.jump.x);
    this.act = 'crouch';
    this.pose = 'walk';
    this.left = CROUCH;
  }

  /** The window may have moved or closed since the decision, so look again. */
  private launch(): void {
    const goal = this.jump;
    this.jump = null;
    const on = goal?.hwnd != null ? this.world.platforms.find((p) => p.hwnd === goal.hwnd && goal.x >= p.x && goal.x <= p.x + p.w) : null;
    if (!goal || on === undefined) return this.rest('sit', 1.5);
    this.takeOff(goal.x, this.world.top(on), this.size * 0.45, goal);
  }

  private takeOff(x: number, y: number, hop: number, aim?: { hwnd: number | null }): void {
    const a = arc(this.x, this.y, x, y, hop, this.gravity);
    this.vx = a.vx;
    this.vy = a.vy;
    this.act = 'air';
    this.pose = 'jump';
    this.dropped = false;
    this.aim = aim;
    this.flight = 0;
    this.on = null;
    if (Math.abs(a.vx) > 20) this.facing = a.vx < 0 ? 'left' : 'right';
  }

  private fly(dt: number): void {
    const from = this.y;
    this.vy = Math.min(this.vy + this.gravity * dt, this.size * 26);
    this.y += this.vy * dt;
    this.x = clamp(this.x + this.vx * dt, this.world.margin, this.world.width - this.world.margin);
    this.flight += this.vy > 0 ? dt : 0;
    // A long way down turns the elegant jump into a fall.
    if (this.flight > 0.42) this.pose = 'fall';
    const nose = this.dropped ? 0 : clamp((this.vy / (this.size * 9)) * 30, -10, 34);
    this.body.tilt += (nose - this.body.tilt) * (1 - Math.exp(-10 * dt));
    if (this.vy <= 0) return;
    const on = this.world.landing(this.x, from, this.y, this.aim);
    if (on === undefined) return;
    this.on = on;
    this.y = this.world.top(on);
    this.x = this.world.clamp(this.x, on);
    this.body.squash = clamp(this.vy / (this.size * 60), 0.06, 0.28);
    this.vx = this.vy = 0;
    this.rest('walk', 0.4);
  }

  /** Follows the hand and swings behind it like a pendulum. */
  private carry(dt: number): void {
    const k = 1 - Math.exp(-28 * dt);
    const dx = (this.handX - this.x) * k;
    const dy = (this.handY - this.y) * k;
    this.x += dx;
    this.y += dy;
    const soft = 1 - Math.exp(-14 * dt);
    this.vx += (dx / dt - this.vx) * soft;
    this.vy += (dy / dt - this.vy) * soft;
    const side = this.facing === 'left' ? -1 : 1;
    const target = clamp(this.vx * 0.05, -55, 55) * side;
    this.swing += ((target - this.body.tilt) * 80 - this.swing * 6) * dt;
    this.body.tilt += this.swing * dt;
  }
}
