// Where the animal can stand: the lower screen edge and the top edges of windows.
import type { Platform } from '../../types';

export interface Arc { vx: number; vy: number }

export class World {
  width = 1920;
  ground = 1080;
  platforms: readonly Platform[] = [];

  /** `size` is the height of the animal in px. */
  constructor(public size: number) {}

  /** Usable means wide enough to stand on and low enough to keep the head on the screen. */
  private usable(p: Platform): boolean {
    return p.w >= this.size * 0.9 && p.y >= this.size && p.y <= this.ground - this.size * 0.4 && p.x + p.w > this.size * 0.5 && p.x < this.width - this.size * 0.5;
  }

  setPlatforms(list: readonly Platform[]): void {
    this.platforms = list.filter((p) => this.usable(p));
  }

  /** Distance from an edge that keeps all paws on the surface. */
  get margin(): number {
    return this.size * 0.32;
  }
  left(on: Platform | null): number {
    return Math.max(on ? on.x : 0, 0) + this.margin;
  }
  right(on: Platform | null): number {
    return Math.min(on ? on.x + on.w : this.width, this.width) - this.margin;
  }
  clamp(x: number, on: Platform | null): number {
    const min = this.left(on);
    return Math.max(min, Math.min(Math.max(min, this.right(on)), x));
  }
  top(on: Platform | null): number {
    return on ? on.y : this.ground;
  }

  /**
   * First surface crossed on the way down from `y0` to `y1`. Undefined while there is none, null is the ground.
   * With `only` the way leads past all windows but this one.
   */
  landing(x: number, y0: number, y1: number, only?: { hwnd: number | null }): Platform | null | undefined {
    let hit: Platform | undefined;
    for (const p of this.platforms) {
      if (only && p.hwnd !== only.hwnd) continue;
      if (p.y >= y0 && p.y <= y1 && x >= p.x && x <= p.x + p.w && (!hit || p.y < hit.y)) hit = p;
    }
    return hit ?? (y1 >= this.ground ? null : undefined);
  }

  /** The surface directly below a point. */
  below(x: number, y: number): Platform | null {
    return this.landing(x, y, Number.MAX_VALUE) ?? null;
  }

  /**
   * Finds the edge the animal stands on after the windows changed. A window can lose parts of
   * its edge to other windows, so the piece that still holds the animal wins.
   * `x` is updated by the caller with the returned shift.
   */
  follow(on: Platform, x: number): { on: Platform; dx: number; dy: number } | null {
    const reach = Math.max(260, this.size * 2.5);
    let best: { on: Platform; dx: number; dy: number } | null = null;
    for (const p of this.platforms) {
      if (p.hwnd !== on.hwnd) continue;
      const dy = p.y - on.y;
      const dx = shift(on, p);
      const slack = this.size * 0.3;
      if (Math.hypot(dx, dy) > reach || x + dx < p.x - slack || x + dx > p.x + p.w + slack) continue;
      if (!best || Math.abs(dx) < Math.abs(best.dx)) best = { on: p, dx, dy };
    }
    return best;
  }
}

/** How far a window moved. When only one side changed, it was resized or covered instead. */
function shift(a: Platform, b: Platform): number {
  const left = b.x - a.x;
  const right = b.x + b.w - (a.x + a.w);
  if (Math.abs(left - right) < 3) return left;
  return Math.abs(left) < 3 || Math.abs(right) < 3 ? 0 : Math.abs(left) < Math.abs(right) ? left : right;
}

/** Take-off speed for a jump that rises over the higher end and comes down on `x1`, `y1`. */
export function arc(x0: number, y0: number, x1: number, y1: number, hop: number, gravity: number): Arc {
  const peak = Math.min(y0, y1) - hop;
  const vy = -Math.sqrt(2 * gravity * (y0 - peak));
  const time = -vy / gravity + Math.sqrt((2 * (y1 - peak)) / gravity);
  return { vx: (x1 - x0) / time, vy };
}
