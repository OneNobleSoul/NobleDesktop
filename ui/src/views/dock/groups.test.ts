import { describe, expect, it } from 'vitest';
import type { AppWindow, PinnedApp, StartApp } from '$lib/types';
import { belongs, buildApps, clickAction, move, pinFrom } from './groups';

const win = (hwnd: number, process: string, extra: Partial<AppWindow> = {}): AppWindow => ({
  hwnd, title: process, process, exe: `C:\\Apps\\${process}`, minimized: false, focused: false, ...extra,
});
const pin = (name: string, target = `C:\\Start\\${name}.lnk`): PinnedApp => ({ id: name, name, target });
const apps: StartApp[] = [pin('Google Chrome'), pin('Visual Studio Code'), pin('Visual Studio')];

describe('belongs', () => {
  it('matches start menu entries with their process', () => {
    expect(belongs(pin('Google Chrome'), win(1, 'chrome.exe'))).toBe(true);
    expect(belongs(pin('Visual Studio Code'), win(1, 'Code.exe'))).toBe(true);
    expect(belongs(pin('Microsoft Edge'), win(1, 'msedge.exe'))).toBe(true);
    expect(belongs(pin('Word'), win(1, 'WINWORD.EXE'))).toBe(true);
    expect(belongs(pin('Terminal', 'shell:AppsFolder\\Terminal_x!App'), win(1, 'WindowsTerminal.exe'))).toBe(true);
  });
  it('does not mix up similar names', () => {
    expect(belongs(pin('Visual Studio'), win(1, 'Code.exe'))).toBe(false);
    expect(belongs(pin('Docker Desktop'), win(1, 'desktop.exe'))).toBe(false);
    expect(belongs(pin('Chrome', 'C:\\Other\\chrome.exe'), win(1, 'chrome.exe'))).toBe(false);
    expect(belongs(pin('Anything'), win(1, 'ApplicationFrameHost.exe'))).toBe(false);
  });
  it('compares exe paths without case', () => {
    expect(belongs(pin('X', 'c:\\apps\\TOOL.exe'), win(1, 'tool.exe'))).toBe(true);
  });
});

describe('buildApps', () => {
  it('puts pinned first and groups windows per program', () => {
    const list = buildApps([win(1, 'code.exe'), win(2, 'chrome.exe'), win(3, 'code.exe')], [pin('Google Chrome'), pin('Paint')], apps, true, []);
    expect(list.map((a) => [a.name, a.windows.length])).toEqual([['Google Chrome', 1], ['Paint', 0], ['Visual Studio Code', 2]]);
  });
  it('keeps the order of running programs when the focus changes', () => {
    const order: string[] = [];
    buildApps([win(1, 'a.exe'), win(2, 'b.exe')], [], [], true, order);
    expect(buildApps([win(2, 'b.exe'), win(1, 'a.exe'), win(3, 'c.exe')], [], [], true, order).map((a) => a.name)).toEqual(['A', 'B', 'C']);
    expect(buildApps([win(3, 'c.exe'), win(2, 'b.exe')], [], [], true, order).map((a) => a.name)).toEqual(['B', 'C']);
    expect(order).toHaveLength(2);
  });
  it('can hide what is not pinned', () => {
    expect(buildApps([win(1, 'a.exe')], [pin('Paint')], [], false, []).map((a) => a.name)).toEqual(['Paint']);
  });
});

describe('clickAction', () => {
  const app = (windows: AppWindow[]) => ({ key: 'k', name: 'n', target: 't', windows, pinned: null });
  it('launches, activates and minimises', () => {
    expect(clickAction(app([]), null)).toEqual({ do: 'launch' });
    expect(clickAction(app([win(1, 'a.exe', { minimized: true })]), 9)).toEqual({ do: 'activate', hwnd: 1 });
    expect(clickAction(app([win(1, 'a.exe')]), 1)).toEqual({ do: 'minimize', hwnd: 1 });
  });
  it('prefers a visible window and then goes through all of them', () => {
    const group = app([win(3, 'a.exe', { minimized: true }), win(1, 'a.exe'), win(2, 'a.exe')]);
    expect(clickAction(group, null)).toEqual({ do: 'activate', hwnd: 1 });
    expect(clickAction(group, 1)).toEqual({ do: 'activate', hwnd: 2 });
    expect(clickAction(group, 3)).toEqual({ do: 'activate', hwnd: 1 });
  });
});

describe('lists', () => {
  it('moves entries', () => {
    expect(move(['a', 'b', 'c'], 0, 2)).toEqual(['b', 'c', 'a']);
    expect(move(['a', 'b', 'c'], 2, 0)).toEqual(['c', 'a', 'b']);
    expect(move(['a'], 0, 9)).toEqual(['a']);
  });
  it('pins the start menu entry when there is one', () => {
    const [chrome, other] = buildApps([win(1, 'chrome.exe'), win(2, 'tool.exe')], [], apps, true, []);
    expect(pinFrom(chrome!, apps).target).toBe('C:\\Start\\Google Chrome.lnk');
    expect(pinFrom(other!, apps)).toMatchObject({ name: 'Tool', target: 'C:\\Apps\\tool.exe' });
  });
});
