import type { FileHit, FileIndexState, FileKind } from '../types';
import type { Emit, Handlers } from './features';

const HOME = 'C:\\Users\\Demo\\';
const PERSONAL = ['Desktop', 'Documents', 'Downloads', 'Pictures', 'Music', 'Videos'].map((name) => HOME + name);
const MINUTE = 60_000;
const DAY = 24 * 60 * MINUTE;

/** Path, kind, size in KB and age in days. */
const FILES: [path: string, kind: FileKind, size: number, days: number][] = [
  ['Pictures\\Moodboards', 'folder', 0, 2],
  ['Pictures\\Moodboards\\Moodboard Studio final.jpg', 'image', 2_140, 0.05],
  ['Pictures\\Moodboards\\Mood Abendlicht.png', 'image', 6_300, 6],
  ['Pictures\\Urlaub\\Nordsee\\IMG_2041 Möwe.jpg', 'image', 4_820, 170],
  ['Pictures\\Urlaub\\Nordsee\\IMG_2042 Düne.jpg', 'image', 5_110, 170],
  ['Videos\\Schnitt\\Moodvideo Rohfassung.mp4', 'video', 842_000, 11],
  ['Music\\Beats\\Mood Bass 92 bpm.wav', 'audio', 31_400, 3],
  ['Documents\\Studio\\Moodboard Küche.docx', 'document', 48, 34],
  ['Documents\\Studio\\Angebote\\2026\\Küche Hofmann\\Moodboard Maße und Farben.pdf', 'document', 2_460, 420],
  ['Documents\\Steuer\\Rechnungen 2026', 'folder', 0, 9],
  ['Documents\\Steuer\\Rechnungen 2026\\Rechnung 0317 Hofmann.pdf', 'document', 212, 9],
  ['Documents\\Steuer\\Rechnungen 2025\\Rechnung 0291 Straßenfest.pdf', 'document', 187, 380],
  ['Documents\\Entwurf alt.pdf', 'document', 2_400, 60],
  ['Downloads\\setup-werkzeug.exe', 'other', 31_000, 1.2],
  ['Downloads\\Schriften.zip', 'other', 12_800, 25],
  ['Desktop\\Spotify.lnk', 'other', 2, 90],
];

const plain = (text: string) => text.toLowerCase().replace(/[äöü]/g, (c) => ({ ä: 'ae', ö: 'oe', ü: 'ue' })[c]!).replaceAll('ß', 'ss');

/** Without an index right after the installation. One file cannot be opened, because it is gone. */
export function filesMock(emit: Emit, empty: boolean): Handlers<'files_search' | 'files_state' | 'files_rescan' | 'file_open'> {
  const start = Date.now();
  const files = FILES.map(([path, kind, size, days]): FileHit => ({ name: path.split('\\').pop()!, path: HOME + path, kind, size: size * 1024, modifiedAt: start - days * DAY }));
  let state: FileIndexState = empty
    ? { ready: false, scanning: true, full: false, count: 0, scannedAt: 0, folders: PERSONAL }
    : { ready: true, scanning: false, full: false, count: 18_240, scannedAt: start - 3 * MINUTE, folders: PERSONAL };
  const rank = (file: FileHit, query: string) => (plain(file.name).startsWith(query) ? 0 : 1) + (file.kind === 'folder' ? 0 : 0.5);
  const missing = HOME + 'Documents\\Entwurf alt.pdf';

  return {
    files_search: ({ query, kind, limit }) => {
      const words = plain(query).split(/[\s_-]+/).filter(Boolean);
      const matches = (file: FileHit) => words.some((w) => plain(file.name).includes(w)) && words.every((w) => plain(file.path).includes(w));
      return empty ? [] : files.filter((f) => (!kind || f.kind === kind) && matches(f)).sort((a, b) => rank(a, words[0]!) - rank(b, words[0]!)).slice(0, limit);
    },
    files_state: () => state,
    files_rescan: async () => {
      const { app } = await import('../state/app.svelte');
      const chosen = [...app.settings.files.folders];
      emit('files', (state = { ...state, scanning: true, folders: chosen.length ? chosen : PERSONAL }));
      setTimeout(() => {
        // Drives other than C: are not connected.
        const folders = state.folders.filter((folder) => folder.startsWith('C:'));
        emit('files', (state = { ready: true, scanning: false, full: false, count: folders.length * 3_040, scannedAt: Date.now(), folders }));
      }, 900);
    },
    file_open: ({ path }) => {
      if (path === missing) throw new Error(`${path} does not exist`);
    },
  };
}
