import AudioLines from '@lucide/svelte/icons/audio-lines';
import ClipboardList from '@lucide/svelte/icons/clipboard-list';
import Cpu from '@lucide/svelte/icons/cpu';
import Disc3 from '@lucide/svelte/icons/disc-3';
import HardDrive from '@lucide/svelte/icons/hard-drive';
import Inbox from '@lucide/svelte/icons/inbox';
import LayoutGrid from '@lucide/svelte/icons/layout-grid';
import Network from '@lucide/svelte/icons/network';
import type { WidgetDef } from '../registry';
import { choice, toggle } from './fields';

const styleLabel = { de: 'Stil', en: 'Style' };

export const deviceWidgets: WidgetDef[] = [
  {
    kind: 'media',
    name: { de: 'Musik', en: 'Music' },
    description: { de: 'Was gerade läuft, mit Steuerung. Größer gezogen auch mit Songtext.', en: 'What is playing, with controls. Drawn larger also with lyrics.' },
    icon: Disc3,
    size: { w: 352, h: 144 }, min: { w: 176, h: 80 }, max: { w: 720, h: 720 },
    config: [
      toggle('backdrop', 'Cover im Hintergrund', 'Cover as background', true),
      toggle('lyrics', 'Songtext, wenn Platz ist', 'Lyrics when there is room', true),
    ],
    load: () => import('../kinds/Media.svelte'),
  },
  {
    kind: 'system',
    name: { de: 'System', en: 'System' },
    description: { de: 'Prozessor, Arbeitsspeicher und Akku.', en: 'Processor, memory and battery.' },
    icon: Cpu,
    size: { w: 304, h: 184 }, min: { w: 144, h: 96 }, max: { w: 560, h: 480 },
    config: [choice('style', styleLabel, [['graph', 'Verlauf', 'Graph'], ['rings', 'Ringe', 'Rings']])],
    load: () => import('../kinds/System.svelte'),
  },
  {
    kind: 'network',
    name: { de: 'Netzwerk', en: 'Network' },
    description: { de: 'Tempo, lokale Adressen und VPN.', en: 'Speed, local addresses and VPN.' },
    icon: Network,
    size: { w: 304, h: 216 }, min: { w: 176, h: 96 }, max: { w: 560, h: 520 },
    config: [
      toggle('addresses', 'Adressen zeigen', 'Show addresses', true),
      choice('unit', { de: 'Einheit', en: 'Unit' }, [['bytes', 'MB/s', 'MB/s'], ['bits', 'Mbit/s', 'Mbit/s']]),
    ],
    load: () => import('../kinds/Network.svelte'),
  },
  {
    kind: 'disks',
    name: { de: 'Laufwerke', en: 'Drives' },
    description: { de: 'Freier Platz auf deinen Laufwerken.', en: 'Free space on your drives.' },
    icon: HardDrive,
    size: { w: 304, h: 168 }, min: { w: 144, h: 80 }, max: { w: 560, h: 520 },
    config: [choice('style', styleLabel, [['bars', 'Balken', 'Bars'], ['rings', 'Ringe', 'Rings']])],
    load: () => import('../kinds/Disks.svelte'),
  },
  {
    kind: 'mixer',
    name: { de: 'Mixer', en: 'Mixer' },
    description: { de: 'Lautstärke für alles und für jede App.', en: 'Volume for everything and for each app.' },
    icon: AudioLines,
    size: { w: 304, h: 248 }, min: { w: 176, h: 72 }, max: { w: 560, h: 640 },
    config: [toggle('sessions', 'Apps zeigen', 'Show apps', true)],
    load: () => import('../kinds/Mixer.svelte'),
  },
  {
    kind: 'clipboard',
    name: { de: 'Zwischenablage', en: 'Clipboard' },
    description: { de: 'Zuletzt Kopiertes, ein Klick kopiert es wieder.', en: 'Recent copies, one click copies them again.' },
    icon: ClipboardList,
    size: { w: 304, h: 296 }, min: { w: 184, h: 120 }, max: { w: 560, h: 800 },
    config: [toggle('pinned', 'Nur angeheftete', 'Only pinned', false)],
    load: () => import('../kinds/Clipboard.svelte'),
  },
  {
    kind: 'shelf',
    name: { de: 'Ablage', en: 'Shelf' },
    description: { de: 'Dateien kurz ablegen und wieder herausziehen.', en: 'Park files here and drag them out again.' },
    icon: Inbox,
    size: { w: 320, h: 200 }, min: { w: 160, h: 112 }, max: { w: 800, h: 560 },
    config: [],
    load: () => import('../kinds/Shelf.svelte'),
  },
  {
    kind: 'launcher',
    name: { de: 'Starter', en: 'Launcher' },
    description: { de: 'Deine angehefteten Apps.', en: 'Your pinned apps.' },
    icon: LayoutGrid,
    size: { w: 320, h: 168 }, min: { w: 80, h: 80 }, max: { w: 880, h: 560 },
    config: [toggle('labels', 'Namen zeigen', 'Show names', true)],
    load: () => import('../kinds/Launcher.svelte'),
  },
];
