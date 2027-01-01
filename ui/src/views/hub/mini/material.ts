import type { Material } from '$lib/types';

const surface = 'rgb(var(--surface-rgb) / var(--surface-opacity))';
const edge = (alpha: number) => `inset 0 0 0 1.5px rgb(255 255 255 / ${alpha})`;

/** Cheap look-alike of each material for miniatures, where the real glass would be far too expensive. */
export const miniMaterial: Record<Material, { background: string; shadow: string }> = {
  clearGlass: { background: 'rgb(255 255 255 / 0.1)', shadow: edge(0.35) },
  frostedGlass: { background: surface, shadow: edge(0.16) },
  smokedGlass: { background: 'rgb(8 9 12 / 0.62)', shadow: edge(0.1) },
  tintedGlass: { background: `linear-gradient(rgb(var(--accent-rgb) / 0.24), rgb(var(--accent-rgb) / 0.12)), ${surface}`, shadow: 'inset 0 0 0 1.5px rgb(var(--accent-rgb) / 0.4)' },
  liquidGlass: { background: 'linear-gradient(160deg, rgb(255 255 255 / 0.3), rgb(255 255 255 / 0.06) 45%, rgb(255 255 255 / 0.16))', shadow: `${edge(0.5)}, inset 0 -8px 16px rgb(255 255 255 / 0.12)` },
  prismGlass: { background: 'linear-gradient(120deg, rgb(255 90 160 / 0.22), rgb(255 220 120 / 0.16), rgb(90 220 255 / 0.24), rgb(160 110 255 / 0.22))', shadow: edge(0.42) },
  paper: { background: 'var(--surface)', shadow: '0 6px 18px rgb(0 0 0 / 0.16)' },
  brushedMetal: { background: 'linear-gradient(100deg, rgb(255 255 255 / 0.16), rgb(0 0 0 / 0.12) 40%, rgb(255 255 255 / 0.12) 70%, rgb(0 0 0 / 0.1)), var(--surface)', shadow: edge(0.18) },
  chrome: { background: 'linear-gradient(180deg, rgb(255 255 255 / 0.42), rgb(255 255 255 / 0.06) 46%, rgb(0 0 0 / 0.26) 50%, rgb(255 255 255 / 0.2)), var(--surface)', shadow: edge(0.4) },
  gold: { background: 'linear-gradient(150deg, rgb(255 224 150 / 0.36), rgb(150 100 30 / 0.24) 55%, rgb(255 214 120 / 0.3)), var(--surface)', shadow: 'inset 0 0 0 1.5px rgb(255 220 140 / 0.6)' },
  carbon: { background: 'repeating-linear-gradient(45deg, rgb(255 255 255 / 0.06) 0 4px, rgb(0 0 0 / 0.16) 4px 8px), var(--surface)', shadow: edge(0.12) },
  flat: { background: surface, shadow: 'none' },
};
