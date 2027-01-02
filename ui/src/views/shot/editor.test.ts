import { expect, it, vi } from 'vitest';
import { Editor, MAX_MARKS } from './editor.svelte';
import type { Mark } from './marks';

const black = (x: number): Mark => ({ kind: 'black', area: { x, y: 0, w: 5, h: 5 } });
const small = { x: 10, y: 10, w: 40, h: 30 };
const open = (scale = 1) => new Editor({ width: 200, height: 100 }, scale);

it('goes back and forth, and forgets the way forth with a new mark', () => {
  const editor = open();
  editor.add(black(0));
  editor.add(black(10));
  editor.undo();
  expect(editor.doc.marks).toEqual([black(0)]);
  editor.redo();
  expect(editor.doc.marks).toEqual([black(0), black(10)]);
  editor.undo();
  editor.add(black(20));
  expect(editor.canRedo).toBe(false);
  editor.undo();
  editor.undo();
  editor.undo();
  expect(editor.doc.marks).toEqual([]);
  expect(editor.canUndo).toBe(false);
});

it('remembers 200 steps and takes 500 marks', () => {
  const full = vi.fn();
  const editor = new Editor({ width: 200, height: 100 }, 1, full);
  for (let i = 0; i <= MAX_MARKS; i++) editor.add(black(i));
  expect(editor.doc.marks).toHaveLength(MAX_MARKS);
  expect(full).toHaveBeenCalledOnce();
  while (editor.canUndo) editor.undo();
  expect(editor.doc.marks).toHaveLength(MAX_MARKS - 200);
});

it('knows what would be lost', () => {
  const editor = open();
  expect(editor.loss).toBe('picture');
  editor.add(black(0));
  expect(editor.loss).toBe('changes');
  const sent = editor.doc;
  editor.finish('copy', sent);
  expect(editor.loss).toBeNull();
  // Drawn while the picture was on its way.
  editor.add(black(10));
  editor.finish('copy', sent);
  expect(editor.loss).toBe('changes');
  editor.undo();
  expect(editor.loss).toBeNull();
  // Back at the picture as it came.
  editor.undo();
  expect(editor.loss).toBeNull();
});

it('does not take a copy for enough while the file is older', () => {
  const editor = open();
  editor.finish('save', editor.doc);
  expect(editor.loss).toBeNull();
  // The password is readable in the file until the next save.
  editor.add(black(0));
  editor.finish('copy', editor.doc);
  expect(editor.loss).toBe('file');
  editor.finish('save', editor.doc);
  expect(editor.loss).toBeNull();
  editor.undo();
  expect(editor.loss).toBe('file');
});

it('moves a text back from the edge as it grows', () => {
  const editor = open();
  editor.use('text');
  editor.text = { at: { x: 180, y: 90 }, text: 'Hallo', room: { width: 50.5, height: 32 } };
  expect(editor.textAt).toEqual({ x: 149, y: 68 });
  // Shorter again, it goes back to where the user clicked.
  editor.text = { ...editor.text, text: 'H', room: { width: 12, height: 10 } };
  expect(editor.textAt).toEqual({ x: 180, y: 90 });
  // Wider than the picture.
  editor.text = { ...editor.text, room: { width: 300, height: 10 } };
  editor.settle();
  expect(editor.doc.marks).toMatchObject([{ at: { x: 0, y: 90 } }]);
});

it('takes an open text over with everything but Escape', () => {
  const editor = open(1.5);
  editor.use('text');
  editor.text = { at: { x: 3, y: 4 }, text: 'Hallo\nWelt \n' };
  expect(editor.loss).toBe('changes');
  editor.use('arrow');
  expect(editor.doc.marks).toEqual([{ kind: 'text', at: { x: 3, y: 4 }, text: 'Hallo\nWelt', color: '#e5273d', size: 36 }]);
  editor.use('text');
  editor.text = { at: { x: 3, y: 4 }, text: 'weg' };
  editor.drop();
  editor.text = { at: { x: 3, y: 4 }, text: '  ' };
  expect(editor.isOpen).toBe(false);
  editor.settle();
  expect(editor.doc.marks).toHaveLength(1);
  expect(editor.text).toBeNull();
});

it('undoes an open text instead of the mark before it', () => {
  const editor = open();
  editor.add(black(0));
  editor.use('text');
  editor.text = { at: { x: 3, y: 4 }, text: 'x' };
  editor.undo();
  expect(editor.doc.marks).toEqual([black(0)]);
});

it('crops with a tool that returns to the one before', () => {
  const editor = open();
  editor.use('black');
  editor.use('crop');
  editor.frame = small;
  expect(editor.loss).toBe('changes');
  editor.applyCrop();
  expect([editor.tool, editor.doc.crop, editor.frame]).toEqual(['black', small, null]);

  editor.use('crop');
  editor.frame = { ...small, w: 5 };
  editor.drop();
  expect([editor.tool, editor.doc.crop, editor.frame]).toEqual(['black', small, null]);

  // What is dark on the screen is not in the file.
  editor.use('crop');
  editor.frame = { ...small, w: 7 };
  editor.settle();
  expect(editor.doc.crop.w).toBe(7);
  editor.undo();
  expect([editor.doc.crop, editor.frame]).toEqual([small, small]);
});

it('remembers the colour of the highlighter apart from the others', () => {
  const editor = open();
  editor.colorName = 'blue';
  editor.use('highlight');
  expect(editor.colorName).toBe('yellow');
  editor.colorName = 'green';
  editor.use('box');
  expect(editor.colorName).toBe('blue');
});
