import { aurora } from './shaders/aurora';
import { autumnLake } from './shaders/autumnLake';
import { blueprint } from './shaders/blueprint';
import { bokeh } from './shaders/bokeh';
import { candle } from './shaders/candle';
import { circuits } from './shaders/circuits';
import { cityNight } from './shaders/cityNight';
import { cloudSea } from './shaders/cloudSea';
import { desertNight } from './shaders/desertNight';
import { dunes } from './shaders/dunes';
import { forestMist } from './shaders/forestMist';
import { galaxy } from './shaders/galaxy';
import { gradientMesh } from './shaders/gradientMesh';
import { gridHorizon } from './shaders/gridHorizon';
import { hexGrid } from './shaders/hexGrid';
import { inkWater } from './shaders/inkWater';
import { koiPond } from './shaders/koiPond';
import { lavaLamp } from './shaders/lavaLamp';
import { lighthouse } from './shaders/lighthouse';
import { marble } from './shaders/marble';
import { meadow } from './shaders/meadow';
import { mountains } from './shaders/mountains';
import { nebula } from './shaders/nebula';
import { nightTrain } from './shaders/nightTrain';
import { ocean } from './shaders/ocean';
import { paperFolds } from './shaders/paperFolds';
import { planet } from './shaders/planet';
import { rainWindow } from './shaders/rainWindow';
import { sakuraHill } from './shaders/sakuraHill';
import { silk } from './shaders/silk';
import { snowfield } from './shaders/snowfield';
import { terminalRain } from './shaders/terminalRain';
import { topography } from './shaders/topography';
import { underwater } from './shaders/underwater';
import type { SceneSource } from './types';

export const SCENE_IDS = [
  'aurora', 'dunes', 'ocean', 'rainWindow', 'cityNight', 'galaxy', 'nebula', 'mountains', 'forestMist', 'sakuraHill',
  'lavaLamp', 'silk', 'topography', 'gridHorizon', 'terminalRain', 'blueprint', 'bokeh', 'underwater', 'snowfield', 'desertNight',
  'paperFolds', 'marble', 'inkWater', 'hexGrid', 'circuits', 'candle', 'cloudSea', 'meadow', 'autumnLake', 'lighthouse',
  'planet', 'gradientMesh', 'koiPond', 'nightTrain',
] as const;
export type SceneId = (typeof SCENE_IDS)[number];

export const catalog: Record<SceneId, SceneSource> = {
  aurora, dunes, ocean, rainWindow, cityNight, galaxy, nebula, mountains, forestMist, sakuraHill,
  lavaLamp, silk, topography, gridHorizon, terminalRain, blueprint, bokeh, underwater, snowfield, desertNight,
  paperFolds, marble, inkWater, hexGrid, circuits, candle, cloudSea, meadow, autumnLake, lighthouse,
  planet, gradientMesh, koiPond, nightTrain,
};

/** Imported looks can name a scene this version does not know. They get the first one. */
export const sceneSource = (id: string): SceneSource => (Object.hasOwn(catalog, id) ? catalog[id as SceneId] : catalog.aurora);
