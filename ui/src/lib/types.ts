// Mirror of crates/noble-core/src/model.rs. Keep both files in step.

export type Language = 'auto' | 'de' | 'en';
export type Scheme = 'dark' | 'light';
export type WallpaperKind = 'scene' | 'image' | 'video' | 'color';
export type Fit = 'cover' | 'contain' | 'stretch' | 'center';
export const MATERIALS = [
  'clearGlass', 'frostedGlass', 'smokedGlass', 'tintedGlass', 'liquidGlass', 'prismGlass',
  'paper', 'brushedMetal', 'chrome', 'gold', 'carbon', 'flat',
] as const;
export type Material = (typeof MATERIALS)[number];
export type FontFamily = 'sans' | 'rounded' | 'serif' | 'mono' | 'pixel';
export const EFFECTS = [
  'none', 'rain', 'snow', 'fog', 'fireflies', 'sakura', 'leaves', 'stars', 'embers',
  'bubbles', 'confetti', 'dust', 'matrix',
] as const;
export type EffectKind = (typeof EFFECTS)[number];
export type CompanionBehavior = 'roam' | 'followMouse' | 'sleep';
export const CURSOR_SHAPES = ['system', 'arrow', 'heart', 'star', 'paw', 'dot', 'crosshair', 'pixel', 'blade'] as const;
export type CursorShape = (typeof CURSOR_SHAPES)[number];
export type DockEdge = 'bottom' | 'left' | 'right' | 'top';
export type FocusMode = 'pomodoro' | 'sprint' | 'deep';
export type GuardAction = 'nudge' | 'closeTab' | 'minimize';
export type NightMode = 'manual' | 'schedule' | 'sun';
export type TempUnit = 'celsius' | 'fahrenheit';
export const APPEARANCE_PARTS = ['wallpaper', 'palette', 'material', 'effects', 'companion', 'cursor', 'dock', 'widgets'] as const;
export type AppearancePart = (typeof APPEARANCE_PARTS)[number];
export const MODULES = [
  'wallpaper', 'widgets', 'dock', 'effects', 'companion', 'cursor', 'clipboard', 'shelf', 'mixer',
  'focus', 'guard', 'reminders', 'messages', 'nightLight', 'recorder', 'media',
  'island', 'quick', 'files', 'board', 'lyrics', 'notifications', 'downloads',
] as const;
export type ModuleId = (typeof MODULES)[number];

export interface Wallpaper {
  kind: WallpaperKind;
  scene: string;
  path: string;
  fit: Fit;
  speed: number;
  seed: number;
  dim: number;
  blur: number;
  parallax: boolean;
}
export interface Palette {
  scheme: Scheme;
  bg: string;
  surface: string;
  text: string;
  muted: string;
  accent: string;
  accent2: string;
}
export interface SurfaceStyle { material: Material; radius: number; opacity: number; font: FontFamily }
export interface Effects { kind: EffectKind; intensity: number; wind: number; followWeather: boolean }
export interface Companion { skin: string; name: string; behavior: CompanionBehavior; size: number }
export interface Cursor { shape: CursorShape; color: string; size: number }
export interface DockStyle { edge: DockEdge; iconSize: number; magnify: boolean; showClock: boolean }
export interface WidgetInstance {
  id: string;
  kind: string;
  monitor: number;
  /** Fraction of the work area, 0..1. */
  x: number;
  y: number;
  /** CSS pixels. */
  w: number;
  h: number;
  config: Record<string, unknown>;
}
export interface Appearance {
  wallpaper: Wallpaper;
  palette: Palette;
  surface: SurfaceStyle;
  effects: Effects;
  companion: Companion;
  cursor: Cursor;
  dock: DockStyle;
  widgets: WidgetInstance[];
}
export type LocalText = string | { de: string; en: string };
export interface Look {
  format: 1;
  id: string;
  name: LocalText;
  description: LocalText;
  author: string;
  tags: string[];
  appearance: Appearance;
  builtin: boolean;
}

export interface AutoLookRule { id: string; lookId: string; from: string; to: string; days: number[] }
export interface PinnedApp { id: string; name: string; target: string }
export interface MessageService { id: string; name: string; url: string; enabled: boolean }
export type HotkeyAction = 'palette' | 'clipboard' | 'shelf' | 'mixer' | 'focus' | 'nextLook' | 'hideAll' | 'quick' | 'board';

export interface Settings {
  version: number;
  onboarded: boolean;
  language: Language;
  modules: Record<ModuleId, boolean>;
  activeLook: string | null;
  appearance: Appearance;
  autoLook: { enabled: boolean; rules: AutoLookRule[] };
  performance: { wallpaperFps: number; renderScale: number; pauseOnFullscreen: boolean; pauseOnBattery: boolean; pauseWhenCovered: boolean };
  /** `reserve` keeps maximized windows off the strip of the dock. Without meaning while the dock hides itself. */
  dock: { pinned: PinnedApp[]; hideTaskbar: boolean; autohide: boolean; reserve: boolean; showRunning: boolean };
  /** The icons of Windows. The files stay where they are. */
  desktop: { hideIcons: boolean };
  clipboard: { maxEntries: number; retentionDays: number; excludedApps: string[]; skipSecrets: boolean; captureImages: boolean };
  focus: { workMin: number; breakMin: number; longBreakMin: number; rounds: number; sprintMin: number; sprintBreakMin: number; deepMin: number; sound: boolean };
  guard: { keywords: string[]; processes: string[]; action: GuardAction; graceSec: number; onlyDuringFocus: boolean };
  blocker: { domains: string[] };
  nightLight: { enabled: boolean; mode: NightMode; temperature: number; from: string; to: string };
  turbo: { highPerformancePlan: boolean; pauseVisuals: boolean; closeApps: string[]; autoFullscreen: boolean };
  weather: { enabled: boolean; label: string; lat: number; lon: number; unit: TempUnit };
  messages: MessageService[];
  hotkeys: Record<HotkeyAction, string>;
  recorder: { fps: number; systemAudio: boolean; microphone: boolean; folder: string };
  startup: { autostart: boolean; startHidden: boolean };
  island: { hover: boolean; announce: boolean; quietWhenCovered: boolean };
  /** No folders means the personal folders of the user. */
  files: { folders: string[] };
  /** `compatible` means H.264 and AAC, so editing programs can open the file. */
  downloads: { folder: string; compatible: boolean };
}

// Collections ---------------------------------------------------------------

export interface Task { id: string; title: string; done: boolean; due: string; order: number; createdAt: number; doneAt: number }
export const NOTE_STAGES = ['none', 'idea', 'doing', 'ready', 'done'] as const;
export type NoteStage = (typeof NOTE_STAGES)[number];
export interface Note {
  id: string; title: string; body: string; color: string; pinned: boolean; createdAt: number; updatedAt: number;
  /** Day in the week plan, `YYYY-MM-DD` or empty. */
  day: string;
  stage: NoteStage;
  /** Picture on top: `scene:<id>:<seed>`, `file:<path>` or empty. */
  cover: string;
}
/** Something to do every day. Drinking water is a habit with a goal of several times. */
export interface Habit {
  id: string; title: string;
  /** Name of a glyph, for example `heart` or `drop`. */
  icon: string;
  /** `#rrggbb`, or empty for the accent colour. */
  color: string;
  /** Times per day, at least 1. */
  goal: number;
  /** `YYYY-MM-DD` to the count of that day. */
  log: Record<string, number>;
  order: number; createdAt: number;
}
export type Repeat = 'none' | 'daily' | 'weekdays' | 'weekly' | 'monthly';
export interface Reminder { id: string; text: string; at: string; repeat: Repeat; enabled: boolean; lastFired: number }
export interface ReadingItem { id: string; title: string; url: string; read: boolean; createdAt: number }
export interface ShelfItem { id: string; name: string; path: string; isDir: boolean; size: number; addedAt: number; exists: boolean }
export type ClipKind = 'text' | 'link' | 'color' | 'code' | 'image' | 'files';
export interface ClipEntry {
  id: string; kind: ClipKind; text: string; image: string; width: number; height: number;
  sourceApp: string; pinned: boolean; createdAt: number;
}

/** Collections reachable through `items_list`, `items_save` and `items_delete`. */
export interface Collections {
  tasks: Task;
  notes: Note;
  reminders: Reminder;
  reading: ReadingItem;
  shelf: ShelfItem;
  habits: Habit;
}
export type CollectionName = keyof Collections;

// Runtime state, not persisted ----------------------------------------------

/** The work area is what is left for our own views: a dock that floats above other programs is taken off as well. */
export interface MonitorInfo { index: number; name: string; x: number; y: number; width: number; height: number; scale: number; primary: boolean; workX: number; workY: number; workWidth: number; workHeight: number }
export interface Env {
  platform: 'windows' | 'linux' | 'macos' | 'browser';
  version: string;
  osBuild: number;
  monitors: MonitorInfo[];
  dataDir: string;
  /** True in the browser preview, where system features are simulated. */
  demo: boolean;
}
export interface AppWindow { hwnd: number; title: string; process: string; exe: string; appId: string; minimized: boolean; focused: boolean }
export interface StartApp { id: string; name: string; target: string }
export interface AudioSession { id: string; name: string; process: string; exe: string; volume: number; muted: boolean; active: boolean }
export interface MicState { available: boolean; device: string; volume: number; muted: boolean }
export interface AudioState { available: boolean; device: string; volume: number; muted: boolean; sessions: AudioSession[]; mic: MicState }
/** A program is listening to a microphone, which usually means a call. `muted` counts every microphone in use. */
export interface CallState { active: boolean; name: string; exe: string; since: number; muted: boolean }
export interface MediaState { available: boolean; title: string; artist: string; album: string; app: string; playing: boolean; positionMs: number; durationMs: number; art: string }
export interface SystemStats {
  cpu: number;
  memUsed: number; memTotal: number;
  /** Bytes per second. */
  netUp: number; netDown: number;
  disks: { mount: string; label: string; used: number; total: number }[];
  battery: { present: boolean; percent: number; charging: boolean };
  uptimeSec: number;
  addresses: { adapter: string; ip: string; vpn: boolean }[];
}
export type FocusPhase = 'idle' | 'work' | 'break' | 'longBreak';
export interface FocusState { mode: FocusMode; phase: FocusPhase; running: boolean; endsAt: number; remainingMs: number; totalMs: number; round: number; rounds: number; completedToday: number; label: string }
export interface CleanupCategory { id: string; name: LocalText; detail: LocalText; bytes: number; files: number; recommended: boolean; needsAdmin: boolean }
export interface CleanupResult { freedBytes: number; removed: number; skipped: number }
export interface DiskNode { name: string; path: string; bytes: number; files: number; isDir: boolean; children: DiskNode[] }
export interface DiskProgress { job: string; files: number; bytes: number; current: string; done: boolean; error: string }
export interface InstalledApp { id: string; name: string; publisher: string; version: string; bytes: number; installedAt: string; exe: string; system: boolean }
/** Something on the desktop of the user. The name is the one Explorer shows. */
export interface DesktopItem { path: string; name: string; kind: 'program' | 'folder' | 'file' }
export interface BlockerState { active: string[]; needsApply: boolean }
export interface TurboState { on: boolean; plan: string }
export interface RestoreEntry { id: string; label: LocalText; detail: string; changedAt: number }
export interface GuardWarning { title: string; process: string; match: string; graceSec: number; action: GuardAction }
export interface UnreadState { id: string; name: string; count: number }
export interface Rect { x: number; y: number; w: number; h: number }
/** Top edges of visible windows on this monitor in CSS pixels, front to back. */
export interface Platform extends Rect { hwnd: number }

export type RadioKind = 'wifi' | 'bluetooth';
export interface QuickState {
  wifi: { available: boolean; on: boolean; name: string };
  bluetooth: { available: boolean; on: boolean };
  /** 0..1. Not available on most external displays without DDC. */
  brightness: { available: boolean; level: number };
}
export type PowerAction = 'lock' | 'sleep' | 'signOut' | 'restart' | 'shutdown';
export type WindowsSettingsPage = 'network' | 'bluetooth' | 'sound' | 'display' | 'notifications' | 'privacyNotifications';
export interface AppNotification { id: number; app: string; title: string; text: string; at: number; /** PNG as data URL, or empty. */ icon: string }
export interface NotificationState { access: 'unknown' | 'allowed' | 'denied' | 'unsupported'; items: AppNotification[] }

export const FILE_KINDS = ['folder', 'image', 'video', 'audio', 'document', 'other'] as const;
export type FileKind = (typeof FILE_KINDS)[number];
export interface FileHit { name: string; path: string; kind: FileKind; size: number; modifiedAt: number }
export interface FileIndexState { ready: boolean; scanning: boolean; /** Some files are missing because there was no more room. */ full: boolean; count: number; scannedAt: number; folders: string[] }

export const BOARD_PAPERS = ['glass', 'dark', 'white', 'blueprint', 'dots'] as const;
export type BoardPaper = (typeof BOARD_PAPERS)[number];
/** `file` is a name inside the picture folder of the boards. */
export interface BoardImage { file: string; width: number; height: number; source: string }
interface Placed { id: string; x: number; y: number }
export type BoardItem =
  | (Placed & { type: 'image'; w: number; h: number; file: string; source: string })
  | (Placed & { type: 'stroke'; /** x, y, pressure relative to the item, flat. */ points: number[]; color: string; size: number })
  | (Placed & { type: 'text' | 'sticky'; w: number; text: string; color: string; size: number })
  | (Placed & { type: 'rect' | 'ellipse' | 'arrow'; /** May be negative for arrows. */ w: number; h: number; color: string; size: number; filled: boolean });
export interface BoardInfo { id: string; name: string; paper: BoardPaper; createdAt: number; updatedAt: number; /** Small picture as data URL, or empty. */ preview: string }
export interface BoardDoc extends BoardInfo { view: { x: number; y: number; zoom: number }; /** Back to front. */ items: BoardItem[] }

export interface DownloadTools { /** Version, or empty when it is not installed. */ ytdlp: string; ffmpeg: boolean; winget: boolean }
export interface DownloadInfo {
  url: string; title: string; uploader: string; site: string; durationSec: number; live: boolean; audioOnly: boolean;
  /** Descending, empty when unknown. */ heights: number[];
  /** Those of `heights` that need no conversion for editing programs. */ h264Heights: number[];
}
export type DownloadQuality = 'best' | '2160' | '1440' | '1080' | '720' | 'audio';
export interface Download {
  id: string; url: string; title: string; quality: DownloadQuality;
  state: 'waiting' | 'running' | 'converting' | 'done' | 'failed' | 'cancelled';
  /** 0..1, stays 0 while converting without known progress. */ progress: number; bytesPerSec: number; /** 0 when unknown. */ etaSec: number;
  path: string; /** Code from `problems.ts` or a message of yt-dlp. */ error: string; startedAt: number;
}

export type FlyoutId = 'clipboard' | 'shelf' | 'mixer' | 'palette' | 'quick' | 'desktop';
export type HubPage = 'looks' | 'wallpaper' | 'surface' | 'widgets' | 'companion' | 'dock' | 'focus' | 'notes' | 'board' | 'downloads' | 'capture' | 'cleanup' | 'disk' | 'apps' | 'blocker' | 'settings' | 'about';
