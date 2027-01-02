// Entries of the context menus.
import type { Component } from 'svelte';
import ArrowDownToLine from '@lucide/svelte/icons/arrow-down-to-line';
import AppWindowIcon from '@lucide/svelte/icons/app-window';
import MessageCircle from '@lucide/svelte/icons/message-circle';
import Minus from '@lucide/svelte/icons/minus';
import PanelsTopLeft from '@lucide/svelte/icons/panels-top-left';
import Pause from '@lucide/svelte/icons/pause';
import Pin from '@lucide/svelte/icons/pin';
import PinOff from '@lucide/svelte/icons/pin-off';
import Play from '@lucide/svelte/icons/play';
import Plus from '@lucide/svelte/icons/plus';
import Settings from '@lucide/svelte/icons/settings-2';
import SkipForward from '@lucide/svelte/icons/skip-forward';
import Square from '@lucide/svelte/icons/square';
import X from '@lucide/svelte/icons/x';
import { attempt } from '$lib/components/toast.svelte';
import { call } from '$lib/ipc';
import { app, patch } from '$lib/state/app.svelte';
import { translator } from '$lib/state/i18n.svelte';
import type { DockEdge, FocusState, HubPage, MessageService, StartApp, UnreadState } from '$lib/types';
import { savePins } from './data.svelte';
import { isWorkspace, pinFrom, type DockApp } from './groups';

export type MenuEntry =
  | { kind: 'line' }
  | { kind: 'title'; text: string }
  | { kind: 'choice'; label: string; options: { label: string; active: boolean; run: () => void }[] }
  | {
      kind: 'action';
      label: string;
      icon?: Component;
      run: () => void;
      checked?: boolean;
      muted?: boolean;
      count?: number;
      /** Small second button at the end of the row. */
      aside?: { label: string; run: () => void };
    };

const t = translator({
  open: ['Öffnen', 'Open'],
  start: ['Starten', 'Start'],
  workspaces: ['Arbeitsbereiche', 'Workspaces'],
  another: ['Neues Fenster', 'New window'],
  pin: ['Anheften', 'Pin'],
  unpin: ['Lösen', 'Unpin'],
  minimize: ['Minimieren', 'Minimise'],
  close: ['Fenster schließen', 'Close window'],
  closeAll: ['Alle {n} Fenster schließen', 'Close all {n} windows'],
  closeOne: ['„{title}“ schließen', 'Close “{title}”'],
  untitled: ['Ohne Titel', 'Untitled'],
  position: ['Position', 'Position'],
  bottom: ['Unten', 'Bottom'],
  left: ['Links', 'Left'],
  right: ['Rechts', 'Right'],
  top: ['Oben', 'Top'],
  autohide: ['Automatisch ausblenden', 'Hide automatically'],
  everywhere: ['Auf allen Bildschirmen', 'On all screens'],
  magnify: ['Symbole vergrößern', 'Magnify icons'],
  settings: ['Dock einstellen', 'Dock settings'],
  pause: ['Pause', 'Pause'],
  resume: ['Weiter', 'Resume'],
  skip: ['Phase überspringen', 'Skip phase'],
  stop: ['Beenden', 'Stop'],
  messages: ['Nachrichten', 'Messages'],
});

/** A menu to open. `at` is its place along the bar, measured from the middle. */
export interface MenuRequest { slot: HTMLElement | null; label: string; entries: MenuEntry[]; at: number }

const line: MenuEntry = { kind: 'line' };

function workspaceMenu({ name, target, pinned }: DockApp): MenuEntry[] {
  return [
    { kind: 'title', text: name },
    { kind: 'action', label: t('start'), icon: Play, run: () => void attempt(() => call('app_launch', { target })) },
    { kind: 'action', label: t('workspaces'), icon: PanelsTopLeft, run: () => void attempt(() => call('open_hub', { page: 'workspaces' })) },
    { kind: 'action', label: t('unpin'), icon: PinOff, run: () => savePins(app.settings.dock.pinned.filter((p) => p.id !== pinned?.id)) },
  ];
}

export function appMenu(entry: DockApp, startMenu: StartApp[]): MenuEntry[] {
  if (isWorkspace(entry)) return workspaceMenu(entry);
  const { windows, pinned } = entry;
  const out: MenuEntry[] = [{ kind: 'title', text: entry.name }];
  for (const w of windows) {
    const title = w.title || t('untitled');
    out.push({
      kind: 'action', label: title, icon: w.minimized ? ArrowDownToLine : AppWindowIcon, muted: w.minimized,
      run: () => void attempt(() => call('window_activate', { hwnd: w.hwnd })),
      ...(windows.length > 1 ? { aside: { label: t('closeOne', { title }), run: () => void attempt(() => call('window_close', { hwnd: w.hwnd })) } } : {}),
    });
  }
  if (windows.length) out.push(line);
  out.push({ kind: 'action', label: t(windows.length ? 'another' : 'open'), icon: Plus, run: () => void attempt(() => call('app_launch', { target: entry.target })) });
  const pins = app.settings.dock.pinned;
  if (pinned) out.push({ kind: 'action', label: t('unpin'), icon: PinOff, run: () => savePins(pins.filter((p) => p.id !== pinned.id)) });
  else out.push({ kind: 'action', label: t('pin'), icon: Pin, run: () => savePins([...pins, pinFrom(entry, startMenu)]) });
  if (!windows.length) return out;
  const [first] = windows;
  if (windows.length === 1 && first && !first.minimized) out.push({ kind: 'action', label: t('minimize'), icon: Minus, run: () => void attempt(() => call('window_minimize', { hwnd: first.hwnd })) });
  out.push(line, {
    kind: 'action', icon: X, label: windows.length > 1 ? t('closeAll', { n: windows.length }) : t('close'),
    run: () => void attempt(async () => void (await Promise.all(windows.map((w) => call('window_close', { hwnd: w.hwnd }))))),
  });
  return out;
}

export function dockMenu(openHub: (page: HubPage) => void): MenuEntry[] {
  const { dock } = app.settings.appearance;
  const { autohide, screens } = app.settings.dock;
  const everywhere = screens === 'all';
  return [
    {
      kind: 'choice', label: t('position'),
      options: (['left', 'bottom', 'top', 'right'] as const satisfies DockEdge[]).map((edge) => ({ label: t(edge), active: dock.edge === edge, run: () => patch({ appearance: { dock: { edge } } }) })),
    },
    line,
    { kind: 'action', label: t('autohide'), checked: autohide, run: () => patch({ dock: { autohide: !autohide } }) },
    ...(app.env.monitors.length > 1 ? [{ kind: 'action', label: t('everywhere'), checked: everywhere, run: () => patch({ dock: { screens: everywhere ? 'main' : 'all' } }) } as const] : []),
    { kind: 'action', label: t('magnify'), checked: dock.magnify, run: () => patch({ appearance: { dock: { magnify: !dock.magnify } } }) },
    line,
    { kind: 'action', label: t('settings'), icon: Settings, run: () => openHub('dock') },
  ];
}

export function focusMenu(focus: FocusState): MenuEntry[] {
  return [
    ...(focus.label ? [{ kind: 'title', text: focus.label } as const] : []),
    { kind: 'action', label: t(focus.running ? 'pause' : 'resume'), icon: focus.running ? Pause : Play, run: () => void attempt(() => call('focus_toggle')) },
    { kind: 'action', label: t('skip'), icon: SkipForward, run: () => void attempt(() => call('focus_skip')) },
    { kind: 'action', label: t('stop'), icon: Square, run: () => void attempt(() => call('focus_stop')) },
  ];
}

export function messagesMenu(services: MessageService[], unread: UnreadState[]): MenuEntry[] {
  return [
    { kind: 'title', text: t('messages') },
    ...services.map((s): MenuEntry => ({
      kind: 'action', label: s.name, icon: MessageCircle, count: unread.find((u) => u.id === s.id)?.count ?? 0, run: () => void attempt(() => call('messages_open', { id: s.id })),
    })),
  ];
}
