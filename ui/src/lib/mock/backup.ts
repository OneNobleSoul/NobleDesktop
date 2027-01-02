import type { BackupNote, BackupPartInfo, BackupPreview, BackupProgress, BackupResult, BackupState } from '../types';
import type { Emit, Handlers } from './features';
import { later, param } from './tools';

const MB = 1024 ** 2;
const parts: BackupPartInfo[] = [
  { id: 'settings', items: 1, bytes: 21_400 },
  { id: 'looks', items: 2, bytes: 9800 },
  { id: 'notes', items: 5, bytes: 14_200 },
  { id: 'lists', items: 9, bytes: 6100 },
  { id: 'snippets', items: 3, bytes: 2400 },
  { id: 'boards', items: 2, bytes: 48.3 * MB },
  { id: 'media', items: 3, bytes: 212 * MB },
  { id: 'widgets', items: 2, bytes: 1.1 * MB },
  { id: 'workspaces', items: 3, bytes: 3900 },
];
const note = (id: BackupNote['id'], count: number, ...items: string[]): BackupNote => ({ id, count, items });

const preview: BackupPreview = {
  createdAt: Date.now() - 6 * 864e5, version: '0.1.0',
  parts: parts.map((p) => (p.id === 'notes' ? { ...p, items: 38, bytes: 96_000 } : p)),
  leftOut: [note('calendars', 2), note('mediaMissing', 1)],
  remarks: [
    note('services', 1, 'Matrix (matrix.example.org)'), note('modulesOn', 2, 'messages', 'notifications'), note('weatherOn', 1), note('turboApps', 2, 'discord.exe', 'steam.exe'),
    note('guardCloses', 1), note('secretsRecorded', 1), note('taskbarHidden', 1), note('iconsHidden', 1), note('pointerChanged', 1), note('widgets', 2, 'Sanduhr 1.2 (Mira)', 'Gezeiten 0.4'), note('workspaces', 3, 'Coden', 'Schreiben', 'Pentest'), note('damaged', 1),
  ],
};
/** As much as a backup can say, with names that are one long word. */
const full: BackupPreview = {
  ...preview,
  parts: parts.map((p) => ({ ...p, items: p.id === 'settings' ? 1 : p.items * 1234, bytes: p.bytes * 9 })),
  remarks: [
    note('services', 31, ...Array.from({ length: 20 }, (_, i) => `Dienst${i + 1} (${'sehr-lang-'.repeat(4)}${i}.example.org)`)),
    ...preview.remarks.slice(1), note('unknownParts', 2, 'recipes', 'timelines'),
  ],
};
const imported: BackupResult = { ok: true, undone: false, pending: false, parts: preview.parts, notes: [note('paths', 4), note('kept', 3), note('monitors', 2), note('hotkeys', 1)] };
const nothing: BackupResult = { ok: false, undone: false, pending: false, parts: [], notes: [] };
const results: Record<string, BackupResult> = {
  result: imported,
  failed: nothing,
  pending: { ...nothing, pending: true },
  undone: { ...imported, undone: true, notes: [] },
};

/**
 * `?backup=result`, `failed`, `pending` and `undone` are the state after the restart. With `damaged` no file
 * can be opened, `full` shows a lot, `unsaved` refuses the restart and `offline` has no answer for the page.
 */
export function backupMock(
  emit: Emit,
  empty: boolean,
): Handlers<
  | 'backup_state' | 'backup_create' | 'backup_open' | 'backup_import' | 'backup_close' | 'backup_cancel' | 'backup_undo' | 'backup_undo_delete'
> {
  const mode = param('backup');
  const undo = { importedAt: Date.now() - 60_000, undone: mode === 'undone', bytes: 262 * MB };
  const state: BackupState = {
    parts: empty ? parts.slice(0, 1) : mode === 'full' ? full.parts : parts, lastAt: empty ? 0 : Date.now() - 19 * 864e5,
    undo: ['result', 'undone'].includes(mode) ? undo : null, result: results[mode] ?? null,
  };
  let isCancelled = false;
  let isOpen = false;
  const work = async (stages: BackupProgress['stage'][], total: number) => {
    isCancelled = false;
    for (const stage of stages) {
      for (let i = 0; i <= 10; i++) {
        if (isCancelled) throw new Error('cancelled');
        emit('backup:progress', { stage, done: (total * i) / 10, total });
        await later(null, 120);
      }
    }
  };
  const sum = (list: BackupPartInfo[]) => list.reduce((bytes, p) => bytes + p.bytes, 0);

  return {
    backup_state: () => {
      if (mode === 'offline') throw new Error('access denied');
      return structuredClone(state);
    },
    backup_create: async ({ parts: wanted }) => {
      if (!wanted.length) throw new Error('choose at least one part');
      const bytes = sum(state.parts.filter((p) => wanted.includes(p.id)));
      await work(['collect', 'write'], bytes);
      state.lastAt = Date.now();
      return { path: 'D:\\Sicherungen\\NobleDesktop.zip', bytes: bytes * 0.97, leftOut: [note('calendars', 2), ...(wanted.includes('media') ? [note('mediaMissing', 1)] : [])] };
    },
    backup_open: async () => {
      await work(['check'], sum(preview.parts));
      if (mode === 'damaged') throw new Error('the backup is damaged');
      isOpen = true;
      return structuredClone(mode === 'full' ? full : preview);
    },
    // The real app restarts here and shows the result afterwards.
    backup_import: async ({ parts: wanted }) => {
      if (!isOpen) throw new Error('no backup is open');
      const taken = preview.parts.filter((p) => wanted.includes(p.id));
      await work(['unpack'], sum(taken));
      if (mode === 'unsaved') throw new Error('the hub has unsaved work');
      Object.assign(state, { undo: { ...undo, importedAt: Date.now(), undone: false }, result: { ...imported, parts: taken } });
    },
    backup_close: () => {
      isOpen = false;
      if (state.result?.pending) state.result = null;
    },
    backup_cancel: () => void (isCancelled = true),
    backup_undo: () => {
      if (!state.undo) throw new Error('there is nothing to undo');
      const undone = !state.undo.undone;
      Object.assign(state, { undo: { ...state.undo, importedAt: Date.now(), undone }, result: { ...imported, undone, notes: [] } });
    },
    backup_undo_delete: () => void (state.undo = null),
  };
}
