import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { toasts } from '$lib/components/toast.svelte';
import { defaultSettings } from '$lib/defaults';
import { MAX_CROSSHAIRS } from '$lib/games/crosshair';
import { app } from '$lib/state/app.svelte';
import { setLanguage } from '$lib/state/i18n.svelte';
import type { Crosshair } from '$lib/types';
import Crosshairs from './Crosshairs.svelte';

vi.mock('$lib/ipc', () => ({ isTauri: false, on: () => () => {}, call: async () => app.settings }));
const writeText = vi.fn(async (_: string) => {});

const first = { id: 'a', name: 'Ranked', code: '0;s;1;P;c;5;h;0;0l;4;1b;0;S;c;4' };
const second = { id: 'b', name: 'Punkt', code: '0;P;d;1;0b;0;1b;0' };

let page: Record<string, unknown> | undefined;
const show = (crosshairs: Crosshair[]) => {
  app.settings = { ...defaultSettings(), language: 'de' };
  app.settings.games.crosshairs = crosshairs;
  page = mount(Crosshairs, { target: document.body });
  flushSync();
};
const list = () => app.settings.games.crosshairs;
const button = (label: string) => [...document.querySelectorAll('button')].findLast((b) => b.ariaLabel === label || b.textContent?.trim() === label)!;
const press = (label: string) => {
  button(label).click();
  flushSync();
};
const type = (label: string, value: string) => {
  const input = document.querySelector<HTMLInputElement>(`input[aria-label="${label}"]`)!;
  input.value = value;
  input.dispatchEvent(new Event('input', { bubbles: true }));
  flushSync();
};
const CODE = 'Code des Fadenkreuzes';
const alert = () => document.querySelector('[role="alert"]')?.textContent;

beforeEach(() => {
  vi.stubGlobal('ResizeObserver', class { observe() {} unobserve() {} disconnect() {} });
  vi.stubGlobal('navigator', { language: 'de', clipboard: { writeText } });
  setLanguage('de');
  toasts.length = 0;
  HTMLDialogElement.prototype.showModal ??= () => {};
  HTMLDialogElement.prototype.close ??= () => {};
});
afterEach(async () => {
  if (page) await unmount(page);
  page = undefined;
  document.body.innerHTML = '';
  vi.unstubAllGlobals();
});

it('takes a code, with or without a name', () => {
  show([]);
  expect(button('Hinzufügen').disabled).toBe(true);
  type(CODE, ' \u200b0;P;c;5;\nh;0 ');
  press('Hinzufügen');
  type(CODE, second.code);
  type('Name', 'Mein Punkt');
  press('Hinzufügen');
  expect(list()).toMatchObject([{ name: 'Mein Punkt', code: second.code }, { name: 'Fadenkreuz 1', code: '0;P;c;5;h;0' }]);
  expect(new Set(list().map((c) => c.id)).size).toBe(2);
});

it('says why a code is not taken', () => {
  show([first]);
  for (const [code, message] of [['https://x.y', 'nur Buchstaben'], ['hello', 'beginnt mit einer 0'], ['0;P;c', 'nicht vollständig'], [first.code, 'heißt „Ranked“']] as const) {
    type(CODE, code);
    expect(alert()).toContain(message);
    expect(button('Hinzufügen').disabled).toBe(true);
  }
});

it('takes no more than the list may hold', () => {
  show(Array.from({ length: MAX_CROSSHAIRS }, (_, i) => ({ id: `${i}`, name: `${i}`, code: `0;P;xy;${i}` })));
  type(CODE, '0;P;c;5');
  expect(alert()).toContain('Mehr als 60');
  expect(button('Kästchen').disabled).toBe(true);
});

it('deletes with a way back to the same place', () => {
  show([first, second]);
  press('„Ranked“ löschen');
  expect(list()).toEqual([second]);
  toasts[0]!.action!.run();
  expect(list()).toEqual([first, second]);
});

it('brings a deleted one back after the page was left, without losing newer ones', async () => {
  show([first]);
  press('„Ranked“ löschen');
  await unmount(page!);
  page = undefined;
  app.settings.games.crosshairs = [second];
  toasts[0]!.action!.run();
  expect(list()).toEqual([first, second]);
});

it('keeps the keyboard in the list after deleting', async () => {
  show([first, second]);
  press('„Punkt“ löschen');
  await vi.waitFor(() => expect(document.activeElement).toBe(button('„Ranked“ löschen')));
});

it('copies the code', async () => {
  show([first, second]);
  press('Code von „Punkt“ kopieren');
  await vi.waitFor(() => expect(button('Kopiert')).toBeTruthy());
  expect(writeText).toHaveBeenLastCalledWith(second.code);
});

it('changes only what the editor was used for', () => {
  show([first, second]);
  press('„Ranked“ bearbeiten');
  press('Rot');
  type('Innere Linien, Abstand', '7');
  press('Punkt in der Mitte');
  expect(list()).toEqual([first, second]);
  document.querySelector<HTMLFormElement>('#crosshair')!.requestSubmit();
  flushSync();
  expect(list()).toEqual([{ ...first, code: '0;s;1;P;c;7;h;0;d;1;0l;4;0o;7;1b;0;S;c;4' }, second]);
  expect(document.querySelector('dialog')).toBeNull();
});

it('asks before changes are lost', () => {
  show([first]);
  press('„Ranked“ bearbeiten');
  press('Abbrechen');
  expect(document.querySelector('dialog')).toBeNull();
  press('„Ranked“ bearbeiten');
  press('Umriss');
  press('Abbrechen');
  press('Verwerfen');
  expect(document.querySelector('dialog')).toBeNull();
  expect(list()).toEqual([first]);
});

it('starts a new one from a template', () => {
  show([first]);
  press('Kästchen');
  document.querySelector<HTMLFormElement>('#crosshair')!.requestSubmit();
  flushSync();
  expect(list()).toMatchObject([{ name: 'Kästchen' }, first]);
  expect(list()[0]!.id).not.toBe('');
});
