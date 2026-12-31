import type { LocalText } from '../types';

export type Species = 'cat' | 'fox' | 'dog' | 'rabbit' | 'redPanda';
export interface SkinDef {
  id: string;
  species: Species;
  name: LocalText;
}

export const SKIN_IDS = [
  'midnight', 'snow', 'ginger', 'tuxedo', 'calico', 'siamese', 'greyTabby', 'russianBlue', 'sphynx', 'bengal',
  'maine', 'cream', 'tortoise', 'lilac', 'ghost', 'neon', 'galaxy', 'pixel',
  'fox', 'arcticFox', 'shiba', 'rabbit', 'redPanda',
] as const;

export const skins: SkinDef[] = SKIN_IDS.map((id) => ({ id, species: 'cat', name: id }));

export type Pose = 'sit' | 'walk' | 'run' | 'jump' | 'fall' | 'sleep' | 'loaf' | 'stretch' | 'groom' | 'alert' | 'happy' | 'hang';
