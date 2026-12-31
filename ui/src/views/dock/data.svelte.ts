// What the dock shows besides the settings.
import { call } from '$lib/ipc';
import { patch } from '$lib/state/app.svelte';
import { live } from '$lib/tools/live';
import type { AppWindow, FocusState, MediaState, PinnedApp, StartApp, UnreadState } from '$lib/types';

interface DockData {
  windows: AppWindow[];
  /** Window that had the focus last. The dock itself does not count. */
  focused: number | null;
  startMenu: StartApp[];
  media: MediaState | null;
  focus: FocusState | null;
  unread: UnreadState[];
}

export const data = $state<DockData>({ windows: [], focused: null, startMenu: [], media: null, focus: null, unread: [] });

function acceptWindows(windows: AppWindow[]): void {
  data.windows = windows;
  const focused = windows.find((w) => w.focused)?.hwnd;
  if (focused !== undefined) data.focused = focused;
  // A click into the dock takes the focus away from the app. That must not turn "minimise" into "activate".
  else if (!document.hasFocus() || !windows.some((w) => w.hwnd === data.focused && !w.minimized)) data.focused = null;
}

/** Saves the pinned apps. Entries may come straight from the settings, which are reactive objects. */
export const savePins = (pinned: PinnedApp[]): void => patch({ dock: { pinned: $state.snapshot(pinned) } });

const setMedia = (media: MediaState): void => {
  data.media = media;
};
const setFocus = (focus: FocusState): void => {
  data.focus = focus;
};
const setUnread = (unread: UnreadState[]): void => {
  data.unread = unread;
};

export function watchDock(): () => void {
  const stops = [
    live('windows', () => call('windows_list'), acceptWindows),
    live('media', () => call('media_state'), setMedia),
    live('focus', () => call('focus_state'), setFocus),
    live('messages:unread', () => call('messages_unread'), setUnread),
  ];
  call('apps_list').then(
    (apps) => {
      data.startMenu = apps;
    },
    (e: unknown) => console.info('apps_list', e),
  );
  return () => stops.forEach((stop) => stop());
}
