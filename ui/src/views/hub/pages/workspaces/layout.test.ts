import { describe, expect, it } from 'vitest';
import type { MonitorInfo, WorkspaceDraftEntry, WorkspaceEntry, WorkspaceWindow } from '$lib/types';
import { choices, isConnected, monitorAt, monitorRefs, placeOf, PLACES, visible, webAddress, windowAt } from './layout';

const monitor = (name: string, index: number, primary = index === 0) => ({ name, index, primary }) as MonitorInfo;
const refs = monitorRefs([monitor('Dell', 0), monitor('LG', 1), monitor('Dell', 2)]);
const place = (fields: Partial<WorkspaceWindow> = {}): WorkspaceWindow => ({ monitor: refs[0]!, x: 0, y: 0, w: 0.5, h: 1, state: 'normal', ...fields });
const entry = (id: string, fields: Partial<WorkspaceEntry> = {}): WorkspaceEntry => ({ id, kind: 'app', name: id, target: `C:\\${id}.exe`, args: '', identity: '', window: place(), ...fields });
const open = (id: string, title = '', fields: Partial<WorkspaceDraftEntry> = {}): WorkspaceDraftEntry => ({ ...entry(id), id: 'e1', title, minimized: false, ...fields });

describe('monitors', () => {
  it('tells two of the same model apart', () => {
    expect(refs.map((m) => m.nth)).toEqual([0, 0, 1]);
    expect(monitorAt({ name: 'Dell', nth: 1, index: 0, primary: false }, refs)).toBe(2);
    expect(isConnected({ name: 'Dell', nth: 2, index: 0, primary: true }, refs)).toBe(false);
  });
  it('finds another one when it is gone', () => {
    expect(monitorAt({ name: 'Old', nth: 0, index: 1, primary: true }, refs)).toBe(0);
    expect(monitorAt({ name: 'Old', nth: 0, index: 1, primary: false }, refs)).toBe(1);
    expect(monitorAt({ name: '', nth: 0, index: 9, primary: false }, refs)).toBe(0);
    expect(monitorAt(refs[0]!, [])).toBe(-1);
  });
});

describe('places', () => {
  it('come back from their name', () => {
    for (const id of PLACES) expect(placeOf(windowAt(id, null, refs[1]!))).toBe(id);
    expect(placeOf(place({ x: 0.501, w: 0.497, y: 0.004, h: 0.99 }))).toBe('right');
    expect(placeOf(place({ x: 0.1 }))).toBe('own');
  });
  it('stay on their monitor and keep the size behind', () => {
    const own = place({ monitor: refs[2]!, x: 0.2, w: 0.33 });
    expect(windowAt('left', own, refs[0]!)).toMatchObject({ monitor: refs[2], x: 0, w: 0.5 });
    expect(windowAt('maximized', own, refs[0]!)).toEqual({ ...own, state: 'maximized' });
    expect(windowAt('left', null, refs[1]!)!.monitor).toBe(refs[1]);
  });
});

describe('choices', () => {
  const moved = place({ x: 0.5 });

  it('leaves minimized windows out of a new workspace', () => {
    const list = choices([open('a', 'A'), open('b', 'B', { minimized: true })], []);
    expect(list.map((c) => [c.entry.name, c.chosen, c.note])).toEqual([['a', true, ''], ['b', false, 'minimized']]);
    expect(new Set(list.map((c) => c.entry.id)).size).toBe(2);
    expect(list[0]!.entry).not.toHaveProperty('title');
  });

  it('keeps what the user has entered', () => {
    const before = [entry('one', { name: 'Mein Editor', args: '-n', target: 'C:\\A.exe' }), entry('gone'), entry('page', { kind: 'url', target: 'https://a.de/', window: null })];
    const list = choices([open('a', '', { window: moved })], before);
    expect(list.map((c) => [c.entry.id, c.note, c.chosen])).toEqual([['one', '', true], ['gone', 'closed', true], ['page', 'opens', true]]);
    expect(list[0]!.entry).toMatchObject({ name: 'Mein Editor', args: '-n', window: moved });
    expect(list[1]!.entry).toEqual(before[1]);
  });

  it('knows a program behind an entry of the start menu', () => {
    const word = entry('word', { target: 'shell:AppsFolder\\Microsoft.Office.WINWORD', identity: 'C:\\WORD.exe' });
    expect(choices([open('word', '', { window: moved })], [word])).toMatchObject([{ entry: { id: 'word', target: word.target, window: moved } }]);
  });

  it('gives two windows of one program back to the right entries', () => {
    const before = [entry('alpha', { target: 'C:\\code.exe', args: '"C:\\Work\\alpha"' }), entry('beta', { target: 'C:\\code.exe', args: 'C:\\Work\\beta.code' })];
    const list = choices([open('code', 'main.rs – beta – Code'), open('code', 'alpha – Code'), open('code', 'neu – Code')], before);
    expect(list.map((c) => c.entry.id).slice(0, 2)).toEqual(['beta', 'alpha']);
    expect(list).toHaveLength(3);
  });

  it('gives no place to an entry that only opens', () => {
    const [only] = choices([open('a')], [entry('a', { window: null })]);
    expect(only).toMatchObject({ note: 'opens', entry: { window: null } });
  });
});

it('shows what a path hides', () => {
  expect(visible('C:\\Übung & Co\\a\u202egpj.exe')).toBe('C:\\Übung & Co\\a[U+202E]gpj.exe');
  expect(visible('a\u00a0b\u3164c\u2800d\n')).toBe('a[U+00A0]b[U+3164]c[U+2800]d[U+000A]');
});

it('completes web addresses', () => {
  expect(webAddress(' dwds.de/wb ')).toBe('https://dwds.de/wb');
  expect(webAddress('http://localhost:3000')).toBe('http://localhost:3000/');
  for (const bad of ['', 'hallo', 'a b.de', 'file:///C:/a.exe', 'javascript:alert(1)', 'https://user@example.com/']) expect(webAddress(bad), bad).toBeNull();
});
