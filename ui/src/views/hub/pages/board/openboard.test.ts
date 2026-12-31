import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { BoardDoc, BoardItem } from '$lib/types';
import { closed, OpenBoard } from './openboard.svelte';
import { drawStroke, erase, pick, Sketch, type Pointer } from './gestures.svelte';
import { MAX_ITEMS, MAX_POINTS } from './items';
import { EVEN } from './stroke';

const disk = vi.hoisted(() => ({ saved: [] as BoardDoc[], fails: false, wait: undefined as Promise<void> | undefined }));
vi.mock('$lib/ipc', async (original) => ({
  ...(await original<typeof import('$lib/ipc')>()),
  call: async (name: string, args: { doc: BoardDoc }) => {
    if (name !== 'board_save') throw new Error(`unexpected ${name}`);
    await disk.wait;
    if (disk.fails) throw new Error('disk full');
    disk.saved.push(args.doc);
    return {};
  },
}));

const rect = (id: string, x = 0, over: Partial<BoardItem> = {}): BoardItem => ({ id, type: 'rect', x, y: 0, w: 50, h: 50, color: 'ink', size: 4, filled: true, ...over }) as BoardItem;
const doc = (items: BoardItem[] = []): BoardDoc => ({ id: 'b', name: 'Test', paper: 'white', createdAt: 5, updatedAt: 6, preview: 'old', view: { x: 0, y: 0, zoom: 1 }, items });
const at = (x: number, y: number, over: Partial<Pointer> = {}): Pointer => ({ x, y, screen: { x, y }, pressure: EVEN, shift: false, alt: false, ...over });
const ids = (board: OpenBoard) => board.items.map((item) => item.id);

beforeEach(() => {
  vi.useFakeTimers();
  Object.assign(disk, { saved: [], fails: false, wait: undefined });
});
afterEach(() => vi.useRealTimers());

describe('history', () => {
  it('goes back and forth, and forgets the way forward after a change', () => {
    const board = new OpenBoard(doc([rect('a')]));
    board.add([rect('b', 100)]);
    board.select(['a']);
    board.removeChosen();
    expect(ids(board)).toEqual(['b']);
    board.undo();
    expect(ids(board)).toEqual(['a', 'b']);
    expect([...board.selected]).toEqual(['a']);
    board.undo();
    board.redo();
    expect(ids(board)).toEqual(['a', 'b']);
    board.add([rect('c')]);
    expect(board.canRedo).toBe(false);
    board.redo();
    expect(ids(board)).toEqual(['a', 'b', 'c']);
  });
  it('counts arrow keys in a row as one step', () => {
    const board = new OpenBoard(doc([rect('a')]));
    for (const x of [1, 2, 3]) board.replace([rect('a', x)], 'nudge');
    vi.advanceTimersByTime(2000);
    board.replace([rect('a', 9)], 'nudge');
    board.undo();
    expect(board.items[0]!.x).toBe(3);
    board.undo();
    expect(board.items[0]!.x).toBe(0);
    expect(board.canUndo).toBe(false);
  });
  it('refuses more than the board can hold', () => {
    const board = new OpenBoard(doc(Array.from({ length: MAX_ITEMS }, (_, i) => rect(`i${i}`))));
    expect(board.add([rect('one more')])).toBe(false);
    expect(board.items).toHaveLength(MAX_ITEMS);
  });
});

describe('saving', () => {
  it('waits for a quiet moment, but not forever', async () => {
    const board = new OpenBoard(doc());
    board.rename('Garten');
    await vi.advanceTimersByTimeAsync(500);
    expect(disk.saved).toHaveLength(0);
    await vi.advanceTimersByTimeAsync(500);
    expect(disk.saved).toMatchObject([{ id: 'b', name: 'Garten', createdAt: 5 }]);
    expect(board.dirty).toBe(false);
    for (let i = 0; i < 20; i++) {
      board.rename(`Garten ${i}`);
      await vi.advanceTimersByTimeAsync(400);
    }
    expect(disk.saved).toHaveLength(2);
  });
  it('saves what was changed during a save before the window closes', async () => {
    let go = () => {};
    disk.wait = new Promise((done) => (go = done));
    const board = new OpenBoard(doc());
    board.add([rect('a')]);
    await vi.advanceTimersByTimeAsync(1000);
    board.add([rect('b')]);
    const done = board.flush();
    go();
    await done;
    expect(disk.saved.map((saved) => saved.items.length)).toEqual([1, 2]);
    expect(board.dirty).toBe(false);
  });
  it('tries again after an error and keeps everything', async () => {
    vi.spyOn(console, 'error').mockImplementation(() => {});
    disk.fails = true;
    const board = new OpenBoard(doc());
    board.add([rect('a')]);
    await vi.advanceTimersByTimeAsync(1000);
    expect(board.dirty).toBe(true);
    disk.fails = false;
    await vi.advanceTimersByTimeAsync(10_000);
    expect(disk.saved).toHaveLength(1);
  });
  it('is over once the board is closed', async () => {
    const board = new OpenBoard(doc());
    board.draw = () => 'new';
    board.add([rect('a')]);
    void board.close();
    await closed();
    expect(disk.saved).toMatchObject([{ preview: 'new', items: [{ id: 'a' }] }]);
    board.rename('too late');
    await vi.advanceTimersByTimeAsync(20_000);
    expect(disk.saved).toHaveLength(1);
  });
});

describe('gestures', () => {
  it('moves the selection as one step and puts it back when cancelled', () => {
    const board = new OpenBoard(doc([rect('a'), rect('b', 100)]));
    const sketch = new Sketch();
    const drag = pick(board, sketch, at(25, 25));
    drag.move([at(35, 25)]);
    drag.move([at(45, 30)]);
    drag.end(at(45, 30));
    expect(board.items).toMatchObject([{ id: 'a', x: 20, y: 5 }, { id: 'b', x: 100 }]);
    const second = pick(board, sketch, at(125, 25));
    second.move([at(500, 500)]);
    second.cancel();
    expect(board.items).toMatchObject([{ x: 20 }, { x: 100, y: 0 }]);
    expect(sketch.busy).toBe(false);
    board.undo();
    expect(board.items[0]!.x).toBe(0);
    expect(board.canUndo).toBe(false);
  });
  it('does not move anything when the hand trembles', () => {
    const board = new OpenBoard(doc([rect('a')]));
    const click = pick(board, new Sketch(), at(25, 25));
    click.move([at(26, 27)]);
    click.end(at(26, 27));
    expect(board.items[0]!.x).toBe(0);
    expect(board.canUndo).toBe(false);
    expect([...board.selected]).toEqual(['a']);
  });
  it('selects with a frame and adds to it with Shift', () => {
    const board = new OpenBoard(doc([rect('a'), rect('b', 100), rect('c', 400)]));
    const frame = pick(board, new Sketch(), at(-20, -20));
    frame.move([at(120, 60)]);
    frame.end(at(120, 60));
    expect([...board.selected]).toEqual(['a', 'b']);
    pick(board, new Sketch(), at(425, 25, { shift: true })).end(at(425, 25));
    expect([...board.selected]).toEqual(['a', 'b', 'c']);
  });
  it('erases drawings on the way, but no pictures and texts', () => {
    const picture: BoardItem = { id: 'p', type: 'image', x: 100, y: 0, w: 50, h: 50, file: 'p.png', source: '' };
    const note: BoardItem = { id: 'n', type: 'sticky', x: 160, y: 0, w: 50, text: 'x', color: 'ink', size: 20 };
    const board = new OpenBoard(doc([rect('a'), picture, note, rect('b', 300)]));
    // One quick move passes over everything.
    const wipe = erase(board, new Sketch(), at(-30, 20));
    wipe.move([at(400, 20)]);
    wipe.end(at(400, 20));
    expect(ids(board)).toEqual(['p', 'n']);
    board.undo();
    expect(ids(board)).toHaveLength(4);
  });
  it('never makes a stroke longer than a board can store', () => {
    const board = new OpenBoard(doc());
    const pen = drawStroke(board, new Sketch(), at(0, 0));
    pen.move(Array.from({ length: 12_000 }, (_, i) => at(i * 10, 0)));
    pen.end(at(5, 5));
    expect((board.items[0] as { points: number[] }).points.length).toBeLessThanOrEqual(MAX_POINTS);
  });
});
