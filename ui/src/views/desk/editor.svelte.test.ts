import { beforeEach, describe, expect, it, vi } from 'vitest';
import { toasts } from '$lib/components/toast.svelte';
import { defaultSettings } from '$lib/defaults';
import { app } from '$lib/state/app.svelte';
import type { Rect } from '$lib/types';
import { currentWidgets } from '$lib/widgets/save.svelte';
import { Editor } from './editor.svelte';

const area: Rect = { x: 0, y: 0, w: 1920, h: 1032 };
let editor: Editor;

beforeEach(() => {
  vi.useFakeTimers({ now: 1_000_000 });
  app.settings = defaultSettings();
  toasts.length = 0;
  editor = new Editor(0, () => area);
});

describe('Editor', () => {
  it('adds a widget in its default size and selects it', () => {
    editor.add('clock');
    const [w] = currentWidgets();
    expect(w).toMatchObject({ kind: 'clock', monitor: 0, w: 320, h: 152 });
    expect(editor.selected).toBe(w!.id);
    editor.add('unknown');
    expect(currentWidgets()).toHaveLength(1);
  });

  it('takes back and repeats steps', () => {
    editor.add('clock');
    editor.add('tasks');
    editor.undo();
    expect(currentWidgets().map((w) => w.kind)).toEqual(['clock']);
    editor.redo();
    expect(currentWidgets().map((w) => w.kind)).toEqual(['clock', 'tasks']);
    editor.undo();
    editor.add('moon');
    expect(editor.canRedo).toBe(false);
  });

  it('counts a series of arrow keys as one step', () => {
    editor.add('clock');
    const id = editor.selected!;
    const start = currentWidgets()[0]!.x;
    for (const x of [100, 108, 116]) editor.place(id, { x, y: 80, w: 320, h: 152 }, 'move');
    vi.advanceTimersByTime(5000);
    editor.place(id, { x: 400, y: 80, w: 320, h: 152 }, 'move');
    editor.undo();
    expect(currentWidgets()[0]!.x * 1920).toBeCloseTo(116, 0);
    editor.undo();
    expect(currentWidgets()[0]!.x).toBe(start);
  });

  it('offers to bring a removed widget back, but only until the next change', () => {
    editor.add('clock');
    editor.remove(editor.selected!);
    expect(currentWidgets()).toEqual([]);
    toasts[0]!.action!.run();
    expect(currentWidgets()).toHaveLength(1);
    editor.remove(currentWidgets()[0]!.id);
    editor.add('moon');
    toasts[1]!.action!.run();
    expect(currentWidgets().map((w) => w.kind)).toEqual(['moon']);
  });

  it('leaves the widgets of other monitors alone', () => {
    editor.add('clock');
    const other = new Editor(1, () => area);
    other.add('moon');
    editor.undo();
    expect(currentWidgets().map((w) => w.kind)).toEqual(['moon']);
    editor.redo();
    editor.toMonitor(editor.selected!, 1);
    expect(currentWidgets().every((w) => w.monitor === 1)).toBe(true);
    editor.undo();
    expect(currentWidgets().map((w) => w.monitor).sort()).toEqual([0, 1]);
  });

  it('merges options and keeps the others', () => {
    editor.add('clock');
    const id = editor.selected!;
    editor.configure(id, { style: 'words' });
    editor.configure(id, { date: false });
    expect(currentWidgets()[0]!.config).toEqual({ style: 'words', date: false });
  });

  it('duplicates next to the original', () => {
    editor.add('clock');
    editor.duplicate(editor.selected!);
    const [a, b] = currentWidgets();
    expect(b!.id).not.toBe(a!.id);
    expect(b!.x).toBeGreaterThan(a!.x);
  });
});
