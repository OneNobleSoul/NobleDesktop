// The only place where the UI talks to the backend.
// `Commands` maps every command to its arguments and result. The Rust side lives in
// src-tauri/src/commands, the browser simulation in mock.ts.

import type {
  AppearancePart, Appointment, AppWindow, Arrival, AudioState, BackupCreated, BackupMode, BackupPart, BackupPreview,
  BackupProgress, BackupState, BesideState, BlockerState, BoardDoc, BoardImage, BoardInfo, CalendarAdded, CalendarChange,
  CalendarDraft, CalendarInfo, CallState, CleanupCategory, CleanupResult, ClipEntry, ClipText, CollectionName, Collections, CompanionAct, CompanionPlace, DesktopItem, DiscreetState,
  DiskNode, DiskProgress, Download, DownloadInfo, DownloadQuality, DownloadTools, DueAppointment, Env, FileHit,
  FileIndexState, FileKind, FlyoutId, FocusMode, FocusState, GuardWarning, GamesState, GuestList, GuestOffer, GuestStop,
  GuestWidget, HubPage, InstalledApp, Look, MediaState, NotificationState, OcrLanguage, Platform, PowerAction,
  QuickState, RadioKind, Rect, RestoreEntry, RewardsState, ScreenPicture, ScreenTextResult, Settings, ShotInfo, SnippetHow,
  SnippetPasted, SnippetsImported, StartApp, SystemStats, TurboState, UnreadState, UpdateState, Who, WindowsSettingsPage,
  Workspace, WorkspaceDraftEntry, WorkspaceState,
} from './types';

type None = Record<string, never>;

export type DeepPartial<T> = T extends unknown[] ? T : T extends object ? { [K in keyof T]?: DeepPartial<T[K]> | null } : T;

export interface Commands {
  // Settings. A patch is a JSON merge patch (RFC 7396): arrays are replaced as a whole.
  get_settings: [None, Settings];
  patch_settings: [{ patch: DeepPartial<Settings> }, Settings];
  reset_settings: [None, Settings];
  get_env: [None, Env];

  // Looks
  list_looks: [None, Look[]];
  apply_look: [{ id: string; keep: AppearancePart[] }, Settings];
  /** Goes back to the appearance before the last look change. */
  undo_look: [None, Settings];
  save_look: [{ look: Look }, Look];
  delete_look: [{ id: string }, void];
  /** Opens a save dialog. Resolves to the path, or null when cancelled. */
  export_look: [{ id: string }, string | null];
  /** Opens a file dialog. Resolves to null when cancelled. */
  import_look: [None, Look | null];

  // Collections
  items_list: [{ kind: CollectionName }, Collections[CollectionName][]];
  items_save: [{ kind: CollectionName; item: Partial<Collections[CollectionName]> }, Collections[CollectionName]];
  items_delete: [{ kind: CollectionName; id: string }, void];

  // Clipboard history
  clip_list: [{ query: string; limit: number }, ClipEntry[]];
  /** Copies a password or token. The history does not record it. */
  copy_secret: [{ text: string }, void];
  clip_copy: [{ id: string }, void];
  /** Copies, hides the flyout and sends Ctrl+V to the previously focused window. */
  clip_paste: [{ id: string }, void];
  clip_pin: [{ id: string; pinned: boolean }, void];
  clip_delete: [{ id: string }, void];
  clip_clear: [{ keepPinned: boolean }, void];
  /** PNG as data URL. */
  clip_image: [{ id: string }, string];

  // Text snippets. Inserting works only from a flyout, a file only from the hub.
  /** Text in the clipboard, null without one. */
  snippet_clipboard: [None, ClipText | null];
  /** Inserts a filled text into the window that had the keyboard before, or copies it. No history keeps it. */
  snippet_paste: [{ text: string; how: SnippetHow }, SnippetPasted];
  /** Opens a save dialog. Null when cancelled. */
  snippets_export: [None, string | null];
  /** Opens a file dialog. Null when cancelled. */
  snippets_import: [None, SnippetsImported | null];

  // File shelf
  shelf_add: [{ paths: string[] }, void];
  shelf_open: [{ id: string }, void];
  shelf_reveal: [{ id: string }, void];
  /** Starts a native drag of the file out of the window. */
  shelf_drag: [{ ids: string[] }, void];

  // Windows and apps
  windows_list: [None, AppWindow[]];
  window_activate: [{ hwnd: number }, void];
  window_minimize: [{ hwnd: number }, void];
  window_close: [{ hwnd: number }, void];
  apps_list: [None, StartApp[]];
  /** A program, or `workspace:<id>`. */
  app_launch: [{ target: string }, void];
  /** Icon of an exe, lnk or shell target as PNG data URL. Empty string when there is none, as for a workspace. */
  app_icon: [{ target: string }, string];
  /** What lies on the desktop: folders, programs, files, each by name. At most 500. */
  desktop_items: [None, DesktopItem[]];
  recycle_bin_open: [None, void];

  // Audio and media
  audio_state: [None, AudioState];
  audio_set_master: [{ volume?: number; muted?: boolean }, void];
  audio_set_session: [{ id: string; volume?: number; muted?: boolean }, void];
  media_state: [None, MediaState];
  media_control: [{ action: 'playPause' | 'next' | 'previous' }, void];
  media_seek: [{ positionMs: number }, void];
  /** The microphone Windows uses for calls. Programs can use another one. */
  mic_set: [{ volume?: number; muted?: boolean }, void];
  call_state: [None, CallState];
  /** Mutes every microphone, or opens the ones this has muted. */
  call_mute: [{ muted: boolean }, void];

  // Quick settings
  quick_state: [None, QuickState];
  radio_set: [{ kind: RadioKind; on: boolean }, void];
  brightness_set: [{ level: number }, void];
  power_action: [{ action: PowerAction }, void];
  /** Shows the hidden taskbar for a few seconds, to reach the icons next to its clock. */
  taskbar_peek: [None, void];
  open_windows_settings: [{ page: WindowsSettingsPage }, void];
  notifications_state: [None, NotificationState];
  /** Asks Windows for permission. */
  notifications_request: [None, NotificationState];
  /** Removes them from Windows as well. Null means all. */
  notifications_clear: [{ ids: number[] | null }, void];

  // File search. Only names are read, and nothing leaves the PC.
  files_search: [{ query: string; /** Null means every kind. */ kind: FileKind | null; limit: number }, FileHit[]];
  files_state: [None, FileIndexState];
  files_rescan: [None, void];
  /** Opens a file or folder with its default program. */
  file_open: [{ path: string }, void];

  // Mood boards
  board_list: [None, BoardInfo[]];
  board_load: [{ id: string }, BoardDoc];
  /** Creates the board when the id is empty. */
  board_save: [{ doc: BoardDoc }, BoardInfo];
  board_delete: [{ id: string }, void];
  /** Pictures that arrived from the web window. Every picture is returned only once. */
  board_inbox: [None, BoardImage[]];
  /** Copies a picture into the folder of the boards. `data` is a data URL. */
  board_image_add: [{ path?: string; data?: string; source: string }, BoardImage];
  /** Address a webview can load. */
  board_image_url: [{ file: string }, string];
  /** Opens a save dialog. Null when cancelled. */
  board_image_save: [{ file: string; name: string }, string | null];
  board_image_copy: [{ file: string }, void];
  /** Removes the background on this PC and returns a new picture. */
  board_image_cutout: [{ file: string }, BoardImage];
  /** Twice the size, sharpened. Returns a new picture. */
  board_image_enlarge: [{ file: string }, BoardImage];
  /** Saves a picture of the whole board (PNG as data URL) through a dialog. */
  board_export: [{ name: string; data: string }, string | null];
  /** Opens a separate window with a web page. Pictures from there land in the inbox. */
  web_open: [{ url: string }, void];

  // Downloads with yt-dlp, which the user installs separately
  dl_tools: [None, DownloadTools];
  /** Starts the installation with winget in a visible console window. */
  dl_install: [None, void];
  dl_probe: [{ url: string }, DownloadInfo];
  dl_start: [{ info: DownloadInfo; quality: DownloadQuality }, Download];
  dl_cancel: [{ id: string }, void];
  dl_list: [None, Download[]];
  /** Removes finished entries from the list. The files stay. */
  dl_clear: [None, void];

  // Workspaces. Everything but starting and undoing works only from the hub.
  workspaces_list: [None, Workspace[]];
  /** The windows that are open now, front to back. Stores nothing. */
  workspace_capture: [None, WorkspaceDraftEntry[]];
  /** Creates the workspace when the id is empty. Limits: 20 workspaces, 30 entries. */
  workspace_save: [{ workspace: Workspace }, Workspace];
  /** The user has seen what a workspace from a file starts, and allows it. */
  workspace_confirm: [{ id: string }, Workspace];
  workspace_remove: [{ id: string }, void];
  /** Returns at once, the rest arrives as `workspace:state`. Rejects with `unconfirmed` and opens the hub when it is not confirmed. */
  workspace_start: [{ id: string }, void];
  /** Puts the windows and the look back. Programs stay open. */
  workspace_undo: [None, void];
  workspace_state: [None, WorkspaceState];

  // Games
  games_state: [None, GamesState];
  /** Programs with a window in lower case, such as `game.exe`. Hub only. */
  games_programs: [None, string[]];
  /** Deletes the playtime of all games. Hub only. */
  games_forget: [None, void];
  /** The view for a second screen. Only from the hub and from the view. */
  beside_state: [None, BesideState];
  /** Opens or closes it within half a second. The event `beside` tells when. */
  beside_show: [{ on: boolean }, void];

  // Calendars. Changes work only from the hub.
  calendar_list: [None, CalendarInfo[]];
  /** Reads the calendar first and stores it only when that works. Otherwise `problem` says why. */
  calendar_add: [{ draft: CalendarDraft }, CalendarAdded];
  /** A new link is checked like in `calendar_add`. */
  calendar_update: [{ id: string; change: CalendarChange }, CalendarAdded];
  calendar_remove: [{ id: string }, void];
  /** All calendars, or one. At most once in 10 seconds per calendar. */
  calendar_refresh: [{ id?: string }, CalendarInfo[]];
  /** Days as `YYYY-MM-DD`, `to` is exclusive, at most 62 days. Sorted by start, whole days first. */
  calendar_events: [{ from: string; to: string }, Appointment[]];
  /** Opens the link of the meeting. */
  appointment_join: [{ id: string }, void];

  // Own widgets. Changes work only from the hub.
  list_guests: [None, GuestList];
  /** Checks a file or folder and installs nothing. Without a path it asks for one. Null when cancelled. */
  open_guest: [{ path?: string; folder?: boolean }, GuestOffer | null];
  /** Installs the widget that was shown. */
  install_guest: [{ token: string }, GuestWidget];
  /** Reads the folder of a linked widget again. */
  reload_guest: [{ id: string }, GuestWidget];
  /** Also deletes what it has stored. Its places on the desk are up to the UI. */
  remove_guest: [{ id: string }, void];
  /** Opens a save dialog. Null when cancelled. */
  export_guest: [{ id: string }, string | null];
  /** Data URL. */
  guest_preview: [{ id: string }, string | null];
  /** What the widget has stored, null when that is nothing. */
  guest_data: [{ id: string }, unknown];
  /** At most 16 KB as JSON. `instance` is the place on the desk that has changed it. */
  save_guest_data: [{ id: string; instance: string; value: unknown }, void];
  /** For the log. */
  guest_stopped: [{ id: string; reason: GuestStop }, void];

  // Discreet mode and text from the screen
  discreet_state: [None, DiscreetState];
  discreet_set: [{ on: boolean }, DiscreetState];
  /** What others see of this monitor right now. Hub only, at most once a second. */
  discreet_preview: [None, ScreenPicture];
  /** Lets the user select an area, then copies the text in it. A second call cancels. */
  screen_text: [None, void];
  /** Empty when Windows can read no language. */
  screen_text_languages: [None, OcrLanguage[]];
  /** Forgotten after ten minutes. */
  screen_text_last: [None, ScreenTextResult | null];
  /** Copies the text after the user has edited it, 1 to 200000 characters. */
  screen_text_copy: [{ text: string }, void];

  // Screenshots
  /** Lets the user select an area and opens the editor. Cancels a selection that is open. */
  screenshot: [None, void];
  // The next four only work in an editor window and mean its own picture.
  shot_open: [None, ShotInfo];
  /** PNG. Replaces the clipboard, no history keeps it. */
  shot_copy: [Uint8Array, void];
  /** PNG. Answers with the path of the file. */
  shot_save: [Uint8Array, string];
  /** Whether something would be lost with the window. Also the answer to `shot:ask`. `stays`: the user keeps the
   *  picture open, so the app does not end either. */
  shot_unsaved: [{ on: boolean; stays: boolean }, void];

  // System
  stats_get: [None, SystemStats];
  focus_state: [None, FocusState];
  focus_start: [{ mode: FocusMode; label: string }, FocusState];
  focus_toggle: [None, FocusState];
  focus_skip: [None, FocusState];
  focus_stop: [None, FocusState];
  guard_dismiss: [{ minutes: number }, void];
  blocker_state: [None, BlockerState];
  /** Writes the hosts file. Windows asks for administrator rights. */
  blocker_apply: [{ domains: string[] }, BlockerState];
  turbo_state: [None, TurboState];
  turbo_set: [{ on: boolean }, TurboState];

  // Cleanup, disk usage, installed apps
  cleanup_scan: [None, CleanupCategory[]];
  cleanup_run: [{ ids: string[] }, CleanupResult];
  /** Starts a scan and returns the job id. Progress arrives as `disk:progress`. */
  disk_scan: [{ path: string }, string];
  disk_cancel: [{ job: string }, void];
  /** Children are limited to the largest entries, the rest is summed up as `…`. */
  disk_node: [{ job: string; path: string }, DiskNode];
  apps_installed: [None, InstalledApp[]];
  app_uninstall: [{ id: string }, void];

  // Messages
  messages_open: [{ id: string }, void];
  messages_unread: [None, UnreadState[]];

  // Recorder. Chunks are base64.
  rec_begin: [{ extension: 'webm' | 'mp4' }, string];
  rec_chunk: [{ id: string; data: string }, void];
  rec_end: [{ id: string; discard: boolean }, string];

  // Shell
  pick_file: [{ kind: 'image' | 'video' | 'folder' | 'any' }, string | null];
  /** Data URL or asset URL a webview can load. */
  file_url: [{ path: string }, string];
  open_url: [{ url: string }, void];
  reveal_path: [{ path: string }, void];
  /** The tab is an id from the page. Without one the page opens the way it was left. */
  open_hub: [{ page: HubPage | null; tab?: string }, void];
  /** The hub was asked to close, but something is not saved. Otherwise the app removes the window after four seconds. */
  hub_stays: [None, void];
  flyout_toggle: [{ id: FlyoutId }, void];
  flyout_hide: [None, void];
  open_recorder: [None, void];
  /** Areas of the calling window that accept the mouse. Everything else is click-through. */
  set_hit_regions: [{ regions: Rect[] }, void];

  // Companion. Every monitor has an overlay, and a den if the animal lives behind the windows. One of them has the animal.
  companion_place: [None, CompanionPlace];
  /** It has walked off the screen of this overlay. False when it cannot go there and has to come back. */
  companion_go: [{ to: number; arrival: Arrival }, boolean];
  /** Shows it on another monitor while it is carried over the border, in CSS pixels of that one. Null ends that. */
  companion_carry: [{ to: number; at: { x: number; y: number; who?: Who } | null }, void];
  companion_do: [{ act: CompanionAct }, void];
  /** The user has put it to bed, or it was woken. */
  companion_nap: [{ on: boolean }, void];
  /** Puts a den in front of all programs for a while. */
  companion_front: [{ on: boolean }, void];
  /** What focus, water and habits have brought so far. */
  rewards_state: [None, RewardsState];
  /** Gives the keyboard to the calling desk window or the island. A click does not do that there. */
  focus_window: [None, void];
  /** Dock only: visible size, so the window and the reserved screen edge fit. */
  dock_resize: [{ width: number; height: number }, void];
  set_edit_mode: [{ on: boolean }, void];
  /** Global hotkeys rest while the user records a new one. */
  hotkeys_pause: [{ on: boolean }, void];
  /** Combinations in the settings that another program holds, so they do nothing. */
  hotkeys_taken: [None, string[]];

  // Restore
  restore_list: [None, RestoreEntry[]];
  /** Puts back everything NobleDesktop changed in Windows. */
  restore_all: [None, RestoreEntry[]];

  // Backup. Only from the hub. An import and its undo restart the app.
  backup_state: [None, BackupState];
  /** Opens a save dialog. Null when cancelled. */
  backup_create: [{ parts: BackupPart[] }, BackupCreated | null];
  /** Opens a file dialog and checks the file. Null when cancelled. It stays open until `backup_close`. */
  backup_open: [None, BackupPreview | null];
  /** Takes over parts of the open file. */
  backup_import: [{ parts: BackupPart[]; mode: BackupMode }, void];
  backup_close: [None, void];
  /** Stops what is running, which then rejects with `cancelled`. */
  backup_cancel: [None, void];
  backup_undo: [None, void];
  backup_undo_delete: [None, void];

  // New version and error report
  /** What is known already. Never asks the network. */
  update_state: [None, UpdateState];
  /** Asks GitHub now. */
  update_check: [None, UpdateState];
  /** Downloads and checks the setup, then closes the app and starts it. */
  update_install: [None, void];
  /** Text of the report. `renderer` is the name of the graphics card in WebGL, or empty. */
  report_build: [{ renderer: string }, string];
  /** Opens a save dialog. Null when cancelled. */
  report_save: [{ text: string }, string | null];
  /** Writes an error of a page into the log, at most 20 per minute. */
  ui_error: [{ view: string; message: string }, void];
  quit: [None, void];
}

export interface Events {
  settings: Settings;
  looks: null;
  items: { kind: CollectionName };
  clipboard: null;
  windows: AppWindow[];
  audio: AudioState;
  media: MediaState;
  call: CallState;
  /** True while a maximized or fullscreen window is in front on the monitor of the island. */
  'island:quiet': boolean;
  notifications: NotificationState;
  files: FileIndexState;
  'board:inbox': null;
  /** A board was saved or deleted. */
  boards: null;
  downloads: Download[];
  stats: SystemStats;
  focus: FocusState;
  turbo: TurboState;
  'guard:warn': GuardWarning;
  'guard:clear': null;
  'reminder:due': { id: string; text: string };
  'messages:unread': UnreadState[];
  'disk:progress': DiskProgress;
  /** Pointer in CSS pixels relative to the monitor of the receiving window. */
  pointer: { x: number; y: number; idleMs: number };
  platforms: Platform[];
  /** Sent after every registration of the hotkeys, see `hotkeys_taken`. */
  'hotkeys:taken': string[];
  /** True when live visuals should stop (fullscreen app, battery, turbo, covered). Repeated every few seconds. */
  'visuals:paused': boolean;
  /** The same for the companion, which may be awake while the rest stands still. */
  'companion:rests': boolean;
  /** A monitor came, went or changed. Ask for `get_env` again. */
  monitors: null;
  /** The animal is on this monitor now. All overlays hear it. */
  'companion:here': CompanionPlace;
  /** The overlay with the animal: run to that monitor, then `companion_go`. With its own number it stays. `who` is
   *  only there for a second one that goes home alone. */
  'companion:call': { to: number; who?: Who };
  'companion:carry': { x: number; y: number; who?: Who } | null;
  'companion:do': CompanionAct;
  /** Only when something was gained. */
  rewards: RewardsState;
  /** Short message the companion shows in a speech bubble. */
  say: { text: string; ms: number };
  'edit:mode': boolean;
  'hub:page': { page: HubPage; tab: string | null };
  'flyout:show': FlyoutId;
  weather: null;
  workspaces: Workspace[];
  'workspace:state': WorkspaceState;
  /** A game has started or ended. Repeated every minute while one runs. */
  games: GamesState;
  /** The view for a second screen has opened or closed. */
  beside: BesideState;
  /** Sent after every change and at midnight, so appointments have to be read again. */
  calendars: CalendarInfo[];
  'appointment:due': DueAppointment;
  guests: GuestList;
  /** A place of a widget has stored something, for its other places. */
  'guest:data': { id: string; instance: string; value: unknown };
  /** A widget asks for too many files and has to stop. */
  'guest:flood': { id: string };
  discreet: DiscreetState;
  /** An editor window should ask whether its picture may go, or the whole app. It answers with `shot_unsaved`. */
  'shot:ask': { quitting: boolean };
  /** Hub only, at most ten times a second. */
  'backup:progress': BackupProgress;
  'update:state': UpdateState;
}

export type Args<C extends keyof Commands> = Commands[C][0];
export type Result<C extends keyof Commands> = Commands[C][1];

export interface Backend {
  call<C extends keyof Commands>(cmd: C, args: Args<C>): Promise<Result<C>>;
  on<E extends keyof Events>(event: E, handler: (payload: Events[E]) => void): Promise<() => void>;
}

export const isTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

let backend: Promise<Backend> | undefined;

function load(): Promise<Backend> {
  backend ??= isTauri
    ? Promise.all([import('@tauri-apps/api/core'), import('@tauri-apps/api/event'), import('@tauri-apps/api/webviewWindow')]).then(
        ([core, , win]) => ({
          call: (cmd, args) => core.invoke(cmd, args as Record<string, unknown>),
          on: (event, handler) => win.getCurrentWebviewWindow().listen(event, (e) => handler(e.payload as never)),
        }),
      )
    : import('./mock').then((m) => m.createMock());
  return backend;
}

type OptionalArgs<C extends keyof Commands> = Args<C> extends None ? [] : [args: Args<C>];

/** Told again and again, and only the newest value counts. Commands run side by side, so an older one could arrive last. */
const IN_ORDER: ReadonlySet<keyof Commands> = new Set(['dock_resize', 'set_hit_regions', 'companion_carry', 'audio_set_master', 'audio_set_session', 'shot_unsaved']);
const running = new Map<keyof Commands, Promise<unknown>>();

/** Calls a backend command. Rejects with a readable `Error`. */
export function call<C extends keyof Commands>(cmd: C, ...args: OptionalArgs<C>): Promise<Result<C>> {
  if (!IN_ORDER.has(cmd)) return send(cmd, ...args);
  const before = running.get(cmd) ?? Promise.resolve();
  const result = before.then(() => send(cmd, ...args));
  running.set(cmd, result.catch(() => {}));
  return result;
}

async function send<C extends keyof Commands>(cmd: C, ...args: OptionalArgs<C>): Promise<Result<C>> {
  const b = await load();
  try {
    return await b.call(cmd, (args[0] ?? {}) as Args<C>);
  } catch (e) {
    throw e instanceof Error ? e : new Error(typeof e === 'string' ? e : JSON.stringify(e));
  }
}

/** Subscribes to a backend event. The returned function unsubscribes at any time. */
export function on<E extends keyof Events>(event: E, handler: (payload: Events[E]) => void): () => void {
  let stop: (() => void) | undefined;
  let stopped = false;
  void load()
    .then((b) => b.on(event, handler))
    .then((off) => (stopped ? off() : (stop = off)));
  return () => {
    stopped = true;
    stop?.();
  };
}

/** Typed access to a stored collection. */
export const items = <K extends CollectionName>(kind: K) => ({
  list: () => call('items_list', { kind }) as unknown as Promise<Collections[K][]>,
  save: (item: Partial<Collections[K]>) =>
    call('items_save', { kind, item: item as Partial<Collections[CollectionName]> }) as unknown as Promise<Collections[K]>,
  remove: (id: string) => call('items_delete', { kind, id }),
  onChange: (fn: () => void) => on('items', (e) => e.kind === kind && fn()),
});
