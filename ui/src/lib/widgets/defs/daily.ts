import Bell from '@lucide/svelte/icons/bell';
import Bookmark from '@lucide/svelte/icons/bookmark';
import CloudSun from '@lucide/svelte/icons/cloud-sun';
import Image from '@lucide/svelte/icons/image';
import ListChecks from '@lucide/svelte/icons/list-checks';
import MessageCircle from '@lucide/svelte/icons/message-circle';
import StickyNote from '@lucide/svelte/icons/sticky-note';
import Timer from '@lucide/svelte/icons/timer';
import type { WidgetDef } from '../registry';
import { choice, surface, toggle } from './fields';

export const dailyWidgets: WidgetDef[] = [
  {
    kind: 'weather',
    name: { de: 'Wetter', en: 'Weather' },
    description: { de: 'Jetzt, die nächsten Stunden und die Woche.', en: 'Now, the next hours and the week.' },
    icon: CloudSun,
    size: { w: 336, h: 320 }, min: { w: 128, h: 96 }, max: { w: 720, h: 640 },
    config: [
      toggle('hours', 'Nächste Stunden', 'Next hours', true),
      toggle('days', 'Nächste Tage', 'Next days', true),
      surface,
    ],
    load: () => import('../kinds/Weather.svelte'),
  },
  {
    kind: 'tasks',
    name: { de: 'Aufgaben', en: 'Tasks' },
    description: { de: 'Eintragen, abhaken und in Reihenfolge ziehen.', en: 'Add, check off and drag into order.' },
    icon: ListChecks,
    size: { w: 304, h: 320 }, min: { w: 192, h: 136 }, max: { w: 560, h: 880 },
    config: [
      choice('show', { de: 'Anzeigen', en: 'Show' }, [['all', 'Alle Aufgaben', 'All tasks'], ['today', 'Nur heute', 'Only today']]),
      toggle('done', 'Erledigte zeigen', 'Show completed', true),
    ],
    load: () => import('../kinds/Tasks.svelte'),
  },
  {
    kind: 'note',
    name: { de: 'Notiz', en: 'Note' },
    description: { de: 'Eine Notiz mit Markdown, direkt auf dem Desktop.', en: 'A note with Markdown, right on the desktop.' },
    icon: StickyNote,
    size: { w: 272, h: 256 }, min: { w: 152, h: 112 }, max: { w: 800, h: 880 },
    config: [choice('tone', { de: 'Farbe', en: 'Colour' }, [['look', 'Wie der Look', 'Like the look'], ['accent', 'Akzent', 'Accent'], ['accent2', 'Zweiter Akzent', 'Second accent']])],
    load: () => import('../kinds/Note.svelte'),
  },
  {
    kind: 'reminders',
    name: { de: 'Erinnerungen', en: 'Reminders' },
    description: { de: 'Schreib „15:30 Zahnarzt“ und du wirst erinnert.', en: 'Type “15:30 dentist” and get reminded.' },
    icon: Bell,
    size: { w: 304, h: 272 }, min: { w: 192, h: 120 }, max: { w: 560, h: 720 },
    config: [],
    load: () => import('../kinds/Reminders.svelte'),
  },
  {
    kind: 'reading',
    name: { de: 'Leseliste', en: 'Reading list' },
    description: { de: 'Links für später.', en: 'Links for later.' },
    icon: Bookmark,
    size: { w: 304, h: 256 }, min: { w: 192, h: 120 }, max: { w: 560, h: 720 },
    config: [toggle('read', 'Gelesene zeigen', 'Show read', false)],
    load: () => import('../kinds/Reading.svelte'),
  },
  {
    kind: 'focus',
    name: { de: 'Fokus', en: 'Focus' },
    description: { de: 'Timer für Arbeit und Pausen.', en: 'Timer for work and breaks.' },
    icon: Timer,
    size: { w: 256, h: 304 }, min: { w: 128, h: 96 }, max: { w: 480, h: 560 },
    config: [choice('mode', { de: 'Modus', en: 'Mode' }, [['pomodoro', 'Pomodoro', 'Pomodoro'], ['sprint', 'Sprint', 'Sprint'], ['deep', 'Tiefe Arbeit', 'Deep work']])],
    load: () => import('../kinds/Focus.svelte'),
  },
  {
    kind: 'photo',
    name: { de: 'Foto', en: 'Photo' },
    description: { de: 'Ein Bild, randlos oder als Abzug.', en: 'A picture, edge to edge or as a print.' },
    icon: Image,
    size: { w: 304, h: 224 }, min: { w: 80, h: 80 }, max: { w: 1200, h: 960 },
    config: [
      { key: 'path', type: 'image', label: { de: 'Bild', en: 'Picture' }, default: '' },
      choice('frame', { de: 'Rahmen', en: 'Frame' }, [['none', 'Randlos', 'Edge to edge'], ['print', 'Abzug', 'Print']]),
      { key: 'caption', type: 'text', label: { de: 'Bildtext', en: 'Caption' }, default: '' },
    ],
    load: () => import('../kinds/Photo.svelte'),
  },
  {
    kind: 'messages',
    name: { de: 'Nachrichten', en: 'Messages' },
    description: { de: 'Ungelesene Nachrichten deiner Dienste.', en: 'Unread messages of your services.' },
    icon: MessageCircle,
    size: { w: 272, h: 152 }, min: { w: 112, h: 80 }, max: { w: 520, h: 480 },
    config: [],
    load: () => import('../kinds/Messages.svelte'),
  },
];
