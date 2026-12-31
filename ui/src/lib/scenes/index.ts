import type { LocalText, Palette } from '../types';

export interface SceneDef {
  id: string;
  name: LocalText;
  /** `calm`, `nature`, `city`, `space`, `abstract`, `tech`, `cozy`, `light`, `dark` */
  tags: string[];
}

export const SCENE_IDS = [
  'aurora', 'dunes', 'ocean', 'rainWindow', 'cityNight', 'galaxy', 'nebula', 'mountains', 'forestMist', 'sakuraHill',
  'lavaLamp', 'silk', 'topography', 'gridHorizon', 'terminalRain', 'blueprint', 'bokeh', 'underwater', 'snowfield', 'desertNight',
  'paperFolds', 'marble', 'inkWater', 'hexGrid', 'circuits', 'candle', 'cloudSea', 'meadow', 'autumnLake', 'lighthouse',
  'planet', 'gradientMesh', 'koiPond', 'nightTrain',
] as const;
export type SceneId = (typeof SCENE_IDS)[number];

export const scenes: SceneDef[] = SCENE_IDS.map((id) => ({ id, name: id, tags: [] }));

export interface SceneOptions {
  scene: string;
  palette: Palette;
  speed: number;
  seed: number;
  /** Frames per second, 0 draws one still. */
  fps: number;
  /** Resolution factor relative to the canvas size in device pixels. */
  scale: number;
  /** Pointer in 0..1, used for parallax. */
  pointer?: { x: number; y: number };
}

/** Seconds used by all windows, so wallpaper and glass show the same picture. */
export const sceneTime = (now = Date.now()): number => (now / 1000) % 7200;

/** Draws one scene into a canvas. */
export class SceneRenderer {
  constructor(_canvas: HTMLCanvasElement, _options: SceneOptions) {}
  update(_options: Partial<SceneOptions>): void {}
  setPaused(_paused: boolean): void {}
  destroy(): void {}
}

/** Still image for thumbnails and for the backdrop of glass. Uses one shared WebGL context and a cache. */
export async function renderStill(_options: Pick<SceneOptions, 'scene' | 'palette' | 'seed'>, width: number, height: number, _time?: number): Promise<HTMLCanvasElement> {
  const canvas = document.createElement('canvas');
  canvas.width = width;
  canvas.height = height;
  return canvas;
}
