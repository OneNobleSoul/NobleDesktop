import type { WidgetInstance } from '$lib/types';

/** Puts a removed widget back where it was in the list. The others may have changed in the meantime. */
export function putBack(widgets: WidgetInstance[], removed: WidgetInstance, index: number): WidgetInstance[] {
  return widgets.some((w) => w.id === removed.id) ? widgets : widgets.toSpliced(index, 0, removed);
}
