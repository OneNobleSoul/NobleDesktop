// What every particle system gets from the renderer, and the two ways to draw a sprite.

export interface Stage {
  readonly ctx: CanvasRenderingContext2D;
  /** Canvas pixels per CSS pixel. */
  px: number;
  /** Size in CSS pixels. */
  w: number;
  h: number;
}

export interface ParticleSystem {
  /** Frames per second this kind of movement needs. */
  readonly fps: number;
  /** Upper limit for the resolution. Soft effects look the same at half of it. */
  readonly maxScale: number;
  /** Called after a change of size, intensity or wind. */
  tune(stage: Stage, intensity: number, wind: number): void;
  /**
   * Moves everything by `dt` seconds and draws it. The canvas is empty at this point.
   * Returns 0 to go on, or the milliseconds until there is something to see again.
   */
  frame(stage: Stage, dt: number, time: number): number;
}

/** Draws a sprite centred at x, y in CSS pixels. */
export function place(stage: Stage, image: CanvasImageSource, x: number, y: number, w: number, h: number): void {
  stage.ctx.drawImage(image, x - w / 2, y - h / 2, w, h);
}

/** Same with rotation. `flip` is the horizontal scale, which looks like a turn around the long axis. */
export function stamp(stage: Stage, image: CanvasImageSource, x: number, y: number, w: number, h: number, angle: number, flip = 1): void {
  const { ctx, px } = stage;
  const c = Math.cos(angle) * px;
  const s = Math.sin(angle) * px;
  ctx.setTransform(c * flip, s * flip, -s, c, x * px, y * px);
  ctx.drawImage(image, -w / 2, -h / 2, w, h);
}

/** Back to plain CSS pixel coordinates after `stamp`. */
export function resetTransform(stage: Stage): void {
  stage.ctx.setTransform(stage.px, 0, 0, stage.px, 0, 0);
}
