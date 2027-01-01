import type { Component } from 'svelte';
import AppWindow from '@lucide/svelte/icons/app-window';
import BrushCleaning from '@lucide/svelte/icons/brush-cleaning';
import Cat from '@lucide/svelte/icons/cat';
import Download from '@lucide/svelte/icons/download';
import ClipboardList from '@lucide/svelte/icons/clipboard-list';
import Gamepad from '@lucide/svelte/icons/gamepad-2';
import HardDrive from '@lucide/svelte/icons/hard-drive';
import ImageIcon from '@lucide/svelte/icons/image';
import Info from '@lucide/svelte/icons/info';
import Layers from '@lucide/svelte/icons/layers';
import LayoutGrid from '@lucide/svelte/icons/layout-grid';
import NotebookPen from '@lucide/svelte/icons/notebook-pen';
import PanelBottom from '@lucide/svelte/icons/panel-bottom';
import PanelsTopLeft from '@lucide/svelte/icons/panels-top-left';
import Settings from '@lucide/svelte/icons/settings';
import ShieldBan from '@lucide/svelte/icons/shield-ban';
import Shapes from '@lucide/svelte/icons/shapes';
import Sparkles from '@lucide/svelte/icons/sparkles';
import Timer from '@lucide/svelte/icons/timer';
import type { HubPage, LocalText } from '$lib/types';

export type PageGroup = 'style' | 'daily' | 'system' | 'app';

export interface PageDef {
  id: HubPage;
  group: PageGroup;
  name: LocalText;
  icon: Component;
  load: () => Promise<{ default: Component }>;
}

export const pages: PageDef[] = [
  { id: 'looks', group: 'style', name: 'Looks', icon: Sparkles, load: () => import('./pages/looks/Looks.svelte') },
  { id: 'wallpaper', group: 'style', name: { de: 'Hintergrund', en: 'Wallpaper' }, icon: ImageIcon, load: () => import('./pages/wallpaper/Wallpaper.svelte') },
  { id: 'surface', group: 'style', name: { de: 'Oberfläche', en: 'Surface' }, icon: Layers, load: () => import('./pages/surface/Surface.svelte') },
  { id: 'widgets', group: 'style', name: 'Widgets', icon: LayoutGrid, load: () => import('./pages/widgets/Widgets.svelte') },
  { id: 'companion', group: 'style', name: { de: 'Begleiter', en: 'Companion' }, icon: Cat, load: () => import('./pages/companion/CompanionPage.svelte') },
  { id: 'dock', group: 'style', name: 'Dock', icon: PanelBottom, load: () => import('./pages/dock/DockPage.svelte') },
  { id: 'focus', group: 'daily', name: { de: 'Fokus', en: 'Focus' }, icon: Timer, load: () => import('./pages/focus/Focus.svelte') },
  { id: 'notes', group: 'daily', name: { de: 'Notizen und Kalender', en: 'Notes and calendar' }, icon: NotebookPen, load: () => import('./pages/notes/Notes.svelte') },
  { id: 'board', group: 'daily', name: { de: 'Pinnwand', en: 'Board' }, icon: Shapes, load: () => import('./pages/board/Board.svelte') },
  { id: 'workspaces', group: 'daily', name: { de: 'Arbeitsbereiche', en: 'Workspaces' }, icon: PanelsTopLeft, load: () => import('./pages/workspaces/Workspaces.svelte') },
  { id: 'games', group: 'daily', name: { de: 'Spiele', en: 'Games' }, icon: Gamepad, load: () => import('./pages/games/Games.svelte') },
  { id: 'downloads', group: 'daily', name: 'Downloads', icon: Download, load: () => import('./pages/downloads/Downloads.svelte') },
  { id: 'capture', group: 'daily', name: { de: 'Aufnahme und Ablage', en: 'Capture and shelf' }, icon: ClipboardList, load: () => import('./pages/capture/Capture.svelte') },
  { id: 'cleanup', group: 'system', name: { de: 'Aufräumen', en: 'Clean up' }, icon: BrushCleaning, load: () => import('./pages/cleanup/Cleanup.svelte') },
  { id: 'disk', group: 'system', name: { de: 'Speicherplatz', en: 'Disk space' }, icon: HardDrive, load: () => import('./pages/disk/Disk.svelte') },
  { id: 'apps', group: 'system', name: { de: 'Programme', en: 'Programs' }, icon: AppWindow, load: () => import('./pages/apps/Apps.svelte') },
  { id: 'blocker', group: 'system', name: { de: 'Websperre', en: 'Site blocker' }, icon: ShieldBan, load: () => import('./pages/blocker/Blocker.svelte') },
  { id: 'settings', group: 'app', name: { de: 'Einstellungen', en: 'Settings' }, icon: Settings, load: () => import('./pages/settings/SettingsPage.svelte') },
  { id: 'about', group: 'app', name: { de: 'Über NobleDesktop', en: 'About NobleDesktop' }, icon: Info, load: () => import('./pages/about/About.svelte') },
];

export const pageDef = (id: HubPage): PageDef => pages.find((p) => p.id === id) ?? pages[0]!;
export const isPage = (id: string | null): id is HubPage => pages.some((p) => p.id === id);
