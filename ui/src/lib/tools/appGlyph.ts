// Neutral symbols for common kinds of programs. Used while Windows has no icon to offer.
import type { Component } from 'svelte';
import Calculator from '@lucide/svelte/icons/calculator';
import CodeXml from '@lucide/svelte/icons/code-xml';
import Folder from '@lucide/svelte/icons/folder';
import Gamepad from '@lucide/svelte/icons/gamepad-2';
import Globe from '@lucide/svelte/icons/globe';
import Mail from '@lucide/svelte/icons/mail';
import MessageCircle from '@lucide/svelte/icons/message-circle';
import Music from '@lucide/svelte/icons/music';
import NotebookPen from '@lucide/svelte/icons/notebook-pen';
import Paintbrush from '@lucide/svelte/icons/paintbrush';
import Settings from '@lucide/svelte/icons/settings';
import Terminal from '@lucide/svelte/icons/terminal';
import Volume2 from '@lucide/svelte/icons/volume-2';

const KINDS: [words: string[], glyph: Component][] = [
  [['explorer', 'dateien', 'files'], Folder],
  [['chrome', 'firefox', 'edge', 'msedge', 'browser', 'opera', 'vivaldi', 'brave'], Globe],
  [['code', 'studio', 'rider', 'idea', 'webstorm', 'sublime'], CodeXml],
  [['spotify', 'musik', 'music', 'itunes', 'tidal', 'foobar2000'], Music],
  [['terminal', 'cmd', 'powershell', 'pwsh', 'konsole', 'windowsterminal'], Terminal],
  [['rechner', 'calculator', 'calc'], Calculator],
  [['paint', 'mspaint', 'krita', 'gimp', 'photoshop', 'figma'], Paintbrush],
  [['obsidian', 'notizen', 'notes', 'notepad', 'editor', 'onenote'], NotebookPen],
  [['steam', 'epic', 'gog', 'games', 'spiele'], Gamepad],
  [['discord', 'teams', 'slack', 'whatsapp', 'telegram', 'signal'], MessageCircle],
  [['outlook', 'thunderbird', 'mail'], Mail],
  [['einstellungen', 'settings'], Settings],
  [['systemsounds'], Volume2],
];

export function appGlyph(name: string): Component | null {
  const words = name.toLowerCase().replace(/\.(exe|lnk)$/, '').split(/[^\p{L}\p{N}]+/u);
  return KINDS.find(([known]) => words.some((w) => known.includes(w)))?.[1] ?? null;
}

export const initial = (name: string): string => /[\p{L}\p{N}]/u.exec(name)?.[0].toUpperCase() ?? '?';

/** Stable number for a name, so a program keeps its colour. */
export function tint(name: string, count: number): number {
  let hash = 7;
  for (const c of name.toLowerCase()) hash = (hash * 31 + c.codePointAt(0)!) >>> 0;
  return hash % count;
}
