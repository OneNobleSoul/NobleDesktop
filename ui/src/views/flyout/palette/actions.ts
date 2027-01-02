// Everything the palette can do besides starting programs.
import Archive from '@lucide/svelte/icons/archive';
import Bug from '@lucide/svelte/icons/bug';
import CalendarClock from '@lucide/svelte/icons/calendar-clock';
import Camera from '@lucide/svelte/icons/camera';
import CircleOff from '@lucide/svelte/icons/circle-off';
import ClipboardList from '@lucide/svelte/icons/clipboard-list';
import Cookie from '@lucide/svelte/icons/cookie';
import Crosshair from '@lucide/svelte/icons/crosshair';
import Eye from '@lucide/svelte/icons/eye';
import EyeOff from '@lucide/svelte/icons/eye-off';
import Inbox from '@lucide/svelte/icons/inbox';
import LayoutGrid from '@lucide/svelte/icons/layout-grid';
import MessageCircle from '@lucide/svelte/icons/message-circle';
import Moon from '@lucide/svelte/icons/moon';
import NotebookPen from '@lucide/svelte/icons/notebook-pen';
import PanelsTopLeft from '@lucide/svelte/icons/panels-top-left';
import Pause from '@lucide/svelte/icons/pause';
import Play from '@lucide/svelte/icons/play';
import Rat from '@lucide/svelte/icons/rat';
import RefreshCw from '@lucide/svelte/icons/refresh-cw';
import ScanText from '@lucide/svelte/icons/scan-text';
import Shuffle from '@lucide/svelte/icons/shuffle';
import SkipForward from '@lucide/svelte/icons/skip-forward';
import SlidersHorizontal from '@lucide/svelte/icons/sliders-horizontal';
import SlidersVertical from '@lucide/svelte/icons/sliders-vertical';
import Square from '@lucide/svelte/icons/square';
import SquareCheck from '@lucide/svelte/icons/square-check';
import TextQuote from '@lucide/svelte/icons/text-quote';
import Timer from '@lucide/svelte/icons/timer';
import Undo from '@lucide/svelte/icons/undo-2';
import Video from '@lucide/svelte/icons/video';
import Volleyball from '@lucide/svelte/icons/volleyball';
import Zap from '@lucide/svelte/icons/zap';
import type { Component } from 'svelte';
import { call, items } from '$lib/ipc';
import { app, enabled, patch } from '$lib/state/app.svelte';
import { formatDate, translator } from '$lib/state/i18n.svelte';
import type { Appointment, DiscreetState, FlyoutId, FocusMode, FocusState, Look, TurboState, Workspace } from '$lib/types';
import type { PaletteItem } from './items';

const t = translator({
  pomodoro: ['Pomodoro starten', 'Start a pomodoro'],
  sprint: ['Sprint starten', 'Start a sprint'],
  deep: ['Tiefe Arbeit starten', 'Start deep work'],
  minutes: ['{n} Minuten', '{n} minutes'],
  focusPause: ['Fokus anhalten', 'Pause focus'],
  focusResume: ['Fokus fortsetzen', 'Resume focus'],
  focusSkip: ['Fokusphase überspringen', 'Skip focus phase'],
  focusStop: ['Fokus beenden', 'Stop focus'],
  turboOn: ['Turbo einschalten', 'Switch turbo on'],
  turboOff: ['Turbo ausschalten', 'Switch turbo off'],
  turboDetail: ['Volle Leistung für Spiele', 'Full power for games'],
  nightOn: ['Nachtlicht einschalten', 'Switch night light on'],
  nightOff: ['Nachtlicht ausschalten', 'Switch night light off'],
  nextLook: ['Nächster Look', 'Next look'],
  undoLook: ['Look zurücknehmen', 'Undo look'],
  record: ['Bildschirm aufnehmen', 'Record the screen'],
  edit: ['Widgets bearbeiten', 'Edit widgets'],
  clipboard: ['Zwischenablage öffnen', 'Open clipboard'],
  shelf: ['Ablage öffnen', 'Open shelf'],
  mixer: ['Lautstärke regeln', 'Adjust volume'],
  quick: ['Schnelleinstellungen öffnen', 'Open quick settings'],
  desktop: ['Desktop öffnen', 'Open desktop'],
  iconsHide: ['Desktop-Symbole ausblenden', 'Hide desktop icons'],
  iconsShow: ['Desktop-Symbole zeigen', 'Show desktop icons'],
  media: ['Musik anhalten oder fortsetzen', 'Pause or resume music'],
  mediaNext: ['Nächster Titel', 'Next track'],
  ball: ['Ball für {name} werfen', 'Throw a ball for {name}'],
  tennis: ['Tennisball für {name} werfen', 'Throw a tennis ball for {name}'],
  mouse: ['Maus für {name} aufziehen', 'Wind up a mouse for {name}'],
  putAway: ['Ball wegräumen', 'Put the ball away'],
  mouseAway: ['Maus wegräumen', 'Put the mouse away'],
  treat: ['{name} ein Leckerli geben', 'Give {name} a treat'],
  laser: ['Laserpointer für {name}', 'Laser pointer for {name}'],
  nap: ['{name} schlafen legen oder wecken', 'Put {name} to bed or wake it up'],
  napBoth: ['{name} schlafen legen oder wecken', 'Put {name} to bed or wake them up'],
  both: ['{first} und {second}', '{first} and {second}'],
  message: ['{name} öffnen', 'Open {name}'],
  discreetOn: ['Diskret-Modus einschalten', 'Switch discreet mode on'],
  discreetOff: ['Diskret-Modus ausschalten', 'Switch discreet mode off'],
  screenText: ['Text vom Bildschirm kopieren', 'Copy text from the screen'],
  screenshot: ['Bildschirmfoto machen', 'Take a screenshot'],
  snippets: ['Textbausteine verwalten', 'Manage text snippets'],
  workspace: ['{name} starten', 'Start {name}'],
  workspaceDetail: ['Arbeitsbereich', 'Workspace'],
  join: ['Dem Treffen beitreten', 'Join the meeting'],
  update: ['Nach Updates suchen', 'Check for updates'],
  backup: ['Sicherung erstellen', 'Create a backup'],
  report: ['Problem melden', 'Report a problem'],
  task: ['Als Aufgabe merken', 'Save as a task'],
  note: ['Als Notiz merken', 'Save as a note'],
});

export const UNDO_LOOK = 'action:undo-look';

export interface ActionState {
  focus: FocusState | null;
  turbo: TurboState | null;
  looks: Look[];
  discreet: DiscreetState | null;
  workspaces: Workspace[];
  /** Of today and tomorrow. */
  appointments: Appointment[];
}

const action = (id: string, name: string, glyph: Component, run: PaletteItem['run'], extra: Partial<PaletteItem> = {}): PaletteItem => ({ id: `action:${id}`, kind: 'action', name, icon: { glyph }, run, ...extra });

function focusActions(focus: FocusState | null): PaletteItem[] {
  if (focus && focus.phase !== 'idle') {
    return [
      action('focus-toggle', t(focus.running ? 'focusPause' : 'focusResume'), focus.running ? Pause : Play, () => call('focus_toggle'), { keywords: 'pomodoro timer pause' }),
      action('focus-skip', t('focusSkip'), SkipForward, () => call('focus_skip'), { keywords: 'pomodoro timer' }),
      action('focus-stop', t('focusStop'), Square, () => call('focus_stop'), { keywords: 'pomodoro timer stop' }),
    ];
  }
  const f = app.settings.focus;
  const modes: [FocusMode, number][] = [['pomodoro', f.workMin], ['sprint', f.sprintMin], ['deep', f.deepMin]];
  return modes.map(([mode, n]) =>
    action(`focus-${mode}`, t(mode), Timer, () => call('focus_start', { mode, label: '' }), {
      detail: t('minutes', { n }), keywords: 'fokus focus timer konzentration arbeiten work', ...(mode === 'pomodoro' ? { hotkey: app.settings.hotkeys.focus } : {}),
    }),
  );
}

/** What the companion can be told. Two animals in one window hear it together. */
function companionActions(): PaletteItem[] {
  const { appearance, companion: { toy, second } } = app.settings;
  const together = second.enabled && (!second.apart || !app.env.monitors.some((m) => m.index === second.monitor));
  const name = together ? t('both', { first: appearance.companion.name, second: second.look.name }) : appearance.companion.name;
  const mouse = toy === 'mouse';
  const list = [
    ['ball', toy === 'yarn' ? 'ball' : toy, mouse ? Rat : Volleyball, 'wolle spielen yarn play'],
    ['putAway', mouse ? 'mouseAway' : 'putAway', CircleOff, 'wolle entfernen aufräumen yarn remove tidy'],
    ['treat', 'treat', Cookie, 'füttern feed'],
    ['laser', 'laser', Crosshair, 'spielen play'],
    ['nap', together ? 'napBoth' : 'nap', Moon, 'schlaf sleep nap'],
  ] as const;
  return list.map(([act, text, glyph, keywords]) =>
    action(`companion-${act}`, t(text, { name }), glyph, () => call('companion_do', { act }), { keywords: `katze tier begleiter cat pet companion ${keywords}` }));
}

export function nextLook(looks: Look[], active: string | null): Look | undefined {
  return looks[(looks.findIndex((l) => l.id === active) + 1) % looks.length];
}

/** The appointment one could join now: from ten minutes before it starts until a quarter of an hour after. */
export const toJoin = (appointments: Appointment[], now: number): Appointment | undefined =>
  appointments.find((a) => a.joinName && !a.allDay && now >= a.startAt - 10 * 60_000 && now <= Math.min(a.endAt, a.startAt + 15 * 60_000));

export function actions({ focus, turbo, looks, discreet, workspaces, appointments }: ActionState): PaletteItem[] {
  const { settings } = app;
  const night = settings.nightLight.enabled;
  const { hideIcons } = settings.desktop;
  const panel = (id: Exclude<FlyoutId, 'palette' | 'text'>, glyph: Component, keywords: string) => action(id, t(id), glyph, () => {
    void call('flyout_toggle', { id });
    return 'stay';
  }, { keywords, hotkey: id === 'desktop' ? undefined : settings.hotkeys[id] });
  const next = nextLook(looks, settings.activeLook);
  const meeting = enabled('calendar') ? toJoin(appointments, Date.now()) : undefined;
  const isDiscreet = discreet?.status === 'on' || discreet?.status === 'partly';
  return [
    ...(meeting ? [action('join', t('join'), CalendarClock, () => call('appointment_join', { id: meeting.id }), {
      detail: `${formatDate(meeting.startAt, { hour: '2-digit', minute: '2-digit' })}, ${meeting.title}`, keywords: `termin kalender meeting appointment calendar ${meeting.joinName}`,
    })] : []),
    ...(enabled('focus') ? focusActions(focus) : []),
    ...(next ? [action('next-look', t('nextLook'), Shuffle, () => call('apply_look', { id: next.id, keep: [] }), { keywords: 'wechseln switch', hotkey: settings.hotkeys.nextLook, changesLook: true })] : []),
    action('undo-look', t('undoLook'), Undo, () => call('undo_look'), { keywords: 'zurück rückgängig back', changesLook: true }),
    action('turbo', t(turbo?.on ? 'turboOff' : 'turboOn'), Zap, () => call('turbo_set', { on: !turbo?.on }), { detail: t('turboDetail'), keywords: 'game mode spielmodus leistung performance' }),
    action('night-light', t(night ? 'nightOff' : 'nightOn'), Moon, () => patch({ nightLight: { enabled: !night } }), { keywords: 'nachtlicht blaufilter night light blue filter' }),
    ...(discreet && discreet.status !== 'unsupported' ? [action('discreet', t(isDiscreet ? 'discreetOff' : 'discreetOn'), EyeOff, () => call('discreet_set', { on: !isDiscreet }), {
      keywords: 'bildschirm teilen präsentation anruf share screen presentation call', hotkey: settings.hotkeys.discreet,
    })] : []),
    // The palette would be in the picture of the screen.
    action('screenshot', t('screenshot'), Camera, () => call('flyout_hide').then(() => call('screenshot')), { keywords: 'screenshot foto bildschirm schwärzen verpixeln snip redact', hotkey: settings.hotkeys.screenshot }),
    action('screen-text', t('screenText'), ScanText, () => call('flyout_hide').then(() => call('screen_text')), { keywords: 'ocr erkennen bild recognize picture', hotkey: settings.hotkeys.screenText }),
    ...(enabled('workspaces') ? workspaces.map((w) => action(`workspace-${w.id}`, t('workspace', { name: w.name }), PanelsTopLeft, () => call('workspace_start', { id: w.id }), {
      detail: t('workspaceDetail'), keywords: 'arbeitsbereich fenster anordnen workspace windows layout', hotkey: w.hotkey,
    })) : []),
    ...(hideIcons ? [panel('desktop', LayoutGrid, 'symbole icons dateien files papierkorb recycle bin')] : []),
    action('desktop-icons', t(hideIcons ? 'iconsShow' : 'iconsHide'), hideIcons ? Eye : EyeOff, () => patch({ desktop: { hideIcons: !hideIcons } }), { keywords: 'aufräumen verstecken tidy' }),
    ...(enabled('recorder') ? [action('record', t('record'), Video, () => call('open_recorder'), { keywords: 'aufnahme video screen capture recorder' })] : []),
    ...(enabled('widgets') ? [action('edit', t('edit'), LayoutGrid, () => call('set_edit_mode', { on: true }), { keywords: 'verschieben move add hinzufügen' })] : []),
    ...(enabled('clipboard') ? [panel('clipboard', ClipboardList, 'verlauf history einfügen paste')] : []),
    ...(enabled('shelf') ? [panel('shelf', Inbox, 'dateien files ablage')] : []),
    ...(enabled('mixer') ? [panel('mixer', SlidersVertical, 'ton sound audio mixer leiser lauter')] : []),
    ...(enabled('quick') ? [panel('quick', SlidersHorizontal, 'wlan wifi bluetooth helligkeit brightness ausschalten herunterfahren neu starten sperren shut down restart lock infobereich tray benachrichtigungen notifications')] : []),
    ...(enabled('media') ? [
      action('media-toggle', t('media'), Play, () => call('media_control', { action: 'playPause' }), { keywords: 'play pause spotify song' }),
      action('media-next', t('mediaNext'), SkipForward, () => call('media_control', { action: 'next' }), { keywords: 'song skip lied music musik' }),
    ] : []),
    ...(enabled('companion') ? companionActions() : []),
    ...(enabled('messages') ? settings.messages.filter((m) => m.enabled).map((m) => action(`message-${m.id}`, t('message', { name: m.name }), MessageCircle, () => call('messages_open', { id: m.id }), { keywords: 'nachrichten chat messages' })) : []),
    action('snippets', t('snippets'), TextQuote, () => call('open_hub', { page: 'capture', tab: 'snippets' }), { keywords: 'vorlage befehl platzhalter template command placeholder payload' }),
    // The page asks GitHub and shows the report. Only the hub may do either.
    action('update', t('update'), RefreshCw, () => call('open_hub', { page: 'about', tab: 'check' }), { keywords: 'neue version new aktualisieren upgrade' }),
    action('backup', t('backup'), Archive, () => call('open_hub', { page: 'settings', tab: 'restore' }), { keywords: 'sichern export import umzug restore' }),
    action('report', t('report'), Bug, () => call('open_hub', { page: 'about', tab: 'report' }), { keywords: 'fehler absturz bericht bug crash error' }),
  ];
}

/** Offered for any longer text: keep it instead of searching for it. */
export function saveActions(query: string): PaletteItem[] {
  const text = query.trim();
  if (text.length < 3) return [];
  return [
    { id: 'save:task', kind: 'save', name: t('task'), detail: text, icon: { glyph: SquareCheck }, run: () => items('tasks').save({ title: text }) },
    { id: 'save:note', kind: 'save', name: t('note'), detail: text, icon: { glyph: NotebookPen }, run: () => items('notes').save({ title: text.slice(0, 60), body: text }) },
  ];
}
