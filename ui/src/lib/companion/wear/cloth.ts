// Colours of things to wear. Cloth follows the accent of the look, which only CSS knows,
// so its shades are mixed there in the same way as those of the fur.
import { tones, type Tones } from '../rig/colors';

const mixed = (share: number, other: string): string => `color-mix(in srgb, var(--accent) ${share}%, ${other})`;

export const CLOTH: Tones = {
  top: mixed(78, '#ffffff'), base: 'var(--accent)', low: mixed(76, '#241a3a'), far: mixed(60, '#241a3a'), line: mixed(34, '#241a3a'),
};
/** Trim on cloth, readable on any accent. */
export const TRIM: Tones = { top: '#ffffff', base: '#f8f3ee', low: '#d9d2dd', far: '#bdb4c8', line: '#6d6482' };
export const GOLD: Tones = { top: '#ffe9a6', base: '#f3c14f', low: '#cf8f2c', far: '#a86b22', line: '#6e4320' };
export const RED = tones('#d63b47');
export const NIGHT = tones('#4a3c78');
export const INK = tones('#34343f');
export const LEAF = tones('#5fa35a');

/** Soft dark contour that only shows outside of the shape, like the rim of the animal. Glows on the neon cat. */
export const edge = (t: Tones, glow?: string) => ({
  stroke: glow ?? t.line, 'stroke-width': 2.6, 'stroke-opacity': glow ? 1 : 0.7, 'stroke-linejoin': 'round', 'paint-order': 'stroke',
}) as const;
