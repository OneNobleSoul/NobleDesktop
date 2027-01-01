import { readFileSync } from 'node:fs';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';

interface Noble { version: number; state?: Record<string, unknown>; on: (type: string, fn: (value: never) => void) => void; save: (value: unknown) => void }
type Message = { type: string; [field: string]: unknown };
const script = readFileSync(`${__dirname}/noble-1.js`, 'utf8');
const state = { theme: { '--accent': '#f00', 'color-scheme': 'dark' }, scheme: 'dark', language: 'de', options: { minutes: 5 }, paused: false, instance: 'a' };

let noble: Noble;
let sent: Message[];
let port: { onmessage?: (e: { data: unknown }) => void; postMessage: (m: Message) => void };
const tell = (data: unknown) => port.onmessage!({ data });
const of = (type: string) => sent.filter((m) => m.type === type);
const greet = (source: unknown, data: unknown, ports: unknown[]) => window.dispatchEvent(Object.assign(new Event('message'), { source, data, ports }));
const connect = () => greet(window, { noble: 1 }, [port]);

/** What the script listens to. Every test loads it again. */
let listeners: Parameters<typeof window.addEventListener>[];

beforeEach(() => {
  vi.useFakeTimers();
  vi.spyOn(window, 'postMessage').mockImplementation(() => {});
  listeners = [];
  const add = window.addEventListener.bind(window);
  vi.stubGlobal('addEventListener', (...args: Parameters<typeof add>) => {
    listeners.push(args);
    add(...args);
  });
  document.head.innerHTML = '';
  document.documentElement.removeAttribute('style');
  document.body.innerHTML = '<button><i></i></button><p></p>';
  sent = [];
  port = { postMessage: (m) => void sent.push(structuredClone(m)) };
  (0, eval)(script);
  noble = (globalThis as unknown as { noble: Noble }).noble;
});
afterEach(() => {
  for (const args of listeners) window.removeEventListener(...args);
  vi.unstubAllGlobals();
  vi.useRealTimers();
  vi.restoreAllMocks();
});

it('says hello at once and takes one port, from the desk only', () => {
  expect(window.postMessage).toHaveBeenCalledExactlyOnceWith({ noble: 1, type: 'hello' }, '*');
  const other = { postMessage: vi.fn() };
  greet({}, { noble: 1 }, [other]);
  greet(window, { noble: 2 }, [other]);
  greet(window, null, [other]);
  greet(window, { noble: 1 }, []);
  connect();
  greet(window, { noble: 1 }, [other]);
  tell({ type: 'ping', n: 3 });
  expect(sent).toEqual([{ type: 'pong', n: 3 }]);
  expect(other).not.toHaveProperty('onmessage');
});

it('applies the theme and passes the state on, also to those who ask later', () => {
  connect();
  const early = vi.fn();
  noble.on('state', early);
  expect(noble.state).toBeUndefined();
  expect(early).not.toHaveBeenCalled();
  tell({ type: 'state', ...state });
  expect(document.documentElement.style.getPropertyValue('--accent')).toBe('#f00');
  // The frame stays see-through only with the scheme of the page around it.
  expect(document.documentElement.style.colorScheme).toBe('');
  const late = vi.fn();
  noble.on('state', late);
  for (const fn of [early, late]) expect(fn).toHaveBeenCalledExactlyOnceWith(expect.objectContaining({ language: 'de', options: { minutes: 5 } }));
  expect(noble.state).toMatchObject({ paused: false, scheme: 'dark' });
});

it('tells what is stored, also when that is nothing', () => {
  const stored = vi.fn();
  noble.on('store', stored);
  connect();
  tell({ type: 'store', value: null });
  tell({ type: 'store', value: { n: 1 } });
  expect(stored.mock.calls).toEqual([[null], [{ n: 1 }]]);
});

it('keeps what is saved before there is a port, and sends at most ten a second', () => {
  noble.save({ n: 1 });
  noble.save({ n: 2 });
  expect(sent).toEqual([]);
  connect();
  expect(sent).toEqual([{ type: 'save', json: '{"n":2}' }]);
  for (let ms = 0; ms < 1000; ms++) {
    noble.save({ ms });
    vi.advanceTimersByTime(1);
  }
  vi.advanceTimersByTime(1000);
  expect(sent.length).toBeLessThanOrEqual(12);
  expect(sent.at(-1)).toEqual({ type: 'save', json: '{"ms":999}' });
});

it('says what is wrong with a call', () => {
  connect();
  expect(() => noble.on('click', () => {})).toThrow("noble.on needs 'state' or 'store' and a function");
  expect(() => noble.on('state', undefined as never)).toThrow(TypeError);
  expect(() => noble.on('toString', () => {})).toThrow(TypeError);
  expect(() => noble.save(() => {})).toThrow('fits into JSON');
  // It is the bytes that count, not the letters.
  expect(() => noble.save('ä'.repeat(9000))).toThrow(RangeError);
  noble.save('a'.repeat(16_382));
  noble.save(undefined);
  vi.advanceTimersByTime(1000);
  expect(sent.at(-1)).toEqual({ type: 'save', json: 'null' });
});

it('turns the mouse into events of the page', () => {
  connect();
  const button = document.querySelector('button')!;
  const [icon, text] = [button.querySelector('i')!, document.querySelector('p')!];
  let under: Element = icon;
  document.elementFromPoint = vi.fn(() => under);
  const seen: string[] = [];
  for (const type of ['pointerdown', 'pointermove', 'pointerup', 'pointercancel', 'click', 'wheel']) document.addEventListener(type, (e) => seen.push(`${type} ${(e.target as Element).localName}`));
  const mouse = (kind: string, fields = {}) => tell({ type: 'pointer', kind, x: 0.5, y: 0.25, dx: 0, dy: 0, buttons: 0, ...fields });

  mouse('move');
  expect(document.elementFromPoint).toHaveBeenLastCalledWith(innerWidth / 2, innerHeight / 4);
  expect(button.hasAttribute('data-hover')).toBe(true);
  mouse('down', { buttons: 1 });
  mouse('up');
  expect(seen.splice(0)).toEqual(['pointermove i', 'pointerdown i', 'pointerup i', 'click i']);

  // Dragged from the icon to the edge of the same button, and then to something else.
  mouse('down');
  under = button;
  mouse('up');
  expect(seen.splice(0)).toContain('click button');
  mouse('down');
  under = text;
  mouse('move');
  expect(button.hasAttribute('data-hover')).toBe(false);
  mouse('up');
  expect(seen.splice(0)).toEqual(['pointerdown button', 'pointermove button', 'pointerup button', 'click body']);

  under = button;
  mouse('down');
  mouse('leave');
  mouse('leave');
  expect(seen.splice(0)).toEqual(['pointerdown button', 'pointercancel button']);
  button.disabled = true;
  mouse('down');
  mouse('up');
  expect(seen.splice(0)).toEqual(['pointerdown button', 'pointerup button']);

  const scrolled = (document.documentElement.scrollBy = vi.fn());
  mouse('wheel', { dy: 100 });
  expect(seen).toEqual(['wheel button']);
  expect(scrolled).toHaveBeenCalledExactlyOnceWith(0, 100);
  button.addEventListener('wheel', (e) => e.preventDefault());
  mouse('wheel', { dy: 100 });
  expect(scrolled).toHaveBeenCalledOnce();
});

it('reports errors, one a second', () => {
  connect();
  vi.stubGlobal('reportError', (error: unknown) => window.dispatchEvent(Object.assign(new Event('error'), { message: String(error), filename: 'http://widget.w0.localhost/a/main.js', lineno: 4 })));
  const after = vi.fn();
  noble.on('state', () => {
    throw new Error('first');
  });
  noble.on('state', after);
  tell({ type: 'state', ...state });
  expect(after).toHaveBeenCalledOnce();
  expect(of('error')).toEqual([{ type: 'error', text: 'Error: first (main.js:4)' }]);
  for (let i = 0; i < 50; i++) window.dispatchEvent(Object.assign(new Event('unhandledrejection'), { reason: `${i}${'x'.repeat(999)}` }));
  expect(of('error')).toHaveLength(1);
  vi.advanceTimersByTime(1000);
  expect(of('error')).toHaveLength(2);
  expect(of('error')[1]!.text).toMatch(/^49x{298}$/);
});
