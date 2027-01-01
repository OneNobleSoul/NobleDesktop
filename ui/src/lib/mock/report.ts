import type { Emit, Handlers } from './features';
import { later } from './tools';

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
  off: guard, messages, nightLight, lyrics, notifications

Look
  scene nightRain, material frostedGlass, effect rain, companion cat, cursor system
  dock at the bottom, 44 px, taskbar hidden, no autohide
  widgets: clock 1, weather 1, tasks 1, guest 1

Hotkeys
  changed: palette
  taken by another program: none

Numbers
  notes 5, boards 2, own looks 1, services 1, pinned apps 7

Log
  2026-12-30 09:12:04 start 0.1.0
  2026-12-30 09:12:09 weather: no connection
  2026-12-30 09:31:50 monitors changed: 2
  2026-12-30 09:44:17 script in hub: TypeError
  2026-12-30 09:52:33 files: <path>.txt (os error 5)
`;

export function reportMock(_emit: Emit, _empty: boolean): Handlers<'report_build' | 'report_save' | 'ui_error'> {
  return {
    report_build: ({ renderer }) => later(report(renderer), 500),
    report_save: () => 'C:\\Users\\Demo\\Documents\\NobleDesktop problem report.txt',
    ui_error: ({ view, message }) => console.warn(`script in ${view}: ${message}`),
  };
}
