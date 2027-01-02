import { describe, expect, it } from 'vitest';
import type { AppWindow, PinnedApp, StartApp } from '$lib/types';
import { belongs, buildApps, clickAction, move, pinFrom } from './groups';

const win = (hwnd: number, process: string, extra: Partial<AppWindow> = {}): AppWindow => ({
  hwnd, title: process, process, exe: `C:\\Apps\\${process}`, appId: '', minimized: false, focused: false, monitor: 0, ...extra,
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
  it('gives no windows to a workspace, whatever its name', () => {
    expect(belongs(pin('Chrome', 'workspace:00ff'), win(1, 'chrome.exe'))).toBe(false);
  });
  it('compares exe paths without case', () => {
    expect(belongs(pin('X', 'c:\\apps\\TOOL.exe'), win(1, 'tool.exe'))).toBe(true);
  });
  it('finds classic programs by the path in their start menu id', () => {
    const entry = (name: string, id: string) => pin(name, `shell:AppsFolder\\${id}`);
    const at = (exe: string) => win(1, exe.split('\\').pop()!, { exe });
    const notepad = entry('Notepad++', '{6D809377-6AF0-444B-8957-A3773F02200E}\\Notepad++\\notepad++.exe');
    expect(belongs(notepad, at('C:\\Program Files\\Notepad++\\notepad++.exe'))).toBe(true);
    expect(belongs(notepad, at('C:\\Windows\\System32\\notepad.exe'))).toBe(false);
    expect(belongs(notepad, at('D:\\Portable\\notepad++.exe'))).toBe(false);
    expect(belongs(entry('Tool', 'D:\\Tools\\x.exe'), at('d:\\tools\\X.exe'))).toBe(true);
    expect(belongs(entry('Tool', 'D:\\Tools\\x.exe'), at('D:\\Tools\\max\\x.exe'))).toBe(false);
    // Windows hides the path of programs that run as administrator.
    expect(belongs(notepad, win(1, 'notepad++.exe', { exe: '' }))).toBe(true);
    // An id that only looks like a file name says nothing about the path.
    expect(belongs(entry('Tool', 'Company.Tool.exe'), at('C:\\Apps\\tool.exe'))).toBe(true);
  });
  it('trusts the id of a store app more than names', () => {
    const paint = win(1, 'mspaint.exe', { appId: 'Microsoft.Paint_8wekyb3d8bbwe!App' });
    expect(belongs(pin('Bilder', 'shell:AppsFolder\\microsoft.paint_8wekyb3d8bbwe!app'), paint)).toBe(true);
    expect(belongs(pin('Paint', 'shell:AppsFolder\\Other.Paint_1!App'), paint)).toBe(false);
    expect(belongs(pin('Paint'), paint)).toBe(true);
  });
  it.each([
    ['CalculatorApp.exe', ['Rechner', 'Calculator'], 'Microsoft.WindowsCalculator_8wekyb3d8bbwe!App'],
    ['Notepad.exe', ['Editor', 'Notepad'], 'Microsoft.WindowsNotepad_8wekyb3d8bbwe!App'],
    ['SystemSettings.exe', ['Einstellungen', 'Settings'], 'windows.immersivecontrolpanel_cw5n1h2txyewy!microsoft.windows.immersivecontrolpanel'],
    ['Photos.exe', ['Fotos', 'Microsoft Photos'], 'Microsoft.Windows.Photos_8wekyb3d8bbwe!App'],
    ['SnippingTool.exe', ['Snipping Tool'], 'Microsoft.ScreenSketch_8wekyb3d8bbwe!App'],
    ['Microsoft.Media.Player.exe', ['Medienwiedergabe', 'Media Player'], 'Microsoft.ZuneMusic_8wekyb3d8bbwe!Microsoft.ZuneMusic'],
    ['Time.exe', ['Uhr', 'Clock', 'Alarms & Clock'], 'Microsoft.WindowsAlarms_8wekyb3d8bbwe!App'],
    ['WindowsCamera.exe', ['Kamera', 'Camera'], 'Microsoft.WindowsCamera_8wekyb3d8bbwe!App'],
    ['HxOutlook.exe', ['Mail'], 'microsoft.windowscommunicationsapps_8wekyb3d8bbwe!microsoft.windowslive.mail'],
    ['HxCalendarAppImm.exe', ['Kalender', 'Calendar'], 'microsoft.windowscommunicationsapps_8wekyb3d8bbwe!microsoft.windowslive.calendar'],
    ['WinStore.App.exe', ['Microsoft Store'], 'Microsoft.WindowsStore_8wekyb3d8bbwe!App'],
    ['mspaint.exe', ['Paint'], 'Microsoft.Paint_8wekyb3d8bbwe!App'],
    ['WindowsTerminal.exe', ['Terminal'], 'Microsoft.WindowsTerminal_8wekyb3d8bbwe!App'],
    ['PhoneExperienceHost.exe', ['Smartphone-Link', 'Phone Link'], 'Microsoft.YourPhone_8wekyb3d8bbwe!App'],
  ])('knows %s in both languages and by its id', (process, names, id) => {
    const window = win(1, process, { exe: `C:\\Program Files\\WindowsApps\\${process}` });
    for (const name of names) expect(belongs(pin(name, 'shell:AppsFolder\\Unknown_1!App'), window)).toBe(true);
    expect(belongs(pin('Име', `shell:AppsFolder\\${id}`), window)).toBe(true);
  });
  it('does not take ordinary words for apps of Windows', () => {
    expect(belongs(pin('AMD Settings'), win(1, 'SystemSettings.exe'))).toBe(false);
    expect(belongs(pin('Paint 3D'), win(1, 'mspaint.exe'))).toBe(false);
    expect(belongs(pin('Editor', 'shell:AppsFolder\\Microsoft.WindowsNotepad_8wekyb3d8bbwe!App'), win(1, 'notepad++.exe'))).toBe(false);
    expect(belongs(pin('Notepad++'), win(1, 'notepad.exe'))).toBe(false);
    expect(belongs(pin('Kalender', 'shell:AppsFolder\\microsoft.windowscommunicationsapps_8wekyb3d8bbwe!microsoft.windowslive.calendar'), win(1, 'HxOutlook.exe'))).toBe(false);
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
