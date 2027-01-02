// All live data of the widgets. Each constant is a hook that shares one subscription.
import { call, items, on } from '../../ipc';
import type { AudioState, ClipEntry, CollectionName, Collections, FocusState, GamesState, MediaState, SystemStats, UnreadState } from '../../types';
import { source } from './live.svelte';
import * as sample from './sample';

const collection = <K extends CollectionName>(kind: K, preview: () => Collections[K][]) =>
  source<Collections[K][]>({
    initial: [],
    load: () => items(kind).list(),
    listen: (_, reload) => items(kind).onChange(reload),
    sample: preview,
  });

export const useTasks = collection('tasks', sample.tasks);
export const useNotes = collection('notes', sample.notes);
export const useReminders = collection('reminders', sample.reminders);
export const useReading = collection('reading', sample.reading);
export const useShelf = collection('shelf', sample.shelf);
export const useHabits = collection('habits', sample.habits);
export const useSnippets = collection('snippets', () => []);

/** Enough for the longest list a widget can show. */
const CLIP_LIMIT = 40;
export const useClips = source<ClipEntry[]>({
  initial: [],
  load: () => call('clip_list', { query: '', limit: CLIP_LIMIT }),
  listen: (_, reload) => on('clipboard', reload),
  sample: sample.clips,
});

export const useAudio = source<AudioState>({
  initial: { available: false, device: '', volume: 0, muted: false, sessions: [], mic: { available: false, device: '', volume: 0, muted: false } },
  load: () => call('audio_state'),
  listen: (set) => on('audio', set),
  sample: sample.audio,
});

export const useFocus = source<FocusState>({
  initial: { mode: 'pomodoro', phase: 'idle', running: false, endsAt: 0, remainingMs: 0, totalMs: 0, round: 1, rounds: 4, completedToday: 0, label: '' },
  load: () => call('focus_state'),
  listen: (set) => on('focus', set),
  sample: sample.focus,
});

export const useGames = source<GamesState>({
  initial: { running: null, profile: null, known: [], days: [] },
  load: () => call('games_state'),
  listen: (set) => on('games', set),
  sample: sample.games,
});

export const useUnread = source<UnreadState[]>({
  initial: [],
  load: () => call('messages_unread'),
  listen: (set) => on('messages:unread', set),
  sample: sample.unread,
});

/** `at` is the moment the position was measured, so the progress can go on without events. */
export type MediaAt = MediaState & { at: number };
const measured = (media: MediaState): MediaAt => ({ ...media, at: Date.now() });
export const useMedia = source<MediaAt>({
  initial: measured({ available: false, title: '', artist: '', album: '', app: '', playing: false, positionMs: 0, durationMs: 0, art: '' }),
  load: async () => measured(await call('media_state')),
  listen: (set) => on('media', (media) => set(measured(media))),
  sample: () => measured(sample.media()),
});

export interface StatsHistory { now: SystemStats | null; cpu: number[]; down: number[]; up: number[] }
/** Two minutes at one sample every two seconds. */
export const HISTORY = 60;
let history: StatsHistory = { now: null, cpu: [], down: [], up: [] };
const push = (list: number[], value: number): number[] => [...list.slice(1 - HISTORY), value];
const extend = (now: SystemStats): StatsHistory =>
  (history = { now, cpu: push(history.cpu, now.cpu), down: push(history.down, now.netDown), up: push(history.up, now.netUp) });

export const useStats = source<StatsHistory>({
  initial: history,
  load: async () => extend(await call('stats_get')),
  listen: (set) => on('stats', (now) => set(extend(now))),
  sample: sample.stats,
});

/** True while nobody can see the widgets, for example behind a game. */
export const usePaused = source<boolean>({
  initial: false,
  load: async () => document.hidden,
  listen: (set) => {
    let behind = false;
    const report = () => set(behind || document.hidden);
    const off = on('visuals:paused', (paused) => {
      behind = paused;
      report();
    });
    document.addEventListener('visibilitychange', report);
    return () => {
      document.removeEventListener('visibilitychange', report);
      off();
    };
  },
  sample: () => true,
});

/** `url` is empty in previews. */
export interface BoardPicture { id: string; url: string; ratio: number; board: string }
export const MAX_PICTURES = 10;
/** A board saves itself while someone draws. The widget follows once the pen rests. */
const REST_MS = 3000;

async function loadPictures(): Promise<BoardPicture[]> {
  const boards = [...(await call('board_list'))].sort((a, b) => b.updatedAt - a.updatedAt);
  const pictures = new Map<string, BoardPicture>();
  for (const { id, name } of boards) {
    if (pictures.size >= MAX_PICTURES) break;
    // One damaged board must not hide the others. The page of the boards reports it.
    const items = await call('board_load', { id }).then((doc) => doc.items, () => []);
    for (const item of [...items].reverse()) {
      if (item.type !== 'image' || pictures.has(item.file) || pictures.size >= MAX_PICTURES) continue;
      const url = await call('board_image_url', { file: item.file }).catch(() => '');
      if (url) pictures.set(item.file, { id: item.file, url, ratio: item.w / item.h, board: name });
    }
  }
  if (pictures.size) return [...pictures.values()];
  return boards.filter((b) => b.preview).slice(0, MAX_PICTURES).map((b) => ({ id: b.id, url: b.preview, ratio: 1.5, board: b.name }));
}

/** Newest pictures of the boards, or small views of the boards while they hold no pictures. */
export const useBoardPictures = source<BoardPicture[]>({
  initial: [],
  load: loadPictures,
  listen: (_, reload) => {
    let timer: ReturnType<typeof setTimeout> | undefined;
    const off = on('boards', () => {
      clearTimeout(timer);
      timer = setTimeout(reload, REST_MS);
    });
    return () => {
      clearTimeout(timer);
      off();
    };
  },
  sample: sample.pictures,
});
