import type { Profile } from './crosshair';
import { readColor } from './crosshair';

/** Backgrounds of our own to judge the contrast. */
export const SCENES = ['corner', 'wall', 'field', 'sky'] as const;
export type Scene = (typeof SCENES)[number];

/** The one of the two calm backgrounds on which the crosshair is easy to see. */
export function sceneFor(profile: Profile | null): Scene {
  const hex = profile ? Number.parseInt(readColor(profile).hex.slice(1), 16) : 0xffffff;
  const light = 0.3 * (hex >> 16) + 0.59 * ((hex >> 8) & 255) + 0.11 * (hex & 255);
  return light < 70 ? 'wall' : 'corner';
}
