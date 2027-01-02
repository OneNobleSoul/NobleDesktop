// Content of the previews in the gallery and the hub. No real notes or copies show up there.
import { locale } from '../../state/i18n.svelte';
import type { AudioState, ClipEntry, FocusState, GamesState, Habit, MediaState, Note, ReadingItem, Reminder, ShelfItem, SystemStats, Task, UnreadState } from '../../types';
import { addDays, isoDay } from './calendar';
import { WATER, WATER_COLOR, WATER_GOAL } from './habits';
import type { BoardPicture, StatsHistory } from './sources';

const GB = 1024 ** 3;
const MB = 1024 ** 2;
const pick = (de: string, en: string): string => (locale.current === 'de' ? de : en);
const today = (): string => isoDay(new Date());

export const tasks = (): Task[] =>
  [
    [pick('Fahrrad zur Werkstatt', 'Take the bike to the shop'), false, today()],
    [pick('Mia zurückrufen', 'Call Mia back'), true, today()],
    [pick('Pflanzen gießen', 'Water the plants'), false, ''],
  ].map(([title, done, due], order) => ({ id: `t${order}`, title: title as string, done: done as boolean, due: due as string, order, createdAt: 0, doneAt: 0 }));

export const notes = (): Note[] => [
  {
    id: 'n', title: pick('Wochenende', 'Weekend'), color: '', pinned: true, createdAt: 0, updatedAt: 0, day: '', stage: 'none', cover: '',
    body: pick('Wanderung um den See\n\n- [x] Route laden\n- [ ] Thermoskanne\n- [ ] **Karten** einpacken', 'Hike around the lake\n\n- [x] Download route\n- [ ] Thermos\n- [ ] Pack the **cards**'),
  },
];

export const reminders = (): Reminder[] => [
  { id: 'r1', text: pick('Zahnarzt', 'Dentist'), at: `${today()}T15:30`, repeat: 'none', enabled: true, lastFired: 0 },
  { id: 'r2', text: pick('Wäsche aufhängen', 'Hang up the laundry'), at: `${today()}T18:00`, repeat: 'weekly', enabled: true, lastFired: 0 },
];

export const reading = (): ReadingItem[] => [
  { id: 'l1', title: 'The Book of Shaders', url: 'https://thebookofshaders.com/', read: false, createdAt: 2 },
  { id: 'l2', title: 'Every Layout', url: 'https://every-layout.dev/', read: false, createdAt: 1 },
];

export const shelf = (): ShelfItem[] =>
  [pick('Entwurf.pdf', 'Draft.pdf'), pick('Fotos', 'Photos'), 'skizze.png'].map((name, i) => ({ id: name, name, path: name, isDir: i === 1, size: 2 * MB, addedAt: i, exists: true }));

export const clips = (): ClipEntry[] =>
  (
    [
      ['text', pick('Treffen wir uns um 18 Uhr?', 'Shall we meet at 6?')],
      ['color', '#f2a65a'],
      ['link', 'https://svelte.dev/docs'],
      ['code', 'cargo test --workspace'],
    ] as const
  ).map(([kind, text], i) => ({ id: String(i), kind, text, image: '', width: 0, height: 0, sourceApp: '', pinned: i === 2, createdAt: Date.now() - i * 4e5 }));

export const audio = (): AudioState => ({
  available: true, device: pick('Lautsprecher', 'Speakers'), volume: 0.62, muted: false, mic: { available: true, device: '', volume: 0.8, muted: false },
  sessions: [
    { id: 'a', name: pick('Musik', 'Music'), process: '', exe: '', volume: 0.8, muted: false, active: true },
    { id: 'b', name: 'Browser', process: '', exe: '', volume: 0.45, muted: false, active: true },
  ],
});

export const focus = (): FocusState => ({
  mode: 'pomodoro', phase: 'work', running: false, endsAt: 0, remainingMs: 1_094_000, totalMs: 1_500_000, round: 2, rounds: 4, completedToday: 3, label: '',
});

export const unread = (): UnreadState[] => [{ id: 'whatsapp', name: 'WhatsApp', count: 2 }, { id: 'telegram', name: 'Telegram', count: 0 }];

export const media = (): MediaState => ({
  available: true, title: pick('Nachtzug', 'Night Train'), artist: pick('Leise Städte', 'Quiet Cities'), album: '', app: '', playing: false, positionMs: 74_000, durationMs: 213_000, art: '',
});

/** The counts belong to today, yesterday and so on. */
const habit = (id: string, title: string, icon: string, color: string, goal: number, counts: number[], order = 0): Habit => ({
  id, title, icon, color, goal, order, createdAt: 0, log: Object.fromEntries(counts.map((count, i) => [isoDay(addDays(new Date(), -i)), count])),
});
export const habits = (): Habit[] => [
  habit(WATER, pick('Wasser trinken', 'Drink water'), 'drop', WATER_COLOR, WATER_GOAL, [5, 8, 8, 6, 8, 8, 8], 1),
  habit('walk', pick('Spazieren', 'Take a walk'), 'steps', '#f0a35e', 1, [1, 1, 1, 0, 1, 1], 2),
  habit('read', pick('Lesen', 'Read'), 'book', '#a48bf5', 1, [0, 1, 1, 1, 1, 0, 1], 3),
];

export const pictures = (): BoardPicture[] =>
  [1.5, 0.75, 1.3, 0.8, 1, 1.6, 0.7, 1.2, 1.4, 0.9].map((ratio, i) => ({ id: String(i), url: '', ratio, board: pick('Neue Wohnung', 'New flat') }));

const wave = (i: number, a: number, b: number): number => (Math.sin(i / a) + Math.sin(i / b) + 2) / 4;

export function stats(): StatsHistory {
  const steps = Array.from({ length: 60 }, (_, i) => i);
  const cpu = steps.map((i) => 0.08 + wave(i, 5, 2.3) * 0.4);
  const down = steps.map((i) => wave(i, 7, 3) ** 2 * 9 * MB);
  const up = steps.map((i) => wave(i, 4, 9) ** 2 * 2 * MB);
  const now: SystemStats = {
    cpu: cpu.at(-1)!, memUsed: 7.4 * GB, memTotal: 16 * GB, netUp: up.at(-1)!, netDown: down.at(-1)!,
    disks: [
      { mount: 'C:', label: 'System', used: 312 * GB, total: 476 * GB },
      { mount: 'D:', label: pick('Daten', 'Data'), used: 890 * GB, total: 1863 * GB },
    ],
    battery: { present: true, percent: 78, charging: false }, uptimeSec: 18_400,
    addresses: [{ adapter: 'Ethernet', ip: '192.0.2.24', vpn: false }, { adapter: 'WireGuard', ip: '198.51.100.7', vpn: true }],
  };
  return { now, cpu, down, up };
}

export function games(): GamesState {
  const valorant = { id: 'valorant', name: 'VALORANT' };
  const roblox = { id: 'roblox', name: 'Roblox' };
  const days = [95, 0, 130, 45, 0, 160, 84].map((minutes, i) => ({
    date: isoDay(addDays(new Date(), i - 6)),
    games: [{ ...valorant, seconds: minutes * 60 }, { ...roblox, seconds: i % 3 === 2 ? 40 * 60 : 0 }].filter((g) => g.seconds > 0),
  }));
  return { running: null, profile: null, known: [valorant, roblox], days: days.filter((day) => day.games.length > 0) };
}
