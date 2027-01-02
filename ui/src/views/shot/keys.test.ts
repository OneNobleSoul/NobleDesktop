import { expect, it } from 'vitest';
import { commandOf, TOOL_KEYS } from './keys';

const key = (name: string, more: Partial<Record<'ctrlKey' | 'altKey' | 'shiftKey' | 'repeat', boolean>> = {}) =>
  ({ key: name, ctrlKey: false, altKey: false, shiftKey: false, repeat: false, ...more });
const ctrl = { ctrlKey: true };

it('has a letter of its own for each tool', () => {
  expect(new Set(Object.values(TOOL_KEYS)).size).toBe(Object.keys(TOOL_KEYS).length);
  expect(commandOf(key('B'), false)).toEqual({ do: 'use', tool: 'black' });
  expect(commandOf(key('x'), false)).toBeUndefined();
});

it('leaves the usual keys to a text that is being typed, but saves and copies', () => {
  expect(commandOf(key('b'), true)).toBeUndefined();
  for (const name of ['z', 'y', '0']) expect(commandOf(key(name, ctrl), true)).toBeUndefined();
  expect(commandOf(key('s', ctrl), true)).toEqual({ do: 'save' });
  expect(commandOf(key('c', ctrl), true)).toEqual({ do: 'copy' });
  expect(commandOf(key('c', ctrl), true, true), 'a part of the text').toBeUndefined();
});

it('never lets the browser load the page again', () => {
  for (const typing of [true, false]) {
    expect(commandOf(key('F5'), typing)).toEqual({ do: 'nothing' });
    expect(commandOf(key('r', ctrl), typing)).toEqual({ do: 'nothing' });
    expect(commandOf(key('R', { ...ctrl, shiftKey: true }), typing)).toEqual({ do: 'nothing' });
  }
});

it('undoes and redoes in both usual ways, and copies once however long the key is held', () => {
  expect(commandOf(key('z', ctrl), false)).toEqual({ do: 'undo' });
  expect(commandOf(key('Z', { ...ctrl, shiftKey: true }), false)).toEqual({ do: 'redo' });
  expect(commandOf(key('y', ctrl), false)).toEqual({ do: 'redo' });
  expect(commandOf(key('c', { ...ctrl, repeat: true }), false)).toEqual({ do: 'nothing' });
  // AltGr
  expect(commandOf(key('c', { ...ctrl, altKey: true }), false)).toBeUndefined();
});
