import type { FileHit } from '../types';
import type { Emit, Handlers } from './features';

export function filesMock(_emit: Emit, _empty: boolean): Handlers<'files_search' | 'files_state' | 'files_rescan' | 'file_open'> {
  const home = 'C:\\Users\\Demo\\';
  const files: FileHit[] = [
    ['Pictures\\Raum', 'folder', 0], ['Pictures\\Raum\\Moodboard final.jpg', 'image', 2.1e6], ['Videos\\Moodvideo.mp4', 'video', 84e6],
    ['Music\\Mood Bass.wav', 'audio', 12e6], ['Documents\\Moodboard Küche.docx', 'document', 48e3], ['Documents\\Entwurf.pdf', 'document', 2.4e6],
    ['Downloads\\setup.zip', 'other', 31e6],
  ].map(([path, kind, size]) => ({ name: String(path).split('\\').pop()!, path: home + path, kind: kind as FileHit['kind'], size: Number(size), modifiedAt: Date.now() - 864e5 }));
  return {
    files_search: ({ query, kind, limit }) =>
      files.filter((f) => (!kind || f.kind === kind) && f.name.toLowerCase().includes(query.trim().toLowerCase())).slice(0, limit),
    files_state: () => ({ ready: true, scanning: false, count: 18_240, scannedAt: Date.now() - 60_000, folders: ['Desktop', 'Documents', 'Downloads'].map((f) => home + f) }),
    files_rescan: () => {},
    file_open: () => {},
  };
}
