interface Options {
  /** Selector of the part that starts a drag. */
  handle: string;
  onmove: (from: number, to: number) => void;
}

/**
 * Attachment for lists: children with `data-sort` can be dragged by their handle. The rows move
 * with transforms only, the order changes once at the end.
 */
export const sortable = ({ handle, onmove }: Options) => (list: HTMLElement): (() => void) => {
  let drag: { rows: HTMLElement[]; tops: number[]; from: number; to: number; startY: number; height: number; pointer: number } | null = null;

  const down = (e: PointerEvent) => {
    const grip = (e.target as Element).closest<HTMLElement>(handle);
    const row = grip?.closest<HTMLElement>('[data-sort]');
    if (!grip || !row || e.button !== 0) return;
    const rows = [...list.querySelectorAll<HTMLElement>('[data-sort]')];
    const from = rows.indexOf(row);
    drag = { rows, tops: rows.map((r) => r.offsetTop + r.offsetHeight / 2), from, to: from, startY: e.clientY + list.scrollTop, height: row.offsetHeight, pointer: e.pointerId };
    list.setPointerCapture(e.pointerId);
    row.style.zIndex = '2';
    e.preventDefault();
  };
  const move = (e: PointerEvent) => {
    if (!drag || e.pointerId !== drag.pointer) return;
    const { rows, tops, from, height } = drag;
    const shift = e.clientY + list.scrollTop - drag.startY;
    const centre = tops[from]! + shift;
    drag.to = tops.reduce((n, top, i) => (i !== from && (i < from ? centre < top : centre > top) ? n + (i < from ? -1 : 1) : n), from);
    rows.forEach((row, i) => {
      const step = i === from ? shift : i > from && i <= drag!.to ? -height : i < from && i >= drag!.to ? height : 0;
      row.style.transition = i === from ? 'none' : 'transform 0.18s var(--ease)';
      row.style.transform = step ? `translateY(${step}px)` : '';
    });
  };
  const end = (e: PointerEvent) => {
    if (!drag || e.pointerId !== drag.pointer) return;
    const { rows, from, to } = drag;
    drag = null;
    for (const row of rows) row.style.cssText = '';
    if (e.type === 'pointerup' && to !== from) onmove(from, to);
  };

  list.addEventListener('pointerdown', down);
  list.addEventListener('pointermove', move);
  list.addEventListener('pointerup', end);
  list.addEventListener('pointercancel', end);
  return () => {
    list.removeEventListener('pointerdown', down);
    list.removeEventListener('pointermove', move);
    list.removeEventListener('pointerup', end);
    list.removeEventListener('pointercancel', end);
  };
};
