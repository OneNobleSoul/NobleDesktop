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
export const HEAD_WEAR = ['none', 'party', 'santa', 'witch', 'crown', 'topHat', 'beanie', 'flower', 'headset', 'beret', 'propeller', 'pirate', 'graduate'] as const;
export type HeadWear = (typeof HEAD_WEAR)[number];
export const FACE_WEAR = ['none', 'glasses', 'sunglasses', 'hearts', 'monocle'] as const;
export type FaceWear = (typeof FACE_WEAR)[number];
export const NECK_WEAR = ['none', 'collar', 'bow', 'scarf', 'bandana', 'medal'] as const;
export type NeckWear = (typeof NECK_WEAR)[number];
export const BEDS = ['none', 'cushion', 'basket', 'box'] as const;
export type CompanionBed = (typeof BEDS)[number];
/** What is thrown for the animal. */
export const TOYS = ['yarn', 'tennis', 'mouse'] as const;
export type CompanionToy = (typeof TOYS)[number];
export const CURSOR_SHAPES = ['system', 'arrow', 'heart', 'star', 'paw', 'dot', 'crosshair', 'pixel', 'blade'] as const;
export type CursorShape = (typeof CURSOR_SHAPES)[number];
export type DockEdge = 'bottom' | 'left' | 'right' | 'top';
/** Which monitors have a dock. */
export type DockScreens = 'main' | 'all' | 'chosen';
export type FocusMode = 'pomodoro' | 'sprint' | 'deep';
export type GuardAction = 'nudge' | 'closeTab' | 'minimize';
export type NightMode = 'manual' | 'schedule' | 'sun';
export type TempUnit = 'celsius' | 'fahrenheit';
export const APPEARANCE_PARTS = ['wallpaper', 'palette', 'material', 'effects', 'companion', 'cursor', 'dock', 'widgets'] as const;
export type AppearancePart = (typeof APPEARANCE_PARTS)[number];
export const MODULES = [
  'wallpaper', 'widgets', 'dock', 'effects', 'companion', 'cursor', 'clipboard', 'shelf', 'mixer',
  'focus', 'guard', 'reminders', 'messages', 'nightLight', 'recorder', 'media',
  'island', 'quick', 'files', 'board', 'lyrics', 'notifications', 'downloads', 'calendar', 'workspaces', 'games',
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
export interface Companion { skin: string; name: string; behavior: CompanionBehavior; size: number; wear: Wear; bed: CompanionBed }
/** What the animal wears. The colour of cloth comes from the palette. */
export interface Wear { head: HeadWear; face: FaceWear; neck: NeckWear }
export type Who = 'first' | 'second';
/** A second animal. It belongs to the user and stays the same with every look. */
export interface SecondCompanion {
  enabled: boolean;
  /** It has a screen of its own. Otherwise it is always with the first one. */
  apart: boolean;
  /** Only with `apart`. While that one is not connected it is with the first animal. */
  monitor: number;
  look: Companion;
}
/** How the animal gets onto a monitor. The numbers belong to `hand`: the user has carried it there and let go. `who` was in the hand. */
export interface Arrival { side: 'left' | 'right' | 'hand'; x?: number; y?: number; vx?: number; vy?: number; who?: Who }
/** `second` is only for an animal that lives apart and was just put down. `guest`: a game fills the home of the second animal, so it is with the first one. */
export interface CompanionPlace { monitor: number; arrival: Arrival | null; second?: Arrival | null; guest?: boolean }
/** Something the user can do with it. */
export type CompanionAct = 'ball' | 'putAway' | 'treat' | 'laser' | 'nap';
export interface Cursor { shape: CursorShape; color: string; size: number }
export interface DockStyle { edge: DockEdge; iconSize: number; magnify: boolean; showClock: boolean }
export interface WidgetInstance {
  id: string;
  /** From the registry of the widgets, or `guest-<id>` for an installed one. */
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
/** `target` is a program, or `workspace:<id>`. */
export interface PinnedApp { id: string; name: string; target: string }
export interface MessageService { id: string; name: string; url: string; enabled: boolean }
export type HotkeyAction = 'palette' | 'clipboard' | 'shelf' | 'mixer' | 'focus' | 'nextLook' | 'hideAll' | 'quick' | 'board' | 'discreet' | 'screenText' | 'screenshot';

export const BESIDE_TILES = ['clock', 'music', 'mixer', 'messages', 'playtime'] as const;
export type BesideTile = (typeof BESIDE_TILES)[number];
/** `program` is a file name such as `discord.exe`, or `system` for the sounds of Windows. The volume is in percent, 0 to 100. */
export interface GameVolume { program: string; volume: number }
/** What is set while a game runs. Everything off or empty leaves things as they are. */
export interface GameProfile {
  /** Id of a game, or `any` for every game without a profile of its own. */
  game: string;
  /** Empty keeps the look. */
  lookId: string;
  /** Not read in the profile `any`, where `games.turbo` counts. */
  turbo: boolean;
  /** The night light pauses. */
  trueColors: boolean;
  discreet: boolean;
  volumes: GameVolume[];
}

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
  dock: {
    pinned: PinnedApp[]; hideTaskbar: boolean; autohide: boolean; reserve: boolean; showRunning: boolean;
    screens: DockScreens;
    /** For `chosen`: places in the monitor list, 0 is the main one. While none of them is connected, the main monitor has the dock. */
    monitors: number[];
    /** Each dock lists only the windows on its own monitor. */
    ownWindows: boolean;
  };
  /** The icons of Windows. The files stay where they are. */
  desktop: { hideIcons: boolean };
  /** Habits of the companion that stay the same with every look. */
  companion: {
    monitor: number; everywhere: boolean; climb: boolean; behind: boolean; awake: boolean; seasonal: boolean;
    /** Focus, water and habits are counted and bring new things to wear and to play with. */
    rewards: boolean;
    toy: CompanionToy;
    second: SecondCompanion;
  };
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
  startup: { autostart: boolean; startHidden: boolean; /** Asks GitHub for a new version once a day. */ checkUpdates: boolean };
  island: { hover: boolean; announce: boolean; quietWhenCovered: boolean };
  /** No folders means the personal folders of the user. */
  files: { folders: string[] };
  /** `compatible` means H.264 and AAC, so editing programs can open the file. */
  downloads: { folder: string; compatible: boolean };
  /** Own windows are missing in screenshots and shared screens. `auto` does that during a call. */
  discreet: { enabled: boolean; auto: boolean };
  /** Tag such as `de-DE`, or empty for the languages of Windows. */
  screenText: { language: string };
  /** No folder means `Pictures\NobleDesktop`. */
  screenshot: { folder: string; /** Dock, island and companion stay on the picture. */ keepOwn: boolean };
  calendar: { remindMin: number };
  games: {
    /** Programs that count as games besides the known ones, such as `game.exe`. */
    extra: string[];
    /** Ids of known games that do not count. */
    skip: string[];
    /** Turbo while a game runs. */
    turbo: boolean;
    /** Remind of a break after so many minutes, 0 is never. */
    breakMin: number;
    /** The companion wears a headset while a game runs. */
    headset: boolean;
    dpi: number; sens: number; sensGame: string;
    crosshairs: Crosshair[];
    /** Agents the dice leave out, and names it does not know yet. */
    agentsSkip: string[]; agentsExtra: string[];
    profiles: GameProfile[];
    /** The view for a second screen. `auto` opens it while a game fills a screen. */
    beside: { auto: boolean; monitor: number; tiles: BesideTile[] };
  };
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
/** As stored. The text is base64, `lib/snippets/store.ts` decodes it. Names in `fields` are replaced, all others stay in the text. */
export interface StoredSnippet { id: string; title: string; text64: string; keywords: string; fields: string[]; createdAt: number; updatedAt: number }

/** Collections reachable through `items_list`, `items_save` and `items_delete`. */
export interface Collections {
  tasks: Task;
  notes: Note;
  reminders: Reminder;
  reading: ReadingItem;
  shelf: ShelfItem;
  habits: Habit;
  snippets: StoredSnippet;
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
  /** Work areas as Windows and Chromium know them, in physical pixels: without a floating dock taken off. Same order as the monitors. */
  workAreas: Rect[];
  dataDir: string;
  /** True in the browser preview, where system features are simulated. */
  demo: boolean;
}
export interface AppWindow { hwnd: number; title: string; process: string; exe: string; appId: string; minimized: boolean; focused: boolean; /** Index of the monitor it is on. For a minimized window the one it returns to. */ monitor: number }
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
export interface BlockerState {
  active: string[];
  needsApply: boolean;
  /** The helper below Program Files is there, safe and new enough. */
  ready: boolean;
  /** Full path of the installed helper, also before it exists. Empty outside of Windows. */
  helper: string;
}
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
export type WindowsSettingsPage = 'network' | 'bluetooth' | 'sound' | 'display' | 'notifications' | 'privacyNotifications' | 'language';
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

// Own widgets, mirrored in crates/noble-core/src/guests.rs

export interface Size { w: number; h: number }
/** Options a widget from a file may declare. Like the ones of the built-in widgets, without pictures. */
export type GuestOption = { key: string; label: LocalText; when?: { key: string; value: string } } & (
  | { type: 'text' | 'date' | 'timezone'; default: string }
  | { type: 'toggle'; default: boolean }
  | { type: 'number'; default: number; min: number; max: number }
  | { type: 'choice'; default: string; options: { value: string; label: LocalText }[] }
  | { type: 'lines'; hint: LocalText; default: string }
);
export interface GuestWidget {
  id: string;
  /** `guest-` and the id. */
  kind: string;
  name: LocalText;
  description: LocalText;
  /** What the file says. Nobody has checked it. */
  author: string;
  version: string;
  size: Size; min: Size; max: Size;
  /** Whether it starts with the material of the look behind it. */
  surface: boolean;
  options: GuestOption[];
  /** 0 to 31, its page comes from `http://widget.w<slot>.localhost`. */
  slot: number;
  /** Grows with every installation, so frames load again. */
  revision: number;
  /** From a folder that is being tested, until the app ends. */
  linked: boolean;
  /** Why the file cannot be used. It can only be removed then. */
  broken: string | null;
}
/** Not supported below WebView2 152. `webview` is the version that is installed. */
export interface GuestList { supported: boolean; webview: string; widgets: GuestWidget[] }
/** Opened and checked, but not installed yet. `preview` is a data URL. */
export interface GuestOffer { token: string; widget: GuestWidget; preview: string | null; files: number; bytes: number; replaces: { version: string; author: string } | null }
export type GuestStop = 'silent' | 'flood' | 'left' | 'noStart';

// New version

export type UpdateStep = 'idle' | 'checking' | 'downloading' | 'starting';
export interface UpdateState {
  /** Newest version if it is newer than this one, otherwise empty. Without the v. */
  version: string;
  /** This app can install it by itself. */
  canInstall: boolean;
  /** Page of the release, or empty. */
  page: string;
  /** Last answer, 0 for never. */
  checkedAt: number;
  step: UpdateStep;
}

// Backup, mirrored in crates/noble-backup/src/model.rs

export const BACKUP_PARTS = ['settings', 'looks', 'notes', 'lists', 'snippets', 'boards', 'media', 'widgets', 'workspaces'] as const;
export type BackupPart = (typeof BACKUP_PARTS)[number];
/** `add` keeps what is here and newer, `replace` takes the parts from the file as they are. */
export type BackupMode = 'add' | 'replace';
export interface BackupPartInfo { id: BackupPart; items: number; /** Unpacked. */ bytes: number }
export type BackupNoteId =
  // Left out of the file
  | 'mediaMissing' | 'calendars'
  // Worth knowing before the import. `items` are names, or module ids for `modulesOn`.
  | 'services' | 'modulesOn' | 'weatherOn' | 'turboApps' | 'guardCloses' | 'secretsRecorded' | 'taskbarHidden' | 'iconsHidden' | 'pointerChanged' | 'widgets' | 'workspaces' | 'unknownParts' | 'damaged'
  // What the import could not take over
  | 'paths' | 'hotkeys' | 'monitors' | 'pictures' | 'kept';
/** `items` are at most 20 names, and can be empty. */
export interface BackupNote { id: BackupNoteId; count: number; items: string[] }
/** `pending`: a file was in use, so nothing has changed and the next start tries again. */
export interface BackupResult { ok: boolean; undone: boolean; pending: boolean; parts: BackupPartInfo[]; notes: BackupNote[] }
/** `undone`: that import was taken back, so this is the state from before that. */
export interface BackupUndo { importedAt: number; undone: boolean; bytes: number }
export interface BackupState {
  parts: BackupPartInfo[];
  /** Last backup, 0 for never. */
  lastAt: number;
  undo: BackupUndo | null;
  /** How the import ended with which the app has started. */
  result: BackupResult | null;
}
export interface BackupCreated { path: string; bytes: number; leftOut: BackupNote[] }
export interface BackupPreview { createdAt: number; version: string; parts: BackupPartInfo[]; leftOut: BackupNote[]; remarks: BackupNote[] }
export interface BackupProgress { stage: 'collect' | 'write' | 'check' | 'unpack'; /** Bytes. */ done: number; total: number }

// Discreet mode and text from the screen

/** `partly`: Windows refuses a window, so it stays hidden. */
export type DiscreetStatus = 'off' | 'on' | 'partly' | 'unsupported';
export type DiscreetReason = 'manual' | 'call' | 'game';
export interface DiscreetState {
  status: DiscreetStatus;
  reason: DiscreetReason | null;
  /** Program of the call, name of the game, or empty. */
  app: string;
  /** Labels of the windows that stay hidden. */
  hidden: string[];
  /** False on versions of Windows that leave a window out only most of the time. */
  proven: boolean;
}
/** PNG as data URL, at most 1280 pixels wide. */
export interface ScreenPicture { image: string; width: number; height: number }
export interface OcrLanguage { tag: string; name: string }
export type ScreenTextForm = 'lines' | 'table';
export interface ScreenTextResult {
  /** The form that was copied. */
  form: ScreenTextForm;
  lines: string;
  /** With tabs, or empty without columns. */
  table: string;
  /** Looks like a password, so it is not in the history. */
  secret: boolean;
  at: number;
}

// Screenshots

/** Picture of an editor window. `url` only works in that window. */
export interface ShotInfo { url: string; width: number; height: number; /** Scale of its monitor. */ scale: number }

// Text snippets

/** `secret`: marked as private, or it looks like a password. */
export interface ClipText { text: string; secret: boolean }
/** `ask` lets the backend come back with a question first, when a terminal would run the text at once. */
export type SnippetHow = 'ask' | 'always' | 'copy';
/** `app` is the process such as `cmd.exe`, only for `ask`. */
export interface SnippetPasted { outcome: 'pasted' | 'copied' | 'ask'; app: string }
/** `known` were there already, `skipped` are not usable. */
export interface SnippetsImported { added: number; known: number; skipped: number }

// Calendar, mirrored in crates/noble-core/src/calendar.rs

export const CALENDAR_PROBLEMS = [
  'address', 'insecure', 'offline', 'timeout', 'certificate', 'denied', 'missing', 'status', 'redirect', 'large', 'format', 'file', 'exists', 'limit',
] as const;
/** Empty when everything is fine. */
export type CalendarProblem = '' | (typeof CALENDAR_PROBLEMS)[number];
export interface CalendarInfo {
  id: string;
  name: string;
  /** `#rrggbb` */
  color: string;
  enabled: boolean;
  remind: boolean;
  kind: 'link' | 'file';
  /** Name of the host or the file. Never the whole link, it is like a password. */
  place: string;
  encrypted: boolean;
  /** Last good answer, 0 for never. */
  updatedAt: number;
  /** Of the last attempt. */
  problem: CalendarProblem;
  events: number;
  /** Appointments that could not be read completely. */
  skipped: number;
}
/** Exactly one of `link` and `path`. Empty for name and colour takes what fits. */
export interface CalendarDraft { link: string; path: string; name: string; color: string }
/** What stays out stays as it is. */
export type CalendarChange = Partial<Pick<CalendarInfo, 'name' | 'color' | 'enabled' | 'remind'> & { link: string }>;
export interface CalendarAdded { calendar: CalendarInfo | null; problem: CalendarProblem }
export interface Appointment {
  /** Only valid while the app runs. */
  id: string;
  /** Id of the calendar. */
  calendar: string;
  color: string;
  title: string;
  place: string;
  allDay: boolean;
  /** Local `YYYY-MM-DDTHH:MM`. */
  start: string;
  /** Exclusive. For a whole day it is midnight of the day after. */
  end: string;
  startAt: number;
  endAt: number;
  /** Such as `Zoom`, empty without a link to a meeting. */
  joinName: string;
  joinHost: string;
}
export interface DueAppointment { id: string; title: string; start: string; startAt: number; minutes: number; joinName: string }

// Games, mirrored in crates/noble-core/src/games.rs

/** A crosshair of VALORANT, as the game exports it. */
export interface Crosshair { id: string; name: string; code: string }
/** The id is a short name such as `valorant`, or the file name of a program the user has added. */
export interface Game { id: string; name: string }
export interface RunningGame extends Game { /** Unix milliseconds. */ since: number }
export interface PlayedDay { /** `YYYY-MM-DD` */ date: string; /** The longest first. */ games: (Game & { seconds: number })[] }
export interface GamesState {
  running: RunningGame | null;
  /** Key of the profile in force. */
  profile: string | null;
  /** Recognized without any setting. */
  known: Game[];
  /** Days with games from the last 90, the oldest first. */
  days: PlayedDay[];
}

/** The view for a second screen. `monitor` is where it is open. */
export interface BesideState { monitor: number | null; byHand: boolean }

// Rewards, mirrored in crates/noble-core/src/rewards.rs

/** `gained` and `fresh` are only filled in the event: what just came in, and the ids it has unlocked. */
export interface RewardsState { total: number; unlocks: { id: string; at: number }[]; gained: number; fresh: string[] }

// Workspaces, mirrored in crates/noble-core/src/workspaces.rs

export type WindowState = 'normal' | 'maximized' | 'minimized';
export interface WorkspaceWindow {
  /** `nth` counts the monitors with the same name. */
  monitor: { name: string; nth: number; index: number; primary: boolean };
  /** Fractions of the work area, 0..1. */
  x: number; y: number; w: number; h: number;
  state: WindowState;
}
export interface WorkspaceEntry {
  id: string;
  kind: 'app' | 'folder' | 'url';
  name: string;
  /** A program like in the dock, a folder, or a web address. */
  target: string;
  /** Parameters, only for an `.exe`. */
  args: string;
  /** The backend sets it, leave it as it is. */
  identity: string;
  /** Null only opens it. Always null for a web address. */
  window: WorkspaceWindow | null;
}
export interface Workspace {
  /** Empty for a new one. */
  id: string;
  name: string;
  entries: WorkspaceEntry[];
  /** Look to switch to, or empty. */
  look: string;
  hotkey: string;
  /** False for one from a file, until the user has allowed it. Only the backend changes it. */
  confirmed: boolean;
}
/** A window that is open right now. */
export interface WorkspaceDraftEntry extends WorkspaceEntry { title: string; minimized: boolean }
export type WorkspaceOutcome = 'moved' | 'started' | 'opened' | 'noWindow' | 'denied' | 'failed';
export interface WorkspaceState {
  /** Id of the one that is being set up, or empty. */
  running: string;
  /** Id of the one started last, or empty. */
  last: string;
  canUndo: boolean;
  results: { entry: string; name: string; outcome: WorkspaceOutcome }[];
}

export type FlyoutId = 'clipboard' | 'shelf' | 'mixer' | 'palette' | 'quick' | 'text' | 'desktop';
export type HubPage = 'looks' | 'wallpaper' | 'surface' | 'widgets' | 'companion' | 'dock' | 'focus' | 'notes' | 'board' | 'workspaces' | 'games' | 'downloads' | 'capture' | 'cleanup' | 'disk' | 'apps' | 'blocker' | 'settings' | 'about';
