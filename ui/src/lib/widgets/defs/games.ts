import Crosshair from '@lucide/svelte/icons/crosshair';
import Dices from '@lucide/svelte/icons/dices';
import Gamepad from '@lucide/svelte/icons/gamepad-2';
import type { WidgetDef } from '../registry';

export const gameWidgets: WidgetDef[] = [
  {
    kind: 'playtime',
    name: { de: 'Spielzeit', en: 'Playtime' },
    description: { de: 'Wie lange du diese Woche gespielt hast.', en: 'How long you have played this week.' },
    icon: Gamepad,
    size: { w: 320, h: 216 }, min: { w: 160, h: 112 }, max: { w: 720, h: 480 },
    config: [],
    load: () => import('../kinds/Playtime.svelte'),
  },
  {
    kind: 'crosshair',
    name: { de: 'Fadenkreuz', en: 'Crosshair' },
    description: { de: 'Deine Fadenkreuze für VALORANT, ein Klick kopiert den Code.', en: 'Your crosshairs for VALORANT, one click copies the code.' },
    icon: Crosshair,
    size: { w: 224, h: 224 }, min: { w: 112, h: 112 }, max: { w: 640, h: 480 },
    config: [],
    load: () => import('../kinds/Crosshair.svelte'),
  },
  {
    kind: 'agents',
    name: { de: 'Agenten-Würfel', en: 'Agent dice' },
    description: { de: 'Würfelt aus, welchen Agenten du in VALORANT spielst.', en: 'Rolls which agent you play in VALORANT.' },
    icon: Dices,
    size: { w: 240, h: 176 }, min: { w: 136, h: 104 }, max: { w: 560, h: 400 },
    config: [],
    load: () => import('../kinds/Agents.svelte'),
  },
];
