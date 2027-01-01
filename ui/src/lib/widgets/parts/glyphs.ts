import Apple from '@lucide/svelte/icons/apple';
import Bed from '@lucide/svelte/icons/bed';
import Bike from '@lucide/svelte/icons/bike';
import BookOpen from '@lucide/svelte/icons/book-open';
import Brain from '@lucide/svelte/icons/brain';
import Broom from '@lucide/svelte/icons/broom';
import Brush from '@lucide/svelte/icons/brush';
import CigaretteOff from '@lucide/svelte/icons/cigarette-off';
import Code from '@lucide/svelte/icons/code';
import Coffee from '@lucide/svelte/icons/coffee';
import Dog from '@lucide/svelte/icons/dog';
import Droplet from '@lucide/svelte/icons/droplet';
import Dumbbell from '@lucide/svelte/icons/dumbbell';
import Flower from '@lucide/svelte/icons/flower-2';
import Footprints from '@lucide/svelte/icons/footprints';
import Heart from '@lucide/svelte/icons/heart';
import Languages from '@lucide/svelte/icons/languages';
import Leaf from '@lucide/svelte/icons/leaf';
import Moon from '@lucide/svelte/icons/moon';
import Music from '@lucide/svelte/icons/music';
import PenLine from '@lucide/svelte/icons/pen-line';
import Phone from '@lucide/svelte/icons/phone';
import PiggyBank from '@lucide/svelte/icons/piggy-bank';
import Pill from '@lucide/svelte/icons/pill';
import Smile from '@lucide/svelte/icons/smile';
import Star from '@lucide/svelte/icons/star';
import Sun from '@lucide/svelte/icons/sun';
import Toothbrush from '@lucide/svelte/icons/toothbrush';
import type { Component } from 'svelte';
import type { LocalText } from '../../types';

export interface Glyph { id: string; name: LocalText; icon: Component }
const glyph = (id: string, de: string, en: string, icon: Component): Glyph => ({ id, name: { de, en }, icon });

/** Pictures for habits. The ids are stored, so they never change. */
export const glyphs: Glyph[] = [
  glyph('star', 'Stern', 'Star', Star),
  glyph('heart', 'Herz', 'Heart', Heart),
  glyph('drop', 'Tropfen', 'Drop', Droplet),
  glyph('book', 'Buch', 'Book', BookOpen),
  glyph('dumbbell', 'Hantel', 'Dumbbell', Dumbbell),
  glyph('steps', 'Schritte', 'Footsteps', Footprints),
  glyph('bike', 'Fahrrad', 'Bike', Bike),
  glyph('flower', 'Blume', 'Flower', Flower),
  glyph('leaf', 'Blatt', 'Leaf', Leaf),
  glyph('apple', 'Apfel', 'Apple', Apple),
  glyph('coffee', 'Tasse', 'Cup', Coffee),
  glyph('sun', 'Sonne', 'Sun', Sun),
  glyph('moon', 'Mond', 'Moon', Moon),
  glyph('bed', 'Bett', 'Bed', Bed),
  glyph('toothbrush', 'Zahnbürste', 'Toothbrush', Toothbrush),
  glyph('pill', 'Tablette', 'Pill', Pill),
  glyph('brain', 'Gehirn', 'Brain', Brain),
  glyph('pen', 'Stift', 'Pen', PenLine),
  glyph('brush', 'Pinsel', 'Brush', Brush),
  glyph('music', 'Musik', 'Music', Music),
  glyph('languages', 'Sprachen', 'Languages', Languages),
  glyph('code', 'Code', 'Code', Code),
  glyph('phone', 'Telefon', 'Phone', Phone),
  glyph('smile', 'Lächeln', 'Smile', Smile),
  glyph('dog', 'Hund', 'Dog', Dog),
  glyph('broom', 'Besen', 'Broom', Broom),
  glyph('money', 'Sparschwein', 'Piggy bank', PiggyBank),
  glyph('noSmoking', 'Ohne Rauch', 'Smoke-free', CigaretteOff),
];

export const glyphIcon = (id: string): Component => glyphs.find((g) => g.id === id)?.icon ?? Star;
