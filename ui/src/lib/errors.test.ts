import { beforeEach, expect, it, vi } from 'vitest';

const sent = vi.hoisted(() => [] as { view: string; message: string }[]);
vi.mock('./ipc', () => ({
  call: async (_: string, args: { view: string; message: string }) => {
    sent.push(args);
    throw new Error('the backend is gone');
  },
}));

let report: typeof import('./errors').logError;
const messages = () => sent.map((s) => s.message);

beforeEach(async () => {
  sent.length = 0;
  vi.resetModules();
  history.replaceState(null, '', '/?view=flyout&panel=quick');
  ({ logError: report } = await import('./errors'));
});

it('writes one short line with the window it comes from', () => {
  report(new TypeError('x is not\n  a function'));
  report('a'.repeat(900));
  expect(sent[0]).toEqual({ view: 'flyout', message: 'TypeError: x is not a function' });
  expect(sent[1]!.message).toHaveLength(200);
});

it('leaves out what somebody may have written', () => {
  report(new SyntaxError('Unexpected token h in JSON: "hello diary"'));
  expect(messages()).toEqual(['SyntaxError']);
});

it('stays quiet about layouts that need two frames, and about nothing', () => {
  report('ResizeObserver loop completed with undelivered notifications.');
  report(new Error('ResizeObserver loop limit exceeded'));
  report('');
  expect(sent).toEqual([]);
});

it('reports the same error once a minute', () => {
  report(new Error('again'), 0);
  report(new Error('again'), 59_999);
  expect(sent).toHaveLength(1);
  report(new Error('again'), 60_000);
  expect(sent).toHaveLength(2);
});

it('reports at most twenty errors a minute', () => {
  for (let i = 0; i < 50; i++) report(new Error(`number ${i}`), i);
  expect(sent).toHaveLength(20);
  report(new Error('later'), 60_100);
  expect(messages().at(-1)).toBe('Error: later');
});

it('accepts only a plain name of the window', () => {
  history.replaceState(null, '', `/?view=${encodeURIComponent('hub\n<b>')}`);
  report(new Error('x'));
  expect(sent[0]!.view).toBe('hubb');
});
