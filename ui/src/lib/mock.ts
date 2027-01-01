// Simulated backend for the browser: `npm run dev`, UI tests and the preview page.
// Nothing here touches the system. State lives in memory for the lifetime of the page.

import { defaultSettings } from './defaults';
import type { Args, Backend, Commands, Events, Result } from './ipc';
import { builtinLooks } from './looks';
import { moreMonitors } from './mock/companion';
import { featureMocks } from './mock/features';
import type {
  Appearance, AppWindow, AudioState, BlockerState, CleanupCategory, ClipEntry, Collections, DiskNode, FocusMode, FocusState,
  InstalledApp, Look, MediaState, MonitorInfo, RestoreEntry, Settings, StartApp, SystemStats,
} from './types';
import { mergePatch } from './util/merge';

type Handlers = { [C in keyof Commands]: (args: Args<C>) => Result<C> | Promise<Result<C>> };

const uid = () => crypto.randomUUID();
const GB = 1024 ** 3;
const MB = 1024 ** 2;

export function createMock(): Backend {
  const listeners = new Map<string, Set<(p: never) => void>>();
  const emit = <E extends keyof Events>(event: E, payload: Events[E]) =>
    listeners.get(event)?.forEach((fn) => (fn as (p: Events[E]) => void)(structuredClone(payload)));

  const now = Date.now();
  let settings: Settings = defaultSettings();
  const looks: Look[] = builtinLooks();
  const history: { appearance: Appearance; activeLook: string | null }[] = [];

  // `?look=<id>` starts with a look, `?set=<json>` merges settings, `?empty` has no data.
  // Used by screenshots and tests.
  const params = new URLSearchParams(typeof location === 'undefined' ? '' : location.search);
  settings.onboarded = params.get('onboarding') === null;
  const start = looks.find((l) => l.id === (params.get('look') ?? looks[0]?.id));
  if (start) {
    settings.appearance = structuredClone(start.appearance);
    settings.activeLook = start.id;
  }
  const extra = params.get('set');
  if (extra) settings = mergePatch(settings, JSON.parse(extra));

  const today = new Date();
  const iso = (d: Date) => `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
  /** Counts of a habit, one digit per day from today backwards. */
  const log = (counts: string) => Object.fromEntries([...counts].map((n, i) => [iso(new Date(today.getFullYear(), today.getMonth(), today.getDate() - i)), Number(n)]));

  const store: { [K in keyof Collections]: Collections[K][] } = {
    tasks: [
      { id: 't1', title: 'Release-Notizen schreiben', done: false, due: iso(today), order: 1, createdAt: now, doneAt: 0 },
      { id: 't2', title: 'Backup prüfen', done: true, due: iso(today), order: 2, createdAt: now, doneAt: now },
      { id: 't3', title: 'Einkaufen: Kaffee, Brot', done: false, due: '', order: 3, createdAt: now, doneAt: 0 },
    ],
    notes: [
      { id: 'n1', title: 'Ideen', body: '# Ideen\n\n- Look für den Herbst\n- **Dock** links ausprobieren\n', color: '', pinned: true, createdAt: now, updatedAt: now, day: iso(today), stage: 'doing', cover: 'scene:sakuraHill:7' },
      { id: 'n2', title: 'WLAN Werkstatt', body: 'Router steht hinter dem Regal.', color: '', pinned: false, createdAt: now - 864e5, updatedAt: now - 864e5, day: '', stage: 'none', cover: '' },
      ...([
        ['n3', 'Wanderung um den See', 'Route laden, Thermoskanne einpacken.', 1, 'ready', 'scene:autumnLake:9'],
        ['n4', 'Geburtstag vorbereiten', '- [x] Kerzen\n- [ ] Kuchen', -1, 'doing', 'scene:candle:12'],
        ['n5', 'Regal bauen', '', null, 'idea', 'scene:paperFolds:5'],
      ] as const).map(([id, title, body, days, stage, cover], i) => ({
        id, title, body, color: '', pinned: false, createdAt: now - (i + 2) * 864e5, updatedAt: now - (i + 2) * 864e5,
        day: days === null ? '' : iso(new Date(today.getFullYear(), today.getMonth(), today.getDate() + days)), stage, cover,
      })),
    ],
    reminders: [{ id: 'r1', text: 'Wasser trinken', at: `${iso(today)}T15:00`, repeat: 'weekdays', enabled: true, lastFired: 0 }],
    reading: [
      { id: 'l1', title: 'The Book of Shaders', url: 'https://thebookofshaders.com/', read: false, createdAt: now },
      { id: 'l2', title: 'Tauri Security', url: 'https://tauri.app/security/', read: true, createdAt: now - 864e5 },
    ],
    shelf: [
      { id: 's1', name: 'Entwurf.pdf', path: 'C:\\Users\\Demo\\Documents\\Entwurf.pdf', isDir: false, size: 2.4 * MB, addedAt: now, exists: true },
      { id: 's2', name: 'Fotos', path: 'C:\\Users\\Demo\\Pictures\\Fotos', isDir: true, size: 0, addedAt: now, exists: true },
    ],
    habits: [
      { id: 'water', title: 'Wasser', icon: 'drop', color: '#6ba6f0', goal: 8, log: log('588678885788865888768885588788'), order: 1, createdAt: now },
      { id: 'h1', title: 'Lesen', icon: 'heart', color: '#f5a65b', goal: 1, log: log('111110111011111100110111101111'), order: 2, createdAt: now },
      { id: 'h2', title: 'Rücken dehnen', icon: 'star', color: '#a48bf5', goal: 1, log: log('011010110101001101011010010110'), order: 3, createdAt: now },
    ],
  };

  const clip = (kind: ClipEntry['kind'], text: string, sourceApp: string, age: number, pinned = false): ClipEntry => ({
    id: uid(), kind, text, image: '', width: 0, height: 0, sourceApp, pinned, createdAt: now - age * 60_000,
  });
  let clips: ClipEntry[] = [
    clip('text', 'Treffen wir uns um 18 Uhr am Bahnhof?', 'chrome.exe', 1),
    clip('link', 'https://github.com/OneNobleSoul/NobleDesktop', 'chrome.exe', 4, true),
    clip('color', '#6ee7c7', 'code.exe', 9),
    clip('code', 'fn main() {\n    println!("noble");\n}', 'code.exe', 15),
    clip('files', 'C:\\Users\\Demo\\Documents\\Entwurf.pdf', 'explorer.exe', 48),
  ];

  // `?empty` shows the app as it is after the installation.
  if (params.get('empty') !== null) {
    for (const list of Object.values(store)) list.length = 0;
    clips = [];
  }

  let windows: AppWindow[] = [
    { hwnd: 1, title: 'NobleDesktop – GitHub', process: 'chrome.exe', exe: 'C:\\Program Files\\Google\\Chrome\\chrome.exe', appId: '', minimized: false, focused: true },
    { hwnd: 2, title: 'model.rs – Visual Studio Code', process: 'code.exe', exe: 'C:\\Program Files\\VS Code\\Code.exe', appId: '', minimized: false, focused: false },
    { hwnd: 3, title: 'Musik', process: 'spotify.exe', exe: 'C:\\Users\\Demo\\Spotify\\Spotify.exe', appId: '', minimized: true, focused: false },
  ];
  const apps: StartApp[] = ['Explorer', 'Google Chrome', 'Visual Studio Code', 'Spotify', 'Terminal', 'Rechner', 'Paint', 'Obsidian', 'Steam', 'Discord'].map((name) => ({
    id: name.toLowerCase().replaceAll(' ', '-'), name, target: `C:\\Start\\${name}.lnk`,
  }));

  const audio: AudioState = {
    available: true, device: 'Lautsprecher (Demo)', volume: 0.62, muted: false,
    sessions: [
      { id: 'a1', name: 'Spotify', process: 'spotify.exe', exe: windows[2]!.exe, volume: 0.8, muted: false, active: true },
      { id: 'a2', name: 'Google Chrome', process: 'chrome.exe', exe: windows[0]!.exe, volume: 0.45, muted: false, active: true },
      { id: 'a3', name: 'Systemsounds', process: '', exe: '', volume: 0.3, muted: true, active: false },
    ],
    mic: { available: true, device: 'Mikrofon (Demo)', volume: 0.8, muted: false },
  };
  const media: MediaState = { available: true, title: 'Nachtzug', artist: 'Demo-Orchester', album: 'Leise Städte', app: 'spotify.exe', playing: true, positionMs: 74_000, durationMs: 213_000, art: '' };

  const stats = (): SystemStats => {
    const wave = (period: number, phase = 0) => (Math.sin(Date.now() / period + phase) + 1) / 2;
    return {
      cpu: 0.12 + wave(4000) * 0.25, memUsed: (7.2 + wave(9000)) * GB, memTotal: 16 * GB,
      netUp: wave(3000) * 0.4 * MB, netDown: wave(2500, 1) * 6 * MB,
      disks: [
        { mount: 'C:', label: 'System', used: 312 * GB, total: 476 * GB },
        { mount: 'D:', label: 'Daten', used: 1210 * GB, total: 1863 * GB },
      ],
      battery: { present: true, percent: 78, charging: false },
      uptimeSec: 18_400 + (Date.now() - now) / 1000,
      addresses: [
        { adapter: 'Ethernet', ip: '192.0.2.24', vpn: false },
        { adapter: 'WireGuard', ip: '198.51.100.7', vpn: true },
      ],
    };
  };

  const focus: FocusState = { mode: 'pomodoro', phase: 'idle', running: false, endsAt: 0, remainingMs: 0, totalMs: 0, round: 1, rounds: settings.focus.rounds, completedToday: 2, label: '' };
  const minutes = (mode: FocusMode, rest: boolean) => {
    const f = settings.focus;
    if (mode === 'sprint') return rest ? f.sprintBreakMin : f.sprintMin;
    if (mode === 'deep') return rest ? f.longBreakMin : f.deepMin;
    return rest ? f.breakMin : f.workMin;
  };
  const phase = (work: boolean) => {
    focus.phase = work ? 'work' : 'break';
    focus.totalMs = focus.remainingMs = minutes(focus.mode, !work) * 60_000;
    focus.endsAt = Date.now() + focus.totalMs;
    focus.running = true;
    emit('focus', focus);
    return { ...focus };
  };

  let blocked: string[] = [];
  let hasBlocker = false;
  const blocker = (): BlockerState => ({
    active: [...blocked], needsApply: JSON.stringify(blocked) !== JSON.stringify(settings.blocker.domains), ready: hasBlocker,
    helper: 'C:\\Program Files\\NobleDesktop\\nobledesktop-hosts.exe',
  });
  let turboOn = false;
  let categories: CleanupCategory[] = [
    { id: 'userTemp', name: { de: 'Temporäre Dateien', en: 'Temporary files' }, detail: { de: 'Älter als 24 Stunden', en: 'Older than 24 hours' }, bytes: 1.8 * GB, files: 4120, recommended: true, needsAdmin: false },
    { id: 'browserCache', name: { de: 'Browser-Cache', en: 'Browser cache' }, detail: { de: 'Anmeldungen und Verlauf bleiben', en: 'Sign-ins and history stay' }, bytes: 940 * MB, files: 11_300, recommended: true, needsAdmin: false },
    { id: 'thumbnails', name: { de: 'Miniaturansichten', en: 'Thumbnails' }, detail: { de: 'Windows legt sie neu an', en: 'Windows creates them again' }, bytes: 210 * MB, files: 24, recommended: true, needsAdmin: false },
    { id: 'recycleBin', name: { de: 'Papierkorb', en: 'Recycle Bin' }, detail: { de: 'Endgültig löschen', en: 'Delete for good' }, bytes: 3.1 * GB, files: 88, recommended: false, needsAdmin: false },
  ];

  const leaf = (path: string, name: string, bytes: number, files = 1, isDir = false): DiskNode => ({ name, path: `${path}\\${name}`, bytes, files, isDir, children: [] });
  const disk = (path: string): DiskNode => {
    const children = [
      leaf(path, 'Users', 148 * GB, 210_400, true), leaf(path, 'Program Files', 61 * GB, 98_200, true), leaf(path, 'Windows', 34 * GB, 186_000, true),
      leaf(path, 'Games', 42 * GB, 5400, true), leaf(path, 'pagefile.sys', 9 * GB), leaf(path, 'ProgramData', 12 * GB, 31_000, true), leaf(path, '…', 6 * GB, 900),
    ];
    return { name: path.split('\\').pop() || path, path, bytes: children.reduce((n, c) => n + c.bytes, 0), files: children.reduce((n, c) => n + c.files, 0), isDir: true, children };
  };

  let installed: InstalledApp[] = [
    ['Visual Studio Code', 'Microsoft Corporation', '1.120.0', 380], ['Spotify', 'Spotify AB', '1.3.2', 310], ['7-Zip', 'Igor Pavlov', '26.01', 6],
    ['Obsidian', 'Obsidian', '1.12.4', 290], ['Blender', 'Blender Foundation', '5.2', 1450], ['Wireshark', 'Wireshark Foundation', '4.8.1', 260],
  ].map(([name, publisher, version, mb], i) => ({
    id: `app${i}`, name: String(name), publisher: String(publisher), version: String(version), bytes: Number(mb) * MB,
    installedAt: `2026-0${i + 2}-14`, exe: '', system: false,
  }));

  let changes: RestoreEntry[] = [
    { id: 'cursor', label: { de: 'Mauszeiger', en: 'Mouse pointer' }, detail: 'Windows-Standard', changedAt: now - 36e5 },
    { id: 'taskbar', label: { de: 'Taskleiste', en: 'Taskbar' }, detail: 'sichtbar', changedAt: now - 36e5 },
  ];

  const rests = () => emit('companion:rests', turboOn && settings.turbo.pauseVisuals && !settings.companion.awake);
  const saveSettings = (next: Settings): Settings => {
    settings = next;
    emit('settings', settings);
    // The den may only open now.
    setTimeout(rests, 50);
    return structuredClone(settings);
  };
  const unsupported = (what: string) => {
    throw new Error(`${what}: nur in der installierten App / only in the installed app`);
  };

  const handlers: Handlers = {
    get_settings: () => structuredClone(settings),
    patch_settings: ({ patch }) => {
      const touchesLook = patch.appearance !== undefined && patch.activeLook === undefined;
      return saveSettings({ ...mergePatch(settings, patch), ...(touchesLook ? { activeLook: null } : {}) });
    },
    reset_settings: () => saveSettings({ ...defaultSettings(), onboarded: true }),
    get_env: () => {
      // The strip of the dock stays free for our own views, also below a dock that floats.
      const { edge, iconSize } = settings.appearance.dock;
      const strip = settings.modules.dock && !settings.dock.autohide ? iconSize + 28 : 0;
      const across = edge === 'left' || edge === 'right';
      const monitor: MonitorInfo = {
        index: 0, name: 'Demo', x: 0, y: 0, width: innerWidth, height: innerHeight, scale: devicePixelRatio, primary: true,
        workX: edge === 'left' ? strip : 0, workY: edge === 'top' ? strip : 0,
        workWidth: innerWidth - (across ? strip : 0), workHeight: innerHeight - (across ? 0 : strip),
      };
      return { platform: 'browser', version: '0.1.0', osBuild: 26100, dataDir: '%APPDATA%\\NobleDesktop', demo: true, monitors: [monitor, ...moreMonitors(monitor)] };
    },

    list_looks: () => structuredClone(looks),
    apply_look: ({ id, keep }) => {
      const look = looks.find((l) => l.id === id);
      if (!look) throw new Error(`Look not found: ${id}`);
      history.push({ appearance: settings.appearance, activeLook: settings.activeLook });
      const appearance: Record<string, unknown> = structuredClone({ ...look.appearance });
      for (const part of keep) {
        const key = part === 'material' ? 'surface' : part;
        appearance[key] = settings.appearance[key];
      }
      const { companion } = appearance as unknown as Appearance;
      const mine = settings.appearance.companion;
      const bare = Object.values(companion.wear).every((part) => part === 'none');
      appearance.companion = { ...companion, wear: bare ? mine.wear : companion.wear, bed: companion.bed === 'cushion' ? mine.bed : companion.bed };
      return saveSettings({ ...settings, appearance: appearance as unknown as Appearance, activeLook: keep.length ? null : id });
    },
    undo_look: () => {
      const last = history.pop();
      if (!last) throw new Error('Nothing to undo');
      return saveSettings({ ...settings, ...last });
    },
    save_look: ({ look }) => {
      const saved = { ...structuredClone(look), builtin: false };
      const i = looks.findIndex((l) => l.id === look.id && !l.builtin);
      if (i >= 0) looks[i] = saved;
      else looks.push(saved);
      emit('looks', null);
      return saved;
    },
    delete_look: ({ id }) => {
      const i = looks.findIndex((l) => l.id === id && !l.builtin);
      if (i >= 0) looks.splice(i, 1);
      emit('looks', null);
    },
    export_look: () => unsupported('Export'),
    import_look: () => unsupported('Import'),

    items_list: ({ kind }) => structuredClone(store[kind]) as never,
    items_save: ({ kind, item }) => {
      const list = store[kind] as { id: string }[];
      const i = list.findIndex((x) => x.id === item.id);
      const blank = { createdAt: Date.now(), updatedAt: Date.now(), done: false, read: false, pinned: false, enabled: true, repeat: 'none', due: '', body: '', color: '', day: '', stage: 'none', cover: '', icon: '', goal: 1, log: {}, order: Date.now(), doneAt: 0, lastFired: 0 };
      const saved = { ...(i >= 0 ? list[i] : blank), ...item, id: item.id || uid(), ...(kind === 'notes' && { updatedAt: Date.now() }) };
      if (i >= 0) list[i] = saved;
      else list.push(saved);
      emit('items', { kind });
      return structuredClone(saved) as never;
    },
    items_delete: ({ kind, id }) => {
      const list = store[kind] as { id: string }[];
      const i = list.findIndex((x) => x.id === id);
      if (i >= 0) list.splice(i, 1);
      emit('items', { kind });
    },

    clip_list: ({ query, limit }) =>
      structuredClone(clips.filter((c) => c.text.toLowerCase().includes(query.toLowerCase())).sort((a, b) => Number(b.pinned) - Number(a.pinned) || b.createdAt - a.createdAt).slice(0, limit)),
    copy_secret: ({ text }) => navigator.clipboard?.writeText(text),
    clip_copy: () => {},
    clip_paste: () => {},
    clip_pin: ({ id, pinned }) => {
      const c = clips.find((x) => x.id === id);
      if (c) c.pinned = pinned;
      emit('clipboard', null);
    },
    clip_delete: ({ id }) => {
      clips = clips.filter((c) => c.id !== id);
      emit('clipboard', null);
    },
    clip_clear: ({ keepPinned }) => {
      clips = keepPinned ? clips.filter((c) => c.pinned) : [];
      emit('clipboard', null);
    },
    clip_image: () => '',

    shelf_add: ({ paths }) => {
      for (const path of paths) store.shelf.push({ id: uid(), name: path.split(/[\\/]/).pop() ?? path, path, isDir: false, size: 0, addedAt: Date.now(), exists: true });
      emit('items', { kind: 'shelf' });
    },
    shelf_open: () => {},
    shelf_reveal: () => {},
    shelf_drag: () => {},

    windows_list: () => structuredClone(windows),
    window_activate: ({ hwnd }) => {
      windows = windows.map((w) => ({ ...w, focused: w.hwnd === hwnd, minimized: w.hwnd === hwnd ? false : w.minimized }));
      emit('windows', windows);
    },
    window_minimize: ({ hwnd }) => {
      windows = windows.map((w) => (w.hwnd === hwnd ? { ...w, focused: false, minimized: true } : w));
      emit('windows', windows);
    },
    window_close: ({ hwnd }) => {
      windows = windows.filter((w) => w.hwnd !== hwnd);
      emit('windows', windows);
    },
    apps_list: () => structuredClone(apps),
    app_launch: ({ target }) => (target.startsWith('workspace:') ? handlers.workspace_start({ id: target.slice('workspace:'.length) }) : undefined),
    app_icon: () => '',

    audio_state: () => structuredClone(audio),
    audio_set_master: ({ volume, muted }) => {
      audio.volume = volume ?? audio.volume;
      audio.muted = muted ?? audio.muted;
      emit('audio', audio);
    },
    audio_set_session: ({ id, volume, muted }) => {
      const s = audio.sessions.find((x) => x.id === id);
      if (s) Object.assign(s, { volume: volume ?? s.volume, muted: muted ?? s.muted });
      emit('audio', audio);
    },
    media_state: () => structuredClone(media),
    media_control: ({ action }) => {
      if (action === 'playPause') media.playing = !media.playing;
      else media.positionMs = 0;
      emit('media', media);
    },
    media_seek: ({ positionMs }) => {
      media.positionMs = positionMs;
      emit('media', media);
    },
    mic_set: ({ volume, muted }) => {
      Object.assign(audio.mic, { volume: volume ?? audio.mic.volume, muted: muted ?? audio.mic.muted });
      emit('audio', audio);
    },
    ...featureMocks(emit, params.get('empty') !== null),

    stats_get: stats,
    focus_state: () => ({ ...focus }),
    focus_start: ({ mode, label }) => {
      Object.assign(focus, { mode, label, round: 1 });
      return phase(true);
    },
    focus_toggle: () => {
      if (focus.phase === 'idle') return phase(true);
      if (focus.running) focus.remainingMs = Math.max(0, focus.endsAt - Date.now());
      else focus.endsAt = Date.now() + focus.remainingMs;
      focus.running = !focus.running;
      emit('focus', focus);
      return { ...focus };
    },
    focus_skip: () => phase(focus.phase !== 'work'),
    focus_stop: () => {
      Object.assign(focus, { phase: 'idle', running: false, remainingMs: 0, totalMs: 0, endsAt: 0 });
      emit('focus', focus);
      return { ...focus };
    },
    guard_dismiss: () => emit('guard:clear', null),
    blocker_state: () => blocker(),
    blocker_apply: ({ domains }) => {
      blocked = [...domains];
      hasBlocker ||= domains.length > 0;
      return { ...blocker(), needsApply: false };
    },
    turbo_state: () => ({ on: turboOn, plan: turboOn ? 'Höchstleistung' : 'Ausbalanciert' }),
    turbo_set: ({ on: next }) => {
      turboOn = next;
      const state = { on: next, plan: next ? 'Höchstleistung' : 'Ausbalanciert' };
      emit('turbo', state);
      emit('visuals:paused', next && settings.turbo.pauseVisuals);
      rests();
      return state;
    },

    cleanup_scan: async () => {
      await new Promise((r) => setTimeout(r, 400));
      return structuredClone(categories);
    },
    cleanup_run: ({ ids }) => {
      const picked = categories.filter((c) => ids.includes(c.id));
      categories = categories.map((c) => (ids.includes(c.id) ? { ...c, bytes: 0, files: 0 } : c));
      return { freedBytes: picked.reduce((n, c) => n + c.bytes, 0), removed: picked.reduce((n, c) => n + c.files, 0), skipped: 3 };
    },
    disk_scan: ({ path }) => {
      const job = uid();
      let files = 0;
      const tick = setInterval(() => {
        files += 88_000;
        const done = files >= 528_000;
        emit('disk:progress', { job, files, bytes: files * 0.55 * MB, current: `${path}\\Users`, done, error: '' });
        if (done) clearInterval(tick);
      }, 180);
      return job;
    },
    disk_cancel: () => {},
    disk_node: ({ path }) => disk(path),
    apps_installed: () => structuredClone(installed),
    app_uninstall: ({ id }) => {
      installed = installed.filter((a) => a.id !== id);
    },

    messages_open: () => unsupported('Messages'),
    messages_unread: () => [{ id: 'whatsapp', name: 'WhatsApp', count: 2 }, { id: 'telegram', name: 'Telegram', count: 0 }],

    rec_begin: () => uid(),
    rec_chunk: () => {},
    rec_end: ({ discard }) => (discard ? '' : 'C:\\Users\\Demo\\Videos\\NobleDesktop\\demo.webm'),

    pick_file: () => null,
    file_url: ({ path }) => path,
    open_url: ({ url }) => void window.open(url, '_blank', 'noopener'),
    reveal_path: () => {},
    open_hub: ({ page, tab = null }) => {
      if (page) emit('hub:page', { page, tab });
    },
    hub_stays: () => {},
    flyout_toggle: ({ id }) => emit('flyout:show', id),
    flyout_hide: () => {},
    open_recorder: () => {},
    set_hit_regions: () => {},
    dock_resize: () => {},
    focus_window: () => {},
    set_edit_mode: ({ on: value }) => emit('edit:mode', value),
    hotkeys_pause: () => {},
    hotkeys_taken: () => [],

    restore_list: () => structuredClone(changes),
    restore_all: () => {
      const done = changes;
      changes = [];
      return done;
    },
    quit: () => {},
  };

  if (typeof window !== 'undefined') {
    setInterval(() => emit('stats', stats()), 2000);
    setInterval(() => {
      if (focus.running && Date.now() >= focus.endsAt) phase(focus.phase !== 'work');
      if (media.playing) {
        media.positionMs = (media.positionMs + 1000) % media.durationMs;
        emit('media', media);
      }
    }, 1000);
    let lastMove = Date.now();
    let place = { x: -1, y: -1 };
    window.addEventListener('pointermove', (e) => {
      lastMove = Date.now();
      place = { x: e.clientX, y: e.clientY };
      emit('pointer', { ...place, idleMs: 0 });
    });
    document.documentElement.addEventListener('pointerleave', () => (place = { x: -1, y: -1 }));
    setInterval(() => {
      if (Date.now() - lastMove > 1000) emit('pointer', { ...place, idleMs: Date.now() - lastMove });
    }, 1000);
    // Lets tests raise events: __noble.emit('guard:warn', {...})
    (window as unknown as { __noble: unknown }).__noble = { emit };
  }

  return {
    call: async (cmd, args) => (handlers[cmd] as (a: unknown) => unknown)(args) as never,
    on: async (event, handler) => {
      const set = listeners.get(event) ?? new Set();
      listeners.set(event, set);
      set.add(handler as (p: never) => void);
      return () => set.delete(handler as (p: never) => void);
    },
  };
}
