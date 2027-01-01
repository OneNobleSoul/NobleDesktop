import type { Emit, Handlers } from './features';
import { later, param } from './tools';

/** In the form of `noble_core::report`. */
const report = (renderer: string) => `NobleDesktop problem report

App
  version 0.1.0, running for 41 minutes
  the last run ended normally
  Windows 10.0.26100, WebView2 152.0.3500.10, language de

Monitors
  0: 2560 x 1440 at 0,0, scale 1.25, primary
  1: 1920 x 1080 at 2560,180, scale 1

Graphics
  NVIDIA GeForce RTX 4060, driver 32.0.16.1047
  renderer: ${renderer || 'unknown'}

Modules
  on: wallpaper, widgets, dock, clipboard, shelf, mixer, focus, reminders, island, quick, files, board, calendar
  off: effects, companion, cursor, guard, messages, nightLight, recorder, media, lyrics, notifications, downloads, workspaces

Look
  scene aurora, material frostedGlass, effect rain
  companion midnight roam, cursor system 32 px
  widgets: clock 1, other 1, tasks 1, weather 1

Dock
  bottom, 44 px, taskbar hidden, always there

Performance
  30 pictures per second, scale 0.75
  pauses for: full screen, battery, covered

Start and discreet mode
  with Windows: yes, hidden: no
  asks for new versions: no
  discreet: no, in calls: no

Hotkeys
  changed: palette
  taken by another program: none

Changed in Windows
  taskbar for 12 days, autostart for 12 days

Numbers
  tasks 9, notes 5, habits 3, reminders 1, reading 4, shelf 2, clipboard 212, boards 2, own looks 1, own widgets 1, workspaces 2, calendars 1, message services 1, pinned apps 7, blocked sites 0

Log
  2026-12-30 09:12:04 NobleDesktop 0.1.0 starts on Windows build 26100
  2026-12-30 09:12:09 weather: no connection
  2026-12-30 09:31:50 monitors: 2560x1440@1.25 1920x1080@1
  2026-12-30 09:44:17 script in hub: TypeError: x is not a function
  2026-12-30 09:52:33 files: <path>.txt: Access is denied. (os error 5)
`;

/** With `?report=error` no report can be made, with `?report=long` the log is full. */
export function reportMock(_emit: Emit, _empty: boolean): Handlers<'report_build' | 'report_save' | 'ui_error'> {
  return {
    report_build: async ({ renderer }) => {
      await later(null, 500);
      if (param('report') === 'error') throw new Error('the task was stopped');
      const more = param('report') === 'long' ? '  2026-12-30 10:00:00 weather: no connection\n'.repeat(200) : '';
      return report(renderer) + more;
    },
    report_save: () => 'C:\\Users\\Demo\\Documents\\NobleDesktop problem report.txt',
    ui_error: ({ view, message }) => console.warn(`script in ${view}: ${message}`),
  };
}
