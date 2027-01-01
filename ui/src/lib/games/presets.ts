import type { LocalText } from '../types';

/** Plain shapes of our own to start from. */
export const PRESETS: { id: string; name: LocalText; code: string }[] = [
  { id: 'dotted', name: { de: 'Kreuz mit Punkt', en: 'Cross with dot' }, code: '0;P;c;4;o;1;d;1;0l;5;0o;5;0a;1;0f;0;1b;0' },
  { id: 'open', name: { de: 'Offenes Kreuz', en: 'Open cross' }, code: '0;P;o;1;0l;4;0a;1;0f;0;1b;0' },
  { id: 'small', name: { de: 'Kleines Kreuz', en: 'Small cross' }, code: '0;P;c;1;h;0;0l;5;0o;0;0a;1;0f;0;1b;0' },
  { id: 'dot', name: { de: 'Punkt', en: 'Dot' }, code: '0;P;c;5;o;1;d;1;z;4;0b;0;1b;0' },
  { id: 'sides', name: { de: 'Seitenstriche', en: 'Side lines' }, code: '0;P;c;6;o;1;d;1;0l;7;0v;0;0g;1;0o;5;0a;1;0f;0;1b;0' },
  { id: 'box', name: { de: 'Kästchen', en: 'Little box' }, code: '0;P;c;5;h;0;d;1;0t;10;0l;1;0o;5;0a;1;0f;0;1b;0' },
];
