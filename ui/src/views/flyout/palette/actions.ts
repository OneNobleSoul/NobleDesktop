// Everything the palette can do besides starting programs.
import ClipboardList from '@lucide/svelte/icons/clipboard-list';
import Eye from '@lucide/svelte/icons/eye';
import EyeOff from '@lucide/svelte/icons/eye-off';
import Inbox from '@lucide/svelte/icons/inbox';
import LayoutGrid from '@lucide/svelte/icons/layout-grid';
import MessageCircle from '@lucide/svelte/icons/message-circle';
import Moon from '@lucide/svelte/icons/moon';
import NotebookPen from '@lucide/svelte/icons/notebook-pen';
import Pause from '@lucide/svelte/icons/pause';
import Play from '@lucide/svelte/icons/play';
import Shuffle from '@lucide/svelte/icons/shuffle';
import SkipForward from '@lucide/svelte/icons/skip-forward';
import SlidersHorizontal from '@lucide/svelte/icons/sliders-horizontal';
import SlidersVertical from '@lucide/svelte/icons/sliders-vertical';
import Square from '@lucide/svelte/icons/square';
import SquareCheck from '@lucide/svelte/icons/square-check';
import Timer from '@lucide/svelte/icons/timer';
import Undo from '@lucide/svelte/icons/undo-2';
import Video from '@lucide/svelte/icons/video';
import Zap from '@lucide/svelte/icons/zap';
import type { Component } from 'svelte';
import { call, items } from '$lib/ipc';
import { app, enabled, patch } from '$lib/state/app.svelte';
import { translator } from '$lib/state/i18n.svelte';
import type { FlyoutId, FocusMode, FocusState, Look, TurboState } from '$lib/types';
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
  message: ['{name} öffnen', 'Open {name}'],
  task: ['Als Aufgabe merken', 'Save as a task'],
  note: ['Als Notiz merken', 'Save as a note'],
});

export const UNDO_LOOK = 'action:undo-look';

export interface ActionState { focus: FocusState | null; turbo: TurboState | null; looks: Look[] }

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

export function nextLook(looks: Look[], active: string | null): Look | undefined {
  return looks[(looks.findIndex((l) => l.id === active) + 1) % looks.length];
}

export function actions({ focus, turbo, looks }: ActionState): PaletteItem[] {
  const { settings } = app;
  const night = settings.nightLight.enabled;
  const { hideIcons } = settings.desktop;
  const panel = (id: FlyoutId, glyph: Component, keywords: string) => action(id, t(id as Exclude<FlyoutId, 'palette'>), glyph, () => {
    void call('flyout_toggle', { id });
    return 'stay';
  }, { keywords, hotkey: id === 'desktop' ? undefined : settings.hotkeys[id] });
  const next = nextLook(looks, settings.activeLook);
  return [
    ...(enabled('focus') ? focusActions(focus) : []),
    ...(next ? [action('next-look', t('nextLook'), Shuffle, () => call('apply_look', { id: next.id, keep: [] }), { keywords: 'wechseln switch', hotkey: settings.hotkeys.nextLook, changesLook: true })] : []),
    action('undo-look', t('undoLook'), Undo, () => call('undo_look'), { keywords: 'zurück rückgängig back', changesLook: true }),
    action('turbo', t(turbo?.on ? 'turboOff' : 'turboOn'), Zap, () => call('turbo_set', { on: !turbo?.on }), { detail: t('turboDetail'), keywords: 'game mode spielmodus leistung performance' }),
    action('night-light', t(night ? 'nightOff' : 'nightOn'), Moon, () => patch({ nightLight: { enabled: !night } }), { keywords: 'nachtlicht blaufilter night light blue filter' }),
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
    ...(enabled('messages') ? settings.messages.filter((m) => m.enabled).map((m) => action(`message-${m.id}`, t('message', { name: m.name }), MessageCircle, () => call('messages_open', { id: m.id }), { keywords: 'nachrichten chat messages' })) : []),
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
