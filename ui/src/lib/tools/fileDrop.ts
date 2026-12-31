// Files dragged from the Explorer into a window. Tauri reports real paths, the browser demo only names.
import { isTauri } from '../ipc';

export interface FileDropHandlers {
  /** `over` is true while files hover above the window. */
  hover: (over: boolean) => void;
  drop: (paths: string[]) => void;
}

/** Returns a function that stops listening. */
export function onFileDrop(handlers: FileDropHandlers): () => void {
  return isTauri ? listenNative(handlers) : listenDom(handlers);
}

function listenNative({ hover, drop }: FileDropHandlers): () => void {
  let stop: (() => void) | undefined;
  let stopped = false;
  void import('@tauri-apps/api/webview')
    .then((m) =>
      m.getCurrentWebview().onDragDropEvent(({ payload }) => {
        if (payload.type === 'enter') hover(payload.paths.length > 0);
        else if (payload.type === 'leave') hover(false);
        else if (payload.type === 'drop') {
          hover(false);
          if (payload.paths.length) drop(payload.paths);
        }
      }),
    )
    .then((off) => (stopped ? off() : (stop = off)));
  return () => {
    stopped = true;
    stop?.();
  };
}

function listenDom({ hover, drop }: FileDropHandlers): () => void {
  const hasFiles = (e: DragEvent) => e.dataTransfer?.types.includes('Files') ?? false;
  const over = (e: DragEvent) => {
    if (!hasFiles(e)) return;
    e.preventDefault();
    hover(true);
  };
  const leave = (e: DragEvent) => e.relatedTarget === null && hover(false);
  const dropped = (e: DragEvent) => {
    if (!hasFiles(e)) return;
    hover(false);
    // The preview page has the dock and the shelf in one window. Only one of them may take the files.
    if (e.defaultPrevented) return;
    e.preventDefault();
    drop(Array.from(e.dataTransfer?.files ?? [], (f) => f.name));
  };
  window.addEventListener('dragover', over);
  window.addEventListener('dragleave', leave);
  window.addEventListener('drop', dropped);
  return () => {
    window.removeEventListener('dragover', over);
    window.removeEventListener('dragleave', leave);
    window.removeEventListener('drop', dropped);
  };
}
