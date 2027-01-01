import type { LocalText } from '$lib/types';

const names: Record<string, LocalText> = {
  dark: { de: 'Dunkel', en: 'Dark' }, light: { de: 'Hell', en: 'Light' }, calm: { de: 'Ruhig', en: 'Calm' }, nature: { de: 'Natur', en: 'Nature' },
  city: { de: 'Stadt', en: 'City' }, space: { de: 'Weltall', en: 'Space' }, abstract: { de: 'Abstrakt', en: 'Abstract' }, tech: { de: 'Technik', en: 'Tech' },
  cozy: { de: 'Gemütlich', en: 'Cosy' }, minimal: { de: 'Schlicht', en: 'Minimal' }, colorful: { de: 'Bunt', en: 'Colourful' }, retro: 'Retro',
  warm: 'Warm', cold: { de: 'Kühl', en: 'Cold' }, focus: { de: 'Fokus', en: 'Focus' }, playful: { de: 'Verspielt', en: 'Playful' }, elegant: 'Elegant',
};

/** Known tags are translated, tags of imported looks stay as written. */
export const tagName = (tag: string): LocalText => names[tag] ?? tag;
