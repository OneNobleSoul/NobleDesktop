export const TAU = Math.PI * 2;

export const clamp = (v: number, min: number, max: number): number => Math.min(max, Math.max(min, v));
export const random = (min: number, max: number): number => min + Math.random() * (max - min);
export const pick = (count: number): number => Math.floor(Math.random() * count);
export const smoothstep = (from: number, to: number, v: number): number => {
  const t = clamp((v - from) / (to - from), 0, 1);
  return t * t * (3 - 2 * t);
};

/**
 * Number of particles for an area in CSS pixels. The curve keeps the lower half of the
 * intensity slider sparse, because the layer lies above the windows people work in.
 */
export function particleCount(perMegapixel: number, intensity: number, w: number, h: number, max: number): number {
  if (intensity <= 0 || w <= 0 || h <= 0) return 0;
  const wanted = perMegapixel * ((w * h) / 1e6) * clamp(intensity, 0, 1) ** 1.35;
  return Math.max(1, Math.min(max, Math.round(wanted)));
}

/** Wind with slow gusts, -1.4..1.4. Calm air stays calm. */
export const gust = (wind: number, time: number): number => wind * (1 + 0.28 * Math.sin(time * 0.37) + 0.14 * Math.sin(time * 0.91 + 1.7));

/** Brightness of a firefly over one cycle 0..1: quick rise, slow fade, then dark. */
export function blink(cycle: number): number {
  if (cycle < 0.12) return smoothstep(0, 0.12, cycle);
  return 1 - smoothstep(0.16, 0.62, cycle);
}

/** 0 at both ends of a life, 1 in between. */
export const envelope = (t: number, attack: number, release: number): number => Math.min(smoothstep(0, attack, t), 1 - smoothstep(1 - release, 1, t));
