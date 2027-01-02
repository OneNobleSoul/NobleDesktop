import type { CompanionToy } from '../../types';
import type { World } from '../brain/world';
import { Ball, TennisBall } from './ball';
import { WindUpMouse } from './mouse';

const TOYS = { yarn: Ball, tennis: TennisBall, mouse: WindUpMouse };

export const createToy = (kind: CompanionToy, world: World, x: number, y: number): Ball => new TOYS[kind](world, x, y);
