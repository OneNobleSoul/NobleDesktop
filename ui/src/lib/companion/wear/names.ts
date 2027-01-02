// What the animal can wear and play with. Long names may break at \u00AD where the pictures are narrow.
import { local, translator } from '../../state/i18n.svelte';
import type { CompanionToy, FaceWear, HeadWear, LocalText, NeckWear } from '../../types';

const nothing: LocalText = { de: 'Nichts', en: 'Nothing' };
export const heads: Record<HeadWear, LocalText> = {
  none: nothing, party: { de: 'Partyhut', en: 'Party hat' }, santa: { de: 'Weih\u00ADnachts\u00ADmütze', en: 'Santa hat' }, witch: { de: 'Hexenhut', en: 'Witch hat' },
  crown: { de: 'Krone', en: 'Crown' }, topHat: { de: 'Zylinder', en: 'Top hat' }, beanie: { de: 'Strick\u00ADmütze', en: 'Beanie' }, flower: { de: 'Blume', en: 'Flower' }, headset: 'Headset',
  beret: { de: 'Basken\u00ADmütze', en: 'Beret' }, propeller: { de: 'Propeller\u00ADmütze', en: 'Propeller cap' }, pirate: { de: 'Piratenhut', en: 'Pirate hat' }, graduate: { de: 'Doktorhut', en: 'Graduation cap' },
};
export const faces: Record<FaceWear, LocalText> = {
  none: nothing, glasses: { de: 'Brille', en: 'Glasses' }, sunglasses: { de: 'Sonnen\u00ADbrille', en: 'Sunglasses' }, hearts: { de: 'Herzbrille', en: 'Heart glasses' }, monocle: { de: 'Monokel', en: 'Monocle' },
};
export const necks: Record<NeckWear, LocalText> = {
  none: nothing, collar: { de: 'Halsband', en: 'Collar' }, bow: { de: 'Schleife', en: 'Bow' }, scarf: { de: 'Schal', en: 'Scarf' }, bandana: { de: 'Halstuch', en: 'Bandana' }, medal: { de: 'Medaille', en: 'Medal' },
};
export const toys: Record<CompanionToy, LocalText> = {
  yarn: { de: 'Wollknäuel', en: 'Ball of yarn' }, tennis: { de: 'Tennisball', en: 'Tennis ball' }, mouse: { de: 'Aufziehmaus', en: 'Wind-up mouse' },
};
/** Playing with a toy, and taking it off the screen. */
export const games: Record<CompanionToy, { play: LocalText; away: LocalText }> = {
  yarn: { play: { de: 'Ball werfen', en: 'Throw the ball' }, away: { de: 'Ball wegräumen', en: 'Put the ball away' } },
  tennis: { play: { de: 'Tennisball werfen', en: 'Throw the tennis ball' }, away: { de: 'Ball wegräumen', en: 'Put the ball away' } },
  mouse: { play: { de: 'Maus aufziehen', en: 'Wind up the mouse' }, away: { de: 'Maus wegräumen', en: 'Put the mouse away' } },
};

/** Of something that treats bring. Undefined for an id that this version does not know. */
export const nameOf = (id: string): LocalText | undefined => ({ ...heads, ...necks, ...toys } as Record<string, LocalText>)[id];

/** A name inside of a sentence. */
export const plain = (name: LocalText): string => local(name).replaceAll('\u00AD', '');

const t = translator({ news: ['Neu für {name}: {thing}.', 'New for {name}: {thing}.'] });
/** What the animal called `name` says about a new thing. */
export function news(id: string, name: string): string | undefined {
  const thing = nameOf(id);
  return thing && t('news', { name, thing: plain(thing) });
}
