// What the animal can wear and play with. Long names may break at \u00AD where the pictures are narrow.
import type { CompanionToy, FaceWear, HeadWear, LocalText, NeckWear } from '../../types';

const nothing: LocalText = { de: 'Nichts', en: 'Nothing' };
export const heads: Record<HeadWear, LocalText> = {
  none: nothing, party: { de: 'Partyhut', en: 'Party hat' }, santa: { de: 'Weihnachts\u00ADmütze', en: 'Santa hat' }, witch: { de: 'Hexenhut', en: 'Witch hat' },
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
