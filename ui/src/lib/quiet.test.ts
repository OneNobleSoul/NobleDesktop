// The script that the app runs in its pages during discreet mode.
import { afterEach, expect, it } from 'vitest';
import script from '../../../src-tauri/src/quiet.js?raw';

const run = (on: boolean, own = true) => new Function(script.replace('(ON, OWN, ENDING)', `(${on}, ${own}, 'ending')`))();
const later = () => new Promise((done) => setTimeout(done));
const all = () => [...document.body.querySelectorAll('*')].map((el) => Object.fromEntries([...el.attributes].map((a) => [a.name, a.value])));
const rightClick = (selector: string): boolean =>
  document.querySelector(selector)!.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true }));

afterEach(() => {
  run(false);
  document.body.innerHTML = '';
});

it('has the place where the app puts its values', () => {
  expect(script.match(/\(ON, OWN, ENDING\)/g)).toHaveLength(1);
});

it('turns tooltips into names and gives them back', async () => {
  const html = [
    '<button title="Schließen"><svg></svg></button>', '<a title="Mehr">Text</a>', '<i title="A" aria-label="B"></i>', '<input list="zones" title="Zone">',
  ];
  document.body.innerHTML = html.join('');
  const before = all();
  run(true);
  expect(document.querySelectorAll('[title], [list]')).toHaveLength(0);
  expect(document.querySelector('button')!.getAttribute('aria-label')).toBe('Schließen');
  expect(document.querySelector('a')!.hasAttribute('aria-label')).toBe(false);
  expect(document.querySelector('i')!.getAttribute('aria-label')).toBe('B');
  run(false);
  expect(all()).toEqual(before);
  await later();
  expect(all()).toEqual(before);
});

it('also finds what comes or changes later', async () => {
  run(true);
  document.body.innerHTML = '<p><button title="Eins"></button></p>';
  await later();
  const button = document.querySelector('button')!;
  expect([button.title, button.getAttribute('aria-label')]).toEqual(['', 'Eins']);
  button.title = 'Zwei';
  await later();
  expect([button.title, button.getAttribute('aria-label')]).toEqual(['', 'Zwei']);
  run(false);
  expect([button.title, button.getAttribute('aria-label')]).toEqual(['Zwei', null]);
});

it('can begin twice and still ends', async () => {
  document.body.innerHTML = '<button title="Eins"></button>';
  run(true);
  run(true);
  run(false);
  expect(document.body.innerHTML).toBe('<button title="Eins"></button>');
  document.querySelector('button')!.title = 'Zwei';
  await later();
  expect(document.querySelector('button')!.title).toBe('Zwei');
});

it('keeps the menu of text fields only', () => {
  document.body.innerHTML = '<div></div><input><b contenteditable><u></u></b>';
  expect(rightClick('div')).toBe(true);
  run(true);
  expect(['div', 'input', 'u'].map(rightClick)).toEqual([false, true, true]);
  run(false);
  expect(rightClick('div')).toBe(true);
});

it('marks our own pages only', () => {
  run(true, false);
  expect(document.documentElement.hasAttribute('data-quiet')).toBe(false);
  expect(document.adoptedStyleSheets).toHaveLength(0);
  run(true);
  expect(document.documentElement.hasAttribute('data-quiet')).toBe(true);
  expect(document.adoptedStyleSheets).toHaveLength(1);
  run(false);
  expect(document.documentElement.hasAttribute('data-quiet')).toBe(false);
  expect(document.adoptedStyleSheets).toHaveLength(0);
});
