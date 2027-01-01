// Files dropped from Windows. The webview hides their paths, the app window knows them.
import { isTauri } from '../../ipc';

interface DropTarget { element: HTMLElement; onhover: (over: boolean) => void; ondrop: (paths: string[]) => void }

const targets = new Set<DropTarget>();
let stop: Promise<() => void> | undefined;

function at(x: number, y: number): DropTarget | undefined {
  for (const target of targets) {
    const r = target.element.getBoundingClientRect();
    if (x >= r.left && x < r.right && y >= r.top && y < r.bottom) return target;
  }
  return undefined;
}

async function listen(): Promise<() => void> {
  const { getCurrentWebview } = await import('@tauri-apps/api/webview');
  return getCurrentWebview().onDragDropEvent(({ payload }) => {
    const over = payload.type === 'leave' ? undefined : at(payload.position.x / devicePixelRatio, payload.position.y / devicePixelRatio);
    for (const target of targets) target.onhover(payload.type !== 'drop' && target === over);
    if (payload.type === 'drop' && payload.paths.length) over?.ondrop(payload.paths);
  });
}

/** Attachment that takes files. In the browser demo only their names arrive. */
export const dropTarget = (onhover: DropTarget['onhover'], ondrop: DropTarget['ondrop']) => (element: HTMLElement): (() => void) => {
  const target = { element, onhover, ondrop };
  if (isTauri) {
    targets.add(target);
    stop ??= listen();
    return () => {
      targets.delete(target);
      if (targets.size) return;
      void stop?.then((off) => off());
      stop = undefined;
    };
  }
  const over = (e: DragEvent) => {
    e.preventDefault();
    onhover(true);
  };
  const leave = () => onhover(false);
  const drop = (e: DragEvent) => {
    e.preventDefault();
    onhover(false);
    const names = [...(e.dataTransfer?.files ?? [])].map((f) => f.name);
    if (names.length) ondrop(names);
  };
  element.addEventListener('dragover', over);
  element.addEventListener('dragleave', leave);
  element.addEventListener('drop', drop);
  return () => {
    element.removeEventListener('dragover', over);
    element.removeEventListener('dragleave', leave);
    element.removeEventListener('drop', drop);
  };
};

const DRAG_START_PX = 6;

/** Attachment that starts a native drag as soon as the pressed pointer moves away. */
export const dragOut = (start: () => void) => (element: HTMLElement): (() => void) => {
  let origin: { x: number; y: number } | null = null;
  let dragged = false;
  const down = (e: PointerEvent) => {
    dragged = false;
    origin = e.button === 0 ? { x: e.clientX, y: e.clientY } : null;
  };
  const move = (e: PointerEvent) => {
    if (!origin || Math.hypot(e.clientX - origin.x, e.clientY - origin.y) < DRAG_START_PX) return;
    origin = null;
    dragged = true;
    start();
  };
  const up = () => (origin = null);
  /** A drag is not a click. */
  const click = (e: MouseEvent) => {
    if (!dragged) return;
    dragged = false;
    e.stopPropagation();
    e.preventDefault();
  };
  element.addEventListener('pointerdown', down);
  element.addEventListener('click', click, true);
  window.addEventListener('pointermove', move);
  window.addEventListener('pointerup', up);
  return () => {
    element.removeEventListener('pointerdown', down);
    element.removeEventListener('click', click, true);
    window.removeEventListener('pointermove', move);
    window.removeEventListener('pointerup', up);
  };
};
