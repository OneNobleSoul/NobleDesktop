// Turns open windows and pinned apps into the entries of the dock.
import type { AppWindow, PinnedApp, StartApp } from '$lib/types';

export interface DockApp {
  /** Stable key for the list. */
  key: string;
  name: string;
  /** What starts another instance and gives the icon. */
  target: string;
  windows: AppWindow[];
  pinned: PinnedApp | null;
}

/** Programs whose file name differs from the name people know. */
const ALIASES: Record<string, string> = {
  msedge: 'edge', winword: 'word', powerpnt: 'powerpoint', applicationframehost: '', olk: 'outlook', msteams: 'teams', onenoteim: 'onenote', whatsapproot: 'whatsapp',
};
/**
 * Apps that come with Windows: file names, a part of their id, and their names in German and English.
 * The names are ordinary words that other programs use as well, so only the whole name counts.
 */
const INBOX = new Map(
  [
    ['calculatorapp calculator', 'windowscalculator', 'rechner calculator'],
    ['notepad', 'windowsnotepad', 'editor notepad'],
    ['systemsettings', 'immersivecontrolpanel', 'einstellungen settings'],
    ['photos microsoftphotos', 'windowsphotos', 'fotos microsoftfotos photos microsoftphotos'],
    ['snippingtool screensketch', 'screensketch', 'snippingtool ausschneidenundskizzieren snipsketch'],
    ['microsoftmediaplayer', 'zunemusic', 'medienwiedergabe mediaplayer'],
    ['musicui', 'zunemusic', 'groovemusik groovemusic'],
    ['videoui', 'zunevideo', 'filmetv moviestv filmstv'],
    ['wmplayer', 'windowsmediaplayer', 'windowsmediaplayer windowsmediaplayerlegacy'],
    ['time', 'windowsalarms', 'uhr alarmuhr clock alarmsclock'],
    ['windowscamera', 'windowscamera', 'kamera camera'],
    ['hxoutlook', 'windowslivemail', 'mail'],
    ['hxcalendarappimm', 'windowslivecalendar', 'kalender calendar'],
    ['winstoreapp', 'windowsstore', 'microsoftstore store'],
    ['windowsterminal', 'windowsterminal', 'terminal windowsterminal'],
    ['mspaint', 'microsoftpaint', 'paint'],
    ['paintstudioview', 'microsoftmspaint', 'paint3d'],
    ['phoneexperiencehost yourphone', 'yourphone', 'smartphonelink phonelink ihrsmartphone yourphone'],
    ['microsoftnotes', 'stickynotes', 'kurznotizen stickynotes'],
    ['maps', 'windowsmaps', 'karten maps windowskarten windowsmaps'],
    ['microsoftmsnweather', 'bingweather', 'wetter msnwetter weather msnweather'],
    ['soundrec voicerecorder', 'soundrecorder', 'audiorekorder sprachrekorder soundrecorder voicerecorder'],
    ['todo', 'microsofttodos', 'microsofttodo todo'],
    ['xboxpcapp', 'gamingapp', 'xbox'],
    ['taskmgr', 'taskmgr', 'taskmanager'],
  ].flatMap(([files, id, names]) => files!.split(' ').map((file) => [file, { id: id!, names: names!.split(' ') }] as const)),
);
/** Words shared by many programs say nothing about which one it is. */
const GENERIC = new Set(['app', 'desktop', 'studio', 'microsoft', 'google', 'player', 'client', 'launcher', 'update', 'visual', 'windows', 'the']);

/** Entries of the start menu carry an id behind this prefix. For many classic programs it is a path. */
const APPS_FOLDER = /^shell:appsfolder\\/;
/** Path of a program. The start menu writes known folders like "Program Files" as an id in braces. */
const PROGRAM = /^(?:(\{[0-9a-f-]+\})|[a-z]:|\\)(\\.+\.exe)$/;

const fileName = (path: string): string => (path.split(/[\\/]/).pop() ?? path).replace(/\.(exe|lnk)$/i, '');
/** Keeps the plus sign, which is all that tells Notepad++ from Notepad. */
const squash = (text: string): string => text.toLowerCase().replace(/[^\p{L}\p{N}+]/gu, '');

/** A pinned workspace starts several programs and has no windows of its own. */
export const isWorkspace = (app: { target: string }): boolean => app.target.startsWith('workspace:');

/** Identifies the program of a window. */
export const windowKey = (w: AppWindow): string => (w.appId || w.exe || w.process).toLowerCase();

/** True when a start menu entry or pinned app belongs to the program of a window. */
export function belongs(app: { name: string; target: string }, w: AppWindow): boolean {
  if (isWorkspace(app)) return false;
  const target = app.target.toLowerCase().replace(APPS_FOLDER, '');
  // Both sides know the id of a store app, so nothing has to be guessed.
  if (w.appId && target.includes('!')) return target === w.appId.toLowerCase();
  const program = PROGRAM.exec(target);
  if (program && w.exe) {
    // Two different exe files are two programs, even when their names are alike.
    const exe = w.exe.toLowerCase();
    return program[1] ? exe.endsWith(program[2]!) : exe === target;
  }
  const process = squash(fileName(w.process || w.exe));
  const names = [app.name, fileName(app.target)];
  const inbox = INBOX.get(process);
  if (inbox) return names.some((n) => inbox.names.includes(squash(n))) || squash(target).includes(inbox.id);
  const known = ALIASES[process] ?? process;
  if (!known) return false;
  if (names.some((n) => squash(n) === known)) return true;
  return !GENERIC.has(known) && names.some((n) => n.toLowerCase().split(/[^\p{L}\p{N}+]+/u).includes(known));
}

/** Windows refuses to start the exe of a store app directly. */
const startTarget = (w: AppWindow): string => (w.appId ? `shell:AppsFolder\\${w.appId}` : w.exe);

function displayName(w: AppWindow, apps: StartApp[]): string {
  const known = apps.find((a) => belongs(a, w));
  if (known) return known.name;
  const stem = fileName(w.process || w.exe);
  return stem.charAt(0).toUpperCase() + stem.slice(1);
}

/**
 * Pinned apps come first in their own order, then other running programs in the order they appeared.
 * `order` holds that order between calls and is updated in place.
 */
export function buildApps(windows: AppWindow[], pinned: PinnedApp[], apps: StartApp[], showRunning: boolean, order: string[]): DockApp[] {
  const running = new Map<string, AppWindow[]>();
  for (const w of windows) {
    const list = running.get(windowKey(w));
    if (list) list.push(w);
    else running.set(windowKey(w), [w]);
  }
  for (const key of running.keys()) if (!order.includes(key)) order.push(key);
  for (let i = order.length - 1; i >= 0; i--) if (!running.has(order[i]!)) order.splice(i, 1);

  const out: DockApp[] = pinned.map((pin) => {
    const own: AppWindow[] = [];
    for (const [key, list] of running) {
      if (!belongs(pin, list[0]!)) continue;
      own.push(...list);
      running.delete(key);
    }
    return { key: `pin:${pin.id}`, name: pin.name, target: pin.target, windows: own, pinned: pin };
  });
  if (!showRunning) return out;
  for (const key of order) {
    const list = running.get(key);
    if (list) out.push({ key, name: displayName(list[0]!, apps), target: startTarget(list[0]!), windows: list, pinned: null });
  }
  return out;
}

export type ClickAction = { do: 'launch' } | { do: 'activate' | 'minimize'; hwnd: number };

/** One window toggles. With several, every click brings the next one to the front. */
export function clickAction(app: DockApp, focused: number | null): ClickAction {
  const list = app.windows;
  if (!list.length) return { do: 'launch' };
  // Sorted by handle, because the order of windows changes with every activation.
  const stable = [...list].sort((a, b) => a.hwnd - b.hwnd);
  const at = stable.findIndex((w) => w.hwnd === focused);
  if (at < 0) return { do: 'activate', hwnd: (list.find((w) => !w.minimized) ?? list[0]!).hwnd };
  if (stable.length === 1) return { do: 'minimize', hwnd: stable[0]!.hwnd };
  return { do: 'activate', hwnd: stable[(at + 1) % stable.length]!.hwnd };
}

/** Moves one entry of a list. Returns a new list. */
export function move<T>(list: readonly T[], from: number, to: number): T[] {
  const out = [...list];
  const [item] = out.splice(from, 1);
  if (item !== undefined) out.splice(Math.min(out.length, Math.max(0, to)), 0, item);
  return out;
}

export function pinFrom(app: DockApp, apps: StartApp[]): PinnedApp {
  // The start menu entry survives updates that move the exe.
  const entry = app.windows[0] && apps.find((a) => belongs(a, app.windows[0]!));
  return entry ? { id: entry.id, name: entry.name, target: entry.target } : { id: app.key, name: app.name, target: app.target };
}
