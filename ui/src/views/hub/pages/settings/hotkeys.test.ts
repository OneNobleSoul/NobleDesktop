import { describe, expect, it } from 'vitest';
import { defaultSettings } from '$lib/defaults';
import { setLanguage } from '$lib/state/i18n.svelte';
import type { Workspace } from '$lib/types';
import { hotkeyFrom, hotkeyOwner, hotkeyParts, hotkeyProblem } from './hotkeys';

const press = (code: string, mods = '') => ({ code, ctrlKey: mods.includes('c'), altKey: mods.includes('a'), shiftKey: mods.includes('s'), metaKey: mods.includes('m') });

describe('hotkeyFrom', () => {
  it('builds accelerators in a fixed order', () => {
    expect(hotkeyFrom(press('KeyV', 'ac'))).toBe('Ctrl+Alt+V');
    expect(hotkeyFrom(press('Space', 'cas'))).toBe('Ctrl+Alt+Shift+Space');
    expect(hotkeyFrom(press('Digit3', 'm'))).toBe('Super+3');
    expect(hotkeyFrom(press('F9'))).toBe('F9');
  });
  it('waits while only modifiers are held', () => {
    expect(hotkeyFrom(press('ControlLeft', 'c'))).toBeNull();
    expect(hotkeyFrom(press('Escape'))).toBeNull();
  });
});

describe('hotkeyProblem', () => {
  const all = defaultSettings().hotkeys;
  const free = () => null;
  const workspaces = [{ id: 'w', name: 'Coden', hotkey: 'Alt+Ctrl+1' }, { id: 'x', name: 'Leer', hotkey: '' }] as Workspace[];
  const problem = (keys: string, own: string) => hotkeyProblem(keys, (combo) => hotkeyOwner(combo, own, all, workspaces));

  it('accepts the defaults', () => {
    for (const [id, keys] of Object.entries(all)) expect(problem(keys, id)).toBeNull();
  });
  it('explains conflicts', () => {
    setLanguage('de');
    expect(problem(all.shelf, 'mixer')).toEqual({ usedBy: 'Dateiablage' });
    expect(hotkeyProblem('Shift+A', free)).toBe('modifier');
    expect(hotkeyProblem('A', free)).toBe('modifier');
    expect(hotkeyProblem('F9', free)).toBeNull();
    expect(hotkeyProblem('Ctrl+C', free)).toBe('windows');
    expect(hotkeyProblem('Super+L', free)).toBe('windows');
  });
  it('knows the workspaces in both directions', () => {
    expect(problem('Ctrl+Alt+1', 'mixer')).toEqual({ usedBy: 'Coden' });
    expect(problem('Ctrl+Alt+1', 'x')).toEqual({ usedBy: 'Coden' });
    expect(problem('Ctrl+Alt+1', 'w')).toBeNull();
    expect(problem(all.palette, 'w')).toEqual({ usedBy: 'Schnellsuche' });
  });
});

describe('hotkeyParts', () => {
  it('uses the words on the keyboard', () => {
    expect(hotkeyParts('Ctrl+Alt+Space', 'de')).toEqual(['Strg', 'Alt', 'Leertaste']);
    expect(hotkeyParts('Ctrl+ArrowUp', 'en')).toEqual(['Ctrl', '↑']);
    expect(hotkeyParts('', 'de')).toEqual([]);
  });
});
