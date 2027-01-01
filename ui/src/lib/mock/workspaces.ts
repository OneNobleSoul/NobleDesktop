import type { Workspace, WorkspaceDraftEntry, WorkspaceEntry, WorkspaceOutcome, WorkspaceState, WorkspaceWindow } from '../types';
import type { Emit, Handlers } from './features';
import { later } from './tools';

const place = (index: number, x: number, y: number, w: number, h: number, state: WorkspaceWindow['state'] = 'normal'): WorkspaceWindow => ({
  monitor: { name: index ? 'LG HDR 4K' : 'DELL U2720Q', nth: 0, index, primary: index === 0 }, x, y, w, h, state,
});
const entry = (id: string, name: string, window: WorkspaceWindow | null, fields: Partial<WorkspaceEntry> = {}): WorkspaceEntry => ({
  id, kind: 'app', name, target: `C:\\Program Files\\${name}\\${name}.exe`, args: '', identity: '', window, ...fields,
});

const samples: Workspace[] = [
  {
    id: 'coden', name: 'Coden', look: 'nachtschicht', hotkey: 'Ctrl+Alt+1', confirmed: true,
    entries: [
      entry('a', 'Visual Studio Code', place(0, 0, 0, 0.6, 1), { args: '"C:\\Projekte\\noble"' }),
      entry('b', 'Terminal', place(0, 0.6, 0.5, 0.4, 0.5)),
      entry('c', 'Google Chrome', place(1, 0, 0, 1, 1, 'maximized')),
      entry('d', 'noble', null, { kind: 'folder', target: 'C:\\Projekte\\noble' }),
    ],
  },
  {
    id: 'schreiben', name: 'Schreiben', look: '', hotkey: '', confirmed: true,
    entries: [
      entry('a', 'Obsidian', place(0, 0.15, 0, 0.7, 1)),
      entry('b', 'Spotify', place(1, 0.5, 0.5, 0.5, 0.5, 'minimized')),
      entry('c', 'Wörterbuch', null, { kind: 'url', target: 'https://www.dwds.de/' }),
    ],
  },
  {
    id: 'pentest', name: 'Pentest', look: '', hotkey: '', confirmed: false,
    entries: [
      entry('a', 'Burp Suite', place(0, 0, 0, 0.5, 1), { args: '--project-file="D:\\Labor\\ziel.burp"' }),
      entry('b', 'Wireshark', place(0, 0.5, 0, 0.5, 1)),
    ],
  },
];

const open: WorkspaceDraftEntry[] = [
  { ...entry('w1', 'Google Chrome', place(0, 0, 0, 0.5, 1)), title: 'NobleDesktop – GitHub', minimized: false },
  { ...entry('w2', 'Visual Studio Code', place(0, 0.5, 0, 0.5, 1)), title: 'model.rs – Visual Studio Code', minimized: false },
  { ...entry('w3', 'Projekte', place(1, 0, 0, 0.4, 0.6), { kind: 'folder', target: 'C:\\Projekte' }), title: 'Projekte', minimized: false },
  { ...entry('w4', 'Spotify', place(1, 0.4, 0.2, 0.5, 0.7, 'minimized')), title: 'Musik', minimized: true },
];

/** Burp Suite is slow and the terminal belongs to an administrator, so a start shows what can go wrong. */
const outcome = ({ name, window }: WorkspaceEntry): WorkspaceOutcome => {
  if (name === 'Burp Suite') return 'noWindow';
  if (name === 'Terminal') return 'denied';
  return window ? (name === 'Google Chrome' ? 'moved' : 'started') : 'opened';
};

export function workspacesMock(
  emit: Emit,
  empty: boolean,
): Handlers<
  | 'workspaces_list' | 'workspace_capture' | 'workspace_save' | 'workspace_confirm' | 'workspace_remove' | 'workspace_start' | 'workspace_undo' | 'workspace_state'
> {
  let list = empty ? [] : structuredClone(samples);
  let state: WorkspaceState = { running: '', last: empty ? '' : 'coden', canUndo: false, results: [] };
  const tell = () => emit('workspaces', list);
  const go = (next: Partial<WorkspaceState>) => {
    state = { ...state, ...next };
    emit('workspace:state', state);
  };
  const find = (id: string) => {
    const found = list.find((w) => w.id === id);
    if (!found) throw new Error(`not found: ${id}`);
    return found;
  };
  const replace = (workspace: Workspace) => {
    list = list.some((w) => w.id === workspace.id) ? list.map((w) => (w.id === workspace.id ? workspace : w)) : [...list, workspace];
    tell();
    return structuredClone(workspace);
  };
  const run = async ({ entries }: Workspace) => {
    for (const e of entries) {
      await later(null, 700);
      go({ results: [...state.results, { entry: e.id, name: e.name, outcome: outcome(e) }] });
    }
    go({ running: '', canUndo: true });
  };

  return {
    workspaces_list: () => structuredClone(list),
    workspace_capture: () => later(structuredClone(open), 300),
    workspace_save: ({ workspace }) => {
      const stored = workspace.id ? find(workspace.id) : undefined;
      const name = workspace.name.trim();
      if (!stored && list.length >= 20) throw new Error('there are 20 workspaces already');
      if (!name || name.length > 60) throw new Error('the name must have 1 to 60 characters');
      if (workspace.entries.length > 30) throw new Error('a workspace may have 30 entries');
      if (workspace.hotkey && list.some((w) => w.id !== workspace.id && w.hotkey === workspace.hotkey)) throw new Error('this hotkey is in use already');
      return replace({ ...structuredClone(workspace), name, id: workspace.id || crypto.randomUUID(), confirmed: stored?.confirmed ?? true });
    },
    workspace_confirm: ({ id }) => replace({ ...find(id), confirmed: true }),
    workspace_remove: ({ id }) => {
      list = list.filter((w) => w.id !== id);
      tell();
      if (state.last === id) go({ last: '', results: [] });
    },
    workspace_start: ({ id }) => {
      const workspace = find(id);
      if (state.running) throw new Error('another workspace is being set up');
      if (!workspace.confirmed) {
        emit('hub:page', { page: 'workspaces', tab: id });
        throw new Error('unconfirmed');
      }
      go({ running: id, last: id, results: [], canUndo: false });
      void run(workspace);
    },
    workspace_undo: () => {
      if (!state.canUndo) throw new Error('nothing to undo');
      go({ canUndo: false, results: [] });
    },
    workspace_state: () => structuredClone(state),
  };
}
