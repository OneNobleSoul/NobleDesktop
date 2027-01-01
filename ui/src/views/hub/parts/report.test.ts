import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { app } from '$lib/state/app.svelte';
import { setLanguage } from '$lib/state/i18n.svelte';
import type { Env } from '$lib/types';
import ReportDialog from './ReportDialog.svelte';

const backend = vi.hoisted(() => ({ calls: [] as [string, unknown][], answers: {} as Record<string, () => unknown> }));
vi.mock('$lib/ipc', () => ({
  call: async (cmd: string, args: unknown) => {
    backend.calls.push([cmd, args]);
    return backend.answers[cmd]?.();
  },
  on: () => () => {},
}));

const clipboard = vi.fn(async (_: string) => {});
let dialog: ReturnType<typeof mount>;
const settle = async () => {
  await new Promise((done) => setTimeout(done));
  flushSync();
};
const onclose = vi.fn();
const open = async () => {
  dialog = mount(ReportDialog, { target: document.body, props: { onclose } });
  await settle();
};
const button = (label: string) => [...document.querySelectorAll('button')].find((b) => b.textContent.trim() === label)!;
const press = async (label: string) => {
  button(label).click();
  await settle();
};
const note = () => document.querySelector('[role="status"]')!.textContent;
const field = () => document.querySelector('textarea');
const write = (text: string) => {
  field()!.value = text;
  field()!.dispatchEvent(new Event('input', { bubbles: true }));
  flushSync();
};

beforeEach(() => {
  setLanguage('en');
  app.env = { version: '0.1.0', osBuild: 26100 } as Env;
  backend.answers = { report_build: () => 'the report' };
  backend.calls.length = 0;
  clipboard.mockClear();
  onclose.mockClear();
  vi.stubGlobal('navigator', { language: 'en', clipboard: { writeText: clipboard } });
  HTMLDialogElement.prototype.showModal ??= () => {};
  HTMLDialogElement.prototype.close ??= () => {};
  HTMLCanvasElement.prototype.getContext = () => null;
});
afterEach(async () => {
  await unmount(dialog);
  vi.unstubAllGlobals();
});

it('passes on what the user has made of it, and only after a click', async () => {
  await open();
  expect(backend.calls).toEqual([['report_build', { renderer: '' }]]);
  expect(clipboard).not.toHaveBeenCalled();
  expect(field()!.value).toBe('the report');
  write('less');
  await press('Report on GitHub');
  expect(clipboard).toHaveBeenCalledWith('less');
  const { url } = backend.calls.at(-1)![1] as { url: string };
  expect(url).not.toContain('less');
  expect(note()).toBe('Report copied. Paste it on the page. Everyone can read it there.');
  expect(Object.fromEntries(new URL(url).searchParams)).toEqual({ template: 'fehler.yml', version: '0.1.0, Windows 10.0.26100' });

  backend.answers.report_save = () => null;
  await press('Save');
  expect(backend.calls.at(-1)).toEqual(['report_save', { text: 'less' }]);
  expect(note(), 'nothing was saved').toBe('');
});

it('opens one window for saving, however often somebody clicks', async () => {
  let answer = (_: string) => {};
  backend.answers.report_save = () => new Promise((done) => (answer = done));
  await open();
  await press('Save');
  expect(button('Save').disabled).toBe(true);
  await press('Save');
  expect(backend.calls.filter(([cmd]) => cmd === 'report_save')).toHaveLength(1);
  answer('C:\\x.txt');
  await settle();
  expect(button('Save').disabled).toBe(false);
  expect(note()).toBe('Report saved');
});

it('opens the page once after a double click', async () => {
  await open();
  button('Report on GitHub').click();
  await press('Report on GitHub');
  expect(backend.calls.filter(([cmd]) => cmd === 'open_url')).toHaveLength(1);
  await press('Report on GitHub');
  expect(backend.calls.filter(([cmd]) => cmd === 'open_url'), 'later it works again').toHaveLength(2);
});

it('says why something did not work, and leaves the text alone', async () => {
  backend.answers.report_save = () => Promise.reject(new Error('Access is denied. (os error 5)'));
  await open();
  await press('Save');
  expect(note()).toBe('Windows denied access.');
  expect([field()!.value, button('Save').disabled]).toEqual(['the report', false]);
  clipboard.mockRejectedValueOnce(new Error('no focus'));
  await press('Report on GitHub');
  expect(note()).toBe('That did not work: no focus');
  expect(backend.calls.some(([cmd]) => cmd === 'open_url')).toBe(false);
});

it('offers another try when there is no report', async () => {
  backend.answers.report_build = () => Promise.reject(new Error('the task was stopped'));
  await open();
  expect(field()).toBeNull();
  expect(document.querySelector('.body')!.textContent).toContain('The report could not be created.');
  expect(note()).toBe('That did not work: the task was stopped');
  expect(['Copy', 'Save', 'Report on GitHub'].every((label) => button(label).disabled)).toBe(true);
  backend.answers.report_build = () => 'second';
  await press('Try again');
  expect(field()!.value).toBe('second');
});

it('asks before changes are lost, unless they are kept somewhere', async () => {
  await open();
  await press('Close');
  expect(onclose).toHaveBeenCalledTimes(1);
  write('mine');
  await press('Close');
  expect(onclose).toHaveBeenCalledTimes(1);
  await press('Cancel');
  expect(field()!.value).toBe('mine');
  await press('Close');
  await press('Discard');
  expect(onclose).toHaveBeenCalledTimes(2);
  await press('Copy');
  await press('Close');
  expect(onclose).toHaveBeenCalledTimes(3);
});
