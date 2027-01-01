import type { LocalText } from '../types';
import { coats, type Coat } from './coats';

export type Species = 'cat' | 'fox' | 'dog' | 'rabbit' | 'redPanda';
export interface SkinDef {
  id: string;
  species: Species;
  name: LocalText;
  coat: Coat;
}

export const SKIN_IDS = [
  'midnight', 'snow', 'ginger', 'tuxedo', 'calico', 'siamese', 'greyTabby', 'russianBlue', 'sphynx', 'bengal',
  'maine', 'cream', 'tortoise', 'lilac', 'ghost', 'neon', 'galaxy', 'pixel',
  'fox', 'arcticFox', 'shiba', 'rabbit', 'redPanda',
] as const;
export type SkinId = (typeof SKIN_IDS)[number];

const NAMES: Record<SkinId, LocalText> = {
  midnight: { de: 'Mitternacht', en: 'Midnight' },
  snow: { de: 'Schneeflocke', en: 'Snowflake' },
  ginger: { de: 'Roter Tiger', en: 'Ginger tabby' },
  tuxedo: { de: 'Smoking', en: 'Tuxedo' },
  calico: { de: 'Glückskatze', en: 'Calico' },
  siamese: { de: 'Siam', en: 'Siamese' },
  greyTabby: { de: 'Grauer Tiger', en: 'Grey tabby' },
  russianBlue: { de: 'Russisch Blau', en: 'Russian Blue' },
  sphynx: { de: 'Sphynx', en: 'Sphynx' },
  bengal: { de: 'Bengal', en: 'Bengal' },
  maine: { de: 'Maine Coon', en: 'Maine Coon' },
  cream: { de: 'Perser in Creme', en: 'Cream Persian' },
  tortoise: { de: 'Schildpatt', en: 'Tortoiseshell' },
  lilac: { de: 'Flieder', en: 'Lilac' },
  ghost: { de: 'Geisterkatze', en: 'Ghost cat' },
  neon: { de: 'Neonkatze', en: 'Neon cat' },
  galaxy: { de: 'Sternenkatze', en: 'Galaxy cat' },
  pixel: { de: 'Pixelkatze', en: 'Pixel cat' },
  fox: { de: 'Rotfuchs', en: 'Red fox' },
  arcticFox: { de: 'Polarfuchs', en: 'Arctic fox' },
  shiba: { de: 'Shiba', en: 'Shiba' },
  rabbit: { de: 'Kaninchen', en: 'Rabbit' },
  redPanda: { de: 'Roter Panda', en: 'Red panda' },
};

const SPECIES: Partial<Record<SkinId, Species>> = { fox: 'fox', arcticFox: 'fox', shiba: 'dog', rabbit: 'rabbit', redPanda: 'redPanda' };

export const skins: SkinDef[] = SKIN_IDS.map((id) => ({ id, species: SPECIES[id] ?? 'cat', name: NAMES[id], coat: coats[id] }));

const byId = new Map(skins.map((s) => [s.id, s]));

/** Looks can name a skin this version does not know. They get the first one. */
export const skinDef = (id: string): SkinDef => byId.get(id) ?? skins[0]!;

export type Pose =
  | 'sit' | 'walk' | 'run' | 'jump' | 'fall' | 'sleep' | 'loaf' | 'stretch' | 'groom' | 'alert' | 'happy' | 'hang'
  | 'eat' | 'bat' | 'roll' | 'yawn' | 'scratch';
