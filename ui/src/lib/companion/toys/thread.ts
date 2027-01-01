// The loose end of the yarn: a short rope that the ball drags along.
import type { World } from '../brain/world';
import { num } from '../rig/path';

const POINTS = 9;
const LAST = POINTS - 1;

export class Thread {
  private readonly x = new Float64Array(POINTS);
  private readonly y = new Float64Array(POINTS);
  private readonly vx = new Float64Array(POINTS);
  private readonly vy = new Float64Array(POINTS);

  /** Starts as a loose line to the left of the ball. */
  constructor(x: number, y: number, r: number) {
    for (let i = 0; i < POINTS; i++) {
      this.x[i] = x - i * r * 0.4;
      this.y[i] = y;
    }
  }

  /** `x`, `y` is the place where the thread leaves the ball, `r` the radius of the ball. */
  step(dt: number, x: number, y: number, r: number, gravity: number, world: World): void {
    const link = r * 0.46;
    const limit = world.size * 30;
    const air = Math.exp(-9 * dt);
    const ground = Math.exp(-26 * dt);
    this.x[0] = x;
    this.y[0] = y;
    for (let i = 1; i < POINTS; i++) {
      const oldX = this.x[i]!;
      const oldY = this.y[i]!;
      let px = oldX + this.vx[i]! * air * dt;
      let py = oldY + (this.vy[i]! * air + gravity * dt) * dt;
      // Yarn is a little stiff, so it does not fold up on the spot.
      if (i > 1) [px, py] = this.reach(px, py, i - 2, link * 1.45, false);
      [px, py] = this.reach(px, py, i - 1, link, true);
      const on = py >= oldY ? world.landing(px, oldY, py) : undefined;
      if (on !== undefined) py = world.top(on);
      this.x[i] = px;
      this.y[i] = py;
      const vx = Math.max(-limit, Math.min(limit, (px - oldX) / dt));
      this.vx[i] = on === undefined ? vx : vx * ground;
      this.vy[i] = Math.max(-limit, Math.min(limit, (py - oldY) / dt));
    }
  }

  shift(dx: number, dy: number): void {
    for (let i = 0; i < POINTS; i++) {
      this.x[i]! += dx;
      this.y[i]! += dy;
    }
  }

  /** Moves a point to the right distance from point `i`: not farther than `link`, or not nearer. */
  private reach(px: number, py: number, i: number, link: number, near: boolean): [number, number] {
    const dx = px - this.x[i]!;
    const dy = py - this.y[i]!;
    const d = Math.hypot(dx, dy);
    if (near ? d <= link : d >= link) return [px, py];
    if (d < 0.001) return [this.x[i]! - link, py];
    return [this.x[i]! + (dx / d) * link, this.y[i]! + (dy / d) * link];
  }

  /** The line relative to `x`, `y`. Small waves keep it from looking like a ruler on the ground. */
  path(x: number, y: number, r: number): string {
    const px = (i: number) => this.x[i]! - x;
    const py = (i: number) => this.y[i]! - y - (0.17 - 0.09 * Math.cos(i * 1.7)) * r;
    let d = `M${num(px(0))} ${num(py(0))}`;
    for (let i = 1; i < LAST; i++) d += `Q${num(px(i))} ${num(py(i))} ${num((px(i) + px(i + 1)) / 2)} ${num((py(i) + py(i + 1)) / 2)}`;
    return `${d}L${num(px(LAST))} ${num(py(LAST))}`;
  }
}
