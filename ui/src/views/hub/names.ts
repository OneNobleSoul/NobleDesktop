import type { CursorShape, DockEdge, FontFamily, LocalText, Material } from '$lib/types';

// Words for choices that appear on more than one page.

export const materialNames: Record<Material, LocalText> = {
  clearGlass: { de: 'Klarglas', en: 'Clear glass' }, frostedGlass: { de: 'Milchglas', en: 'Frosted glass' }, smokedGlass: { de: 'Rauchglas', en: 'Smoked glass' },
  tintedGlass: { de: 'Getöntes Glas', en: 'Tinted glass' }, liquidGlass: { de: 'Flüssiges Glas', en: 'Liquid glass' }, prismGlass: { de: 'Prismenglas', en: 'Prism glass' },
  paper: { de: 'Papier', en: 'Paper' }, brushedMetal: { de: 'Gebürstetes Metall', en: 'Brushed metal' }, chrome: { de: 'Chrom', en: 'Chrome' },
  gold: 'Gold', carbon: 'Carbon', flat: { de: 'Schlicht', en: 'Plain' },
};

export const fontNames: Record<FontFamily, LocalText> = {
  sans: { de: 'Klar', en: 'Clean' }, rounded: { de: 'Rund', en: 'Rounded' }, serif: { de: 'Serifen', en: 'Serif' }, mono: { de: 'Feste Breite', en: 'Monospace' }, pixel: 'Pixel',
};

export const cursorNames: Record<CursorShape, LocalText> = {
  system: 'Windows', arrow: { de: 'Pfeil', en: 'Arrow' }, heart: { de: 'Herz', en: 'Heart' }, star: { de: 'Stern', en: 'Star' }, paw: { de: 'Pfote', en: 'Paw' },
  dot: { de: 'Punkt', en: 'Dot' }, crosshair: { de: 'Fadenkreuz', en: 'Crosshair' }, pixel: 'Pixel', blade: { de: 'Klinge', en: 'Blade' },
};

export const edgeNames: Record<DockEdge, LocalText> = {
  bottom: { de: 'Unten', en: 'Bottom' }, left: { de: 'Links', en: 'Left' }, right: { de: 'Rechts', en: 'Right' }, top: { de: 'Oben', en: 'Top' },
};
