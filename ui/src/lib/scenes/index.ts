// Live wallpapers. Every scene is a WebGL2 fragment shader in ./shaders, coloured by the palette of the look.
import { catalog, SCENE_IDS } from './catalog';
import type { SceneDef } from './types';

export { SCENE_IDS };
export type { SceneId } from './catalog';
export { SceneRenderer } from './renderer';
export { renderStill } from './still';
export { sceneTime } from './time';
export type { SceneDef, SceneOptions } from './types';

export const scenes: SceneDef[] = SCENE_IDS.map((id) => ({ id, name: catalog[id].name, tags: [...catalog[id].tags] }));
