// What the animal would like to do next. Pure weights, so the character can be tuned in one place.
import type { Pose } from '../skins';

export type Wish = 'walk' | 'run' | 'climb' | 'travel' | 'sit' | 'loaf' | 'groom' | 'scratch' | 'roll' | 'stretch' | 'alert' | 'sleep';
export interface Mood {
  /** The user works in a focus phase. */
  calm: boolean;
  /** Nobody has touched mouse or keyboard for a while. */
  alone: boolean;
  night: boolean;
  /** It never sleeps on its own. */
  wakeful: boolean;
  /** Seconds since the last sleep. */
  awake: number;
  /** A window is in reach. */
  windows: boolean;
  /** There are other monitors where it may go. */
  abroad: boolean;
}

const WISHES: readonly Wish[] = ['walk', 'run', 'climb', 'travel', 'sit', 'loaf', 'groom', 'scratch', 'roll', 'stretch', 'alert', 'sleep'];

export function weight(wish: Wish, mood: Mood): number {
  if (mood.wakeful && wish === 'sleep') return 0;
  const m = mood.wakeful ? { ...mood, alone: false, night: false } : mood;
  if (m.alone) return wish === 'sleep' ? 5 : wish === 'loaf' ? 2 : 0;
  if (m.calm) return { walk: 0.25, run: 0, climb: 0, travel: 0, sit: 1.5, loaf: 4, groom: 0.7, scratch: 0.3, roll: 0, stretch: 0.2, alert: 0, sleep: 2.5 }[wish];
  const tired = Math.min(1, m.awake / 900);
  switch (wish) {
    case 'walk': return m.night ? 2 : 5;
    case 'run': return m.night ? 0.2 : 0.9;
    case 'climb': return m.windows ? (m.night ? 0.8 : 3) : 0;
    case 'travel': return m.abroad ? (m.night ? 0.2 : 1.1) : 0;
    case 'sit': return 2.4;
    case 'loaf': return 1.2 + tired;
    case 'groom': return 1.3;
    case 'scratch': return 0.7;
    case 'roll': return m.night ? 0.1 : 0.5;
    case 'stretch': return 0.5;
    case 'alert': return m.night ? 0.2 : 0.9;
    case 'sleep': return m.night ? 3 + tired * 4 : tired * 1.4;
  }
}

export function choose(m: Mood, random: () => number, not?: Wish): Wish {
  let sum = 0;
  for (const w of WISHES) if (w !== not) sum += weight(w, m);
  let pick = random() * sum;
  for (const w of WISHES) {
    if (w === not) continue;
    pick -= weight(w, m);
    if (pick < 0) return w;
  }
  return 'sit';
}

/** Seconds a resting pose lasts, from and to. */
export const LASTS: Partial<Record<Pose, readonly [number, number]>> = {
  sit: [4, 10], loaf: [12, 35], groom: [4, 8], stretch: [2.2, 2.8], alert: [2, 4], scratch: [2.5, 4], roll: [4, 8], sleep: [70, 200],
};

export const isNight = (hour: number): boolean => hour >= 22 || hour < 6;
