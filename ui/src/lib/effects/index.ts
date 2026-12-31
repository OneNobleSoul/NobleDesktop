import type { EffectKind, LocalText } from '../types';

export interface EffectOptions {
  kind: EffectKind;
  intensity: number;
  wind: number;
  /** Tint, usually the accent colour. */
  color: string;
}

export const effectNames: Record<EffectKind, LocalText> = {
  none: { de: 'Aus', en: 'Off' }, rain: { de: 'Regen', en: 'Rain' }, snow: { de: 'Schnee', en: 'Snow' }, fog: { de: 'Nebel', en: 'Fog' },
  fireflies: { de: 'Glühwürmchen', en: 'Fireflies' }, sakura: { de: 'Kirschblüten', en: 'Cherry blossom' }, leaves: { de: 'Herbstlaub', en: 'Autumn leaves' },
  stars: { de: 'Sternschnuppen', en: 'Shooting stars' }, embers: { de: 'Funken', en: 'Embers' }, bubbles: { de: 'Seifenblasen', en: 'Bubbles' },
  confetti: { de: 'Konfetti', en: 'Confetti' }, dust: { de: 'Staub im Licht', en: 'Dust in the light' }, matrix: { de: 'Coderegen', en: 'Code rain' },
};

/** Particle layer above the desktop. Stops its frame loop when nothing is visible. */
export class EffectRenderer {
  constructor(_canvas: HTMLCanvasElement, _options: EffectOptions) {}
  update(_options: Partial<EffectOptions>): void {}
  setPaused(_paused: boolean): void {}
  destroy(): void {}
}
