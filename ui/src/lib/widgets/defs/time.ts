import CalendarDays from '@lucide/svelte/icons/calendar-days';
import Clock from '@lucide/svelte/icons/clock';
import Globe from '@lucide/svelte/icons/globe';
import Hourglass from '@lucide/svelte/icons/hourglass';
import MoonStar from '@lucide/svelte/icons/moon-star';
import Watch from '@lucide/svelte/icons/watch';
import type { WidgetDef } from '../registry';
import { choice, hour12, surface, toggle, weekStart } from './fields';

const styleLabel = { de: 'Stil', en: 'Style' };

export const timeWidgets: WidgetDef[] = [
  {
    kind: 'clock',
    name: { de: 'Uhr', en: 'Clock' },
    description: { de: 'Große Ziffern, gestapelt, in Worten, mit Tagesleiste oder aus Punkten.', en: 'Large numerals, stacked, in words, with a day ruler or made of dots.' },
    icon: Clock,
    size: { w: 320, h: 152 }, min: { w: 128, h: 72 }, max: { w: 960, h: 560 },
    config: [
      choice('style', styleLabel, [['large', 'Groß', 'Large'], ['stacked', 'Gestapelt', 'Stacked'], ['words', 'In Worten', 'In words'], ['ruler', 'Tagesleiste', 'Day ruler'], ['dots', 'Punkte', 'Dots']]),
      hour12,
      toggle('seconds', 'Sekunden', 'Seconds', false),
      toggle('date', 'Datum', 'Date', true),
      surface,
    ],
    load: () => import('../kinds/Clock.svelte'),
  },
  {
    kind: 'analogClock',
    name: { de: 'Zeigeruhr', en: 'Analog clock' },
    description: { de: 'Fünf Zifferblätter in den Farben deines Looks.', en: 'Five dials in the colours of your look.' },
    icon: Watch,
    size: { w: 200, h: 200 }, min: { w: 96, h: 96 }, max: { w: 640, h: 640 },
    config: [
      choice('dial', { de: 'Zifferblatt', en: 'Dial' }, [
        ['bars', 'Striche', 'Bars'], ['numerals', 'Ziffern', 'Numerals'], ['roman', 'Römisch', 'Roman'], ['dots', 'Punkte', 'Dots'], ['bare', 'Leer', 'Bare'],
      ]),
      toggle('seconds', 'Sekundenzeiger', 'Second hand', true),
      toggle('date', 'Datum', 'Date', false),
      surface,
    ],
    load: () => import('../kinds/AnalogClock.svelte'),
  },
  {
    kind: 'calendar',
    name: { de: 'Kalender', en: 'Calendar' },
    description: { de: 'Der Monat mit heute, Terminen, Aufgaben und Erinnerungen.', en: 'The month with today, appointments, tasks and reminders.' },
    icon: CalendarDays,
    size: { w: 288, h: 304 }, min: { w: 128, h: 128 }, max: { w: 640, h: 560 },
    config: [
      weekStart,
      toggle('weekNumbers', 'Kalenderwochen', 'Week numbers', false),
      toggle('appointments', 'Termine', 'Appointments', true),
      toggle('marks', 'Aufgaben und Erinnerungen', 'Tasks and reminders', true),
    ],
    load: () => import('../kinds/Calendar.svelte'),
  },
  {
    kind: 'countdown',
    name: { de: 'Countdown', en: 'Countdown' },
    description: { de: 'Tage bis zu einem Datum oder seit einem Datum.', en: 'Days until a date or since a date.' },
    icon: Hourglass,
    size: { w: 256, h: 160 }, min: { w: 120, h: 96 }, max: { w: 640, h: 480 },
    config: [
      { key: 'title', type: 'text', label: { de: 'Anlass', en: 'Occasion' }, default: '' },
      { key: 'date', type: 'date', label: { de: 'Datum', en: 'Date' }, default: '' },
      choice('style', styleLabel, [['days', 'Tage', 'Days'], ['units', 'Tage und Uhrzeit', 'Days and time'], ['dots', 'Punkte', 'Dots']]),
      surface,
    ],
    load: () => import('../kinds/Countdown.svelte'),
  },
  {
    kind: 'worldClock',
    name: { de: 'Weltzeit', en: 'World clock' },
    description: { de: 'Uhrzeiten an bis zu vier Orten.', en: 'The time in up to four places.' },
    icon: Globe,
    size: { w: 320, h: 192 }, min: { w: 152, h: 80 }, max: { w: 720, h: 560 },
    config: [
      { key: 'zone1', type: 'timezone', label: { de: 'Ort 1', en: 'Place 1' }, default: 'America/New_York' },
      { key: 'zone2', type: 'timezone', label: { de: 'Ort 2', en: 'Place 2' }, default: 'Europe/London' },
      { key: 'zone3', type: 'timezone', label: { de: 'Ort 3', en: 'Place 3' }, default: 'Asia/Tokyo' },
      { key: 'zone4', type: 'timezone', label: { de: 'Ort 4', en: 'Place 4' }, default: '' },
      choice('style', styleLabel, [['list', 'Liste', 'List'], ['dials', 'Zifferblätter', 'Dials']]),
      hour12,
      surface,
    ],
    load: () => import('../kinds/WorldClock.svelte'),
  },
  {
    kind: 'moon',
    name: { de: 'Mondphase', en: 'Moon phase' },
    description: { de: 'Der Mond von heute, berechnet und gezeichnet.', en: 'Tonight’s moon, computed and drawn.' },
    icon: MoonStar,
    size: { w: 208, h: 248 }, min: { w: 96, h: 96 }, max: { w: 560, h: 560 },
    config: [
      toggle('details', 'Phase und nächster Vollmond', 'Phase and next full moon', true),
      choice('hemisphere', { de: 'Halbkugel', en: 'Hemisphere' }, [['north', 'Nord', 'North'], ['south', 'Süd', 'South']]),
      surface,
    ],
    load: () => import('../kinds/Moon.svelte'),
  },
];
