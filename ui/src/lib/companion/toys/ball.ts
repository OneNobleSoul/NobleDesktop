// A toy that rolls, bounces and can be thrown by hand: the ball of yarn and the tennis ball.
import type { CompanionToy } from '../../types';
import type { World } from '../brain/world';
import { Thread } from './thread';
import { clamp, Toy } from './toy';

const DEGREES = 180 / Math.PI;
/** `r` is a share of the size of the animal. */
const KINDS: Record<CompanionToy, { r: number; bounce: number }> = {
  yarn: { r: 0.13, bounce: 0.56 }, tennis: { r: 0.11, bounce: 0.72 }, mouse: { r: 0.12, bounce: 0.3 },
};

/** What the picture of a toy needs, see Plaything.svelte. */
export interface DrawnToy { kind: CompanionToy; x: number; y: number; r: number; turn: number; air: boolean; thread?: string; side?: 1 | -1; key?: number }

export class Ball extends Toy {
  held = false;
  private readonly yarn: Thread | undefined;
  private handX = 0;
  private handY = 0;

  constructor(world: World, x: number, y: number) {
    super(world, x, y);
    if (this.kind === 'yarn') this.yarn = new Thread(this.x, this.y + this.r, this.r);
  }

  get kind(): CompanionToy {
    return 'yarn';
  }
  get r(): number {
    return this.world.size * KINDS[this.kind].r;
  }
  protected get bounce(): number {
    return KINDS[this.kind].bounce;
  }
  /** Fastest throw or kick in px per second. */
  get limit(): number {
    return this.world.size * 16;
  }
  /** SVG path of the loose end in px, relative to the centre. Empty for a toy without one. */
  get thread(): string {
    return this.yarn?.path(this.x, this.y, this.r) ?? '';
  }
  get drawn(): DrawnToy {
    return { kind: this.kind, x: this.drawX, y: this.drawY, r: this.r, turn: this.turn, air: this.air, thread: this.thread };
  }

  /** A push with the paw. Without a `vy` upwards it rolls. */
  kick(vx: number, vy: number): void {
    if (!this.held) this.launch(vx, vy);
  }

  grab(x: number, y: number): void {
    this.held = true;
    this.vx = this.vy = this.spin = 0;
    this.fall();
    this.drag(x, y);
  }
  drag(x: number, y: number): void {
    this.handX = x;
    this.handY = y;
  }
  /** Lets go with the speed of the hand. */
  release(): void {
    if (!this.held) return;
    this.held = false;
    this.launch(this.vx, this.vy);
  }

  protected launch(vx: number, vy: number): void {
    const scale = Math.min(1, this.limit / Math.max(1, Math.hypot(vx, vy)));
    this.vx = vx * scale;
    this.vy = vy * scale;
    this.wake();
    if (vy < 0) this.fall();
    if (this.air) this.spin = (this.vx / this.r) * DEGREES * 0.6;
  }

  protected override advance(dt: number): void {
    if (this.held) this.follow(dt);
    else super.advance(dt);
    this.yarn?.step(dt, this.x, this.y + this.r * 0.9, this.r, this.gravity, this.world);
  }

  protected override carry(dx: number, dy: number): void {
    super.carry(dx, dy);
    this.yarn?.shift(dx, dy);
  }

  /** Glides to the hand and remembers its speed for the throw. */
  private follow(dt: number): void {
    const { r, world } = this;
    const k = 1 - Math.exp(-28 * dt);
    const dx = (clamp(this.handX, r, world.width - r) - this.x) * k;
    const dy = (clamp(this.handY, r, world.ground - r) - this.y) * k;
    this.x += dx;
    this.y += dy;
    const soft = 1 - Math.exp(-14 * dt);
    this.vx += (dx / dt - this.vx) * soft;
    this.vy += (dy / dt - this.vy) * soft;
  }

  protected override touch(): void {
    super.touch();
    this.spin = (this.vx / this.r) * DEGREES;
  }

  protected lie(dt: number): void {
    const brake = this.world.size * 0.9 * dt;
    this.vx *= Math.exp(-0.8 * dt);
    this.vx = Math.abs(this.vx) <= brake ? 0 : this.vx - Math.sign(this.vx) * brake;
    this.x += this.vx * dt;
    this.spin = (this.vx / this.r) * DEGREES;
    this.turn += this.spin * dt;
  }
}

export class TennisBall extends Ball {
  override get kind(): CompanionToy {
    return 'tennis';
  }
}
