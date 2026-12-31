import type { LocalText, Palette } from '../types';

export const SCENE_TAGS = ['calm', 'nature', 'city', 'space', 'abstract', 'tech', 'cozy', 'light', 'dark'] as const;
export type SceneTag = (typeof SCENE_TAGS)[number];

export interface SceneDef {
  id: string;
  name: LocalText;
  /** `calm`, `nature`, `city`, `space`, `abstract`, `tech`, `cozy`, `light`, `dark` */
  tags: string[];
}

/** One scene file: texts for the catalogue and the picture itself. */
export interface SceneSource {
  name: { de: string; en: string };
  tags: SceneTag[];
  /** Scene time of the default still, for scenes where something passes by. */
  still?: number;
  /**
   * GLSL that defines `vec3 scene(vec2 uv, vec2 p, float t)`. `uv` runs from 0 to 1 with y up,
   * `p` has its origin in the centre and a height of 1. The result is linear light.
   */
  glsl: string;
}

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
  /** Called once, after the first picture is in the canvas. */
  onFirstFrame?: () => void;
}
