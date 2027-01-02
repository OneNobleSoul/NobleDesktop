// The wind-up mouse. Every push winds its spring, and on a surface it runs until the spring is empty.
import type { CompanionToy } from '../../types';
import { Ball, type DrawnToy } from './ball';
import { clamp } from './toy';

/** Seconds the spring lasts. */
const SPRING = 6;
/** Sizes of the animal per second. The animal runs 2.5, so it can catch the mouse. */
const PACE = 1.6;

export class WindUpMouse extends Ball {
  /** Where the nose points: 1 right, -1 left. */
  side: 1 | -1 = 1;
  /** Seconds the spring still has. */
  private wound = 0;

  override get kind(): CompanionToy {
    return 'mouse';
  }
  override get drawn(): DrawnToy {
    // The key turns slower and slower and ends with its broad side to the front.
    return { ...super.drawn, side: this.side, key: this.wound ** 2 * 60 };
  }

  /** It is heavier than a ball. */
  override kick(vx: number, vy: number): void {
    super.kick(vx * 0.5, vy * 0.6);
  }

  protected override launch(vx: number, vy: number): void {
    super.launch(vx, vy);
    this.wound = SPRING;
  }

  protected override advance(dt: number): void {
    super.advance(dt);
    const { size } = this.world;
    if (Math.abs(this.vx) > size * 0.1) this.side = this.vx > 0 ? 1 : -1;
    // It stays upright: in the air the nose follows the way it flies, on the ground it only rattles.
    const lean = this.air ? clamp((this.vy / size) * 2.5, -24, 24) : this.wound > 0 ? Math.sin(this.wound * 40) * 1.6 : 0;
    this.spin = 0;
    this.turn = this.awake ? this.turn + (lean - this.turn) * (1 - Math.exp(-18 * dt)) : 0;
  }

  protected override lie(dt: number): void {
    const { size } = this.world;
    this.wound = Math.max(0, this.wound - dt);
    const goal = this.wound > 0 ? this.side * size * PACE * (0.35 + 0.65 * (this.wound / SPRING)) : 0;
    const most = size * 8 * dt;
    this.vx += clamp(goal - this.vx, -most, most);
    this.x += this.vx * dt;
  }
}
