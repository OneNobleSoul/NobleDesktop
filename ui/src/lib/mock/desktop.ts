import type { DesktopItem } from '../types';
import type { Emit, Handlers } from './features';

const HOME = 'C:\\Users\\Demo\\Desktop\\';
const PUBLIC = 'C:\\Users\\Public\\Desktop\\';
const FOLDERS = ['Ausflüge', 'Bilder für die Wand', 'Entwürfe', 'Rezepte', 'Umzug', 'Werkstatt'];
const PROGRAMS = [
  'Explorer', 'Google Chrome', 'Musikschnitt', 'Obsidian', 'Paint', 'Rechner', 'Spotify', 'Steuerprogramm 2026', 'Terminal', 'Videoschnitt Werkzeugkasten', 'Visual Studio Code', 'Zeichenbrett',
];
const FILES = [
  'Angebot Regal.pdf', 'Einkaufsliste.txt', 'Fahrplan.pdf', 'Foto vom See.jpg', 'Grundriss Wohnung mit Maßen und Steckdosen.pdf', 'Haushaltsbuch.xlsx', 'Lieder für die Fahrt.zip', 'Notizen zum Gespräch.docx',
  'Packliste.txt', 'Regal Skizze 3.png', 'Sicherung Januar.zip', 'Tonprobe.wav', 'Vortrag.pptx', 'Wandfarben.png', 'Zeitlupe Möwe.mp4',
];

/** `?desktop=error` shows a desktop that cannot be read, `?desktop=full` one with 500 entries. */
export function desktopMock(_emit: Emit, empty: boolean): Handlers<'desktop_items' | 'recycle_bin_open'> {
  const state = new URLSearchParams(typeof location === 'undefined' ? '' : location.search).get('desktop');
  const files = state === 'full' ? [...FILES, ...Array.from({ length: 467 }, (_, i) => `Zettel ${i + 1}.txt`)] : FILES;
  const items: DesktopItem[] = [
    ...FOLDERS.map((name) => ({ path: HOME + name, name, kind: 'folder' as const })),
    ...PROGRAMS.map((name) => ({ path: `${PUBLIC}${name}.lnk`, name, kind: 'program' as const })),
    ...files.map((name) => ({ path: HOME + name, name, kind: 'file' as const })),
  ];
  return {
    desktop_items: () => {
      if (state === 'error') throw new Error('read_dir failed (0x80070005)');
      return empty ? [] : structuredClone(items);
    },
    recycle_bin_open: () => {},
  };
}
