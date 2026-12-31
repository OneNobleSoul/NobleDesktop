// Moon phase after Meeus, "Astronomical Algorithms", chapter 48, shortened.
// The error stays below about one hour, which is plenty for a drawing.

const DAY = 864e5;
const RAD = Math.PI / 180;
/** Mean change of the elongation in degrees per day. */
const RATE = 12.190749;

const wrap = (deg: number): number => ((deg % 360) + 360) % 360;

/** Angle between sun and moon seen from earth: 0 new, 90 first quarter, 180 full, 270 last quarter. */
export function elongation(ms: number): number {
  const t = (ms / DAY + 2440587.5 - 2451545) / 36525;
  const d = wrap(297.8501921 + 445267.1114034 * t);
  const sun = wrap(357.5291092 + 35999.0502909 * t) * RAD;
  const moon = wrap(134.9633964 + 477198.8675055 * t) * RAD;
  const dr = d * RAD;
  return wrap(
    d + 6.289 * Math.sin(moon) - 2.1 * Math.sin(sun) + 1.274 * Math.sin(2 * dr - moon) + 0.658 * Math.sin(2 * dr) +
      0.214 * Math.sin(2 * moon) + 0.11 * Math.sin(dr),
  );
}

/** Lit part of the disc, 0..1. */
export const illumination = (angle: number): number => (1 - Math.cos(angle * RAD)) / 2;

/** Next moment after `ms` with the given elongation, for example 180 for the full moon. */
export function nextPhase(ms: number, target: number): number {
  let guess = ms + (wrap(target - elongation(ms)) / RATE) * DAY;
  for (let i = 0; i < 6; i++) {
    const diff = ((target - elongation(guess) + 540) % 360) - 180;
    guess += (diff / RATE) * DAY;
  }
  return guess > ms ? guess : nextPhase(ms + DAY, target);
}

export const MOON_PHASES = ['new', 'waxingCrescent', 'firstQuarter', 'waxingGibbous', 'full', 'waningGibbous', 'lastQuarter', 'waningCrescent'] as const;
export type MoonPhase = (typeof MOON_PHASES)[number];

/** The four main phases last about a day, the others fill the time between. */
export function moonPhase(angle: number): MoonPhase {
  const quarter = Math.round(angle / 90);
  if (Math.abs(angle - quarter * 90) <= 6.5) return MOON_PHASES[(quarter % 4) * 2]!;
  return MOON_PHASES[Math.floor(angle / 90) * 2 + 1]!;
}

/** Outline of the lit part on a disc with radius `r` around 0,0, seen from the northern hemisphere. */
export function litPath(angle: number, r: number): string {
  const waxing = angle < 180;
  const x = Math.cos(angle * RAD) * r;
  // From the top along the bright limb to the bottom, back along the terminator.
  return `M0 ${-r}A${r} ${r} 0 0 ${waxing ? 1 : 0} 0 ${r}A${Math.abs(x).toFixed(2)} ${r} 0 0 ${waxing === x < 0 ? 1 : 0} 0 ${-r}Z`;
}
