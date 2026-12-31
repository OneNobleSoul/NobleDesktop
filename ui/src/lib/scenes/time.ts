/** Length of one cycle in seconds. */
export const CYCLE = 7200;
/** The end of a cycle fades into the start of the next one, so the wrap is invisible. */
export const WRAP_FADE = 8;

/** Seconds used by all windows, so wallpaper and glass show the same picture. */
export const sceneTime = (now = Date.now()): number => (now / 1000) % CYCLE;

export const smooth = (x: number): number => {
  const c = Math.min(1, Math.max(0, x));
  return c * c * (3 - 2 * c);
};

/** Opacity of the next cycle over the running one. 0 except shortly before the wrap. */
export const wrapAlpha = (time: number): number => smooth((time - (CYCLE - WRAP_FADE)) / WRAP_FADE);

/**
 * Opacity for the next frame of a running fade. The picture below keeps what earlier frames
 * have drawn, so each frame only adds the difference between two points of the curve.
 */
export function fadeStep(from: number, to: number): number {
  if (to >= 1) return 1;
  const a = smooth(from);
  return a >= 1 ? 1 : Math.max(0, (smooth(to) - a) / (1 - a));
}

/**
 * When the next frame is due. The grid stays fixed, so a cap that does not divide the refresh rate
 * is met on average. After a pause it starts again from now.
 */
export function nextDue(due: number, now: number, fps: number): number {
  const step = 1000 / fps;
  return due + step > now ? due + step : now + step;
}
