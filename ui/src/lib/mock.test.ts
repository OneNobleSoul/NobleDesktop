import { afterEach, beforeEach, expect, it } from 'vitest';
import type { Backend } from './ipc';
import { createMock } from './mock';
import { base64Decode, base64Encode } from './tools/encode';
import type { StoredSnippet } from './types';

const open = (query = ''): Backend => {
  history.replaceState(null, '', `/?${query}`);
  return createMock();
};
beforeEach(() => void (HTMLCanvasElement.prototype.getContext = (() => null) as never));
afterEach(() => history.replaceState(null, '', '/'));

it('has text snippets that can be read, and stores new ones', async () => {
  const mock = open();
  const list = (await mock.call('items_list', { kind: 'snippets' })) as StoredSnippet[];
  expect(list.map((s) => base64Decode(s.text64))).toEqual([expect.stringContaining('Hallo {name}'), 'nmap -sV {ziel}', expect.stringContaining('{{7*7}}')]);
  for (const { text64, fields } of list) for (const name of fields) expect(base64Decode(text64)).toContain(`{${name}}`);
  const saved = (await mock.call('items_save', { kind: 'snippets', item: { title: 'Ping', text64: base64Encode('ping {ziel}') } })) as StoredSnippet;
  expect(saved).toMatchObject({ title: 'Ping', keywords: '', fields: [] });
  expect(saved.updatedAt).toBeGreaterThan(list[0]!.updatedAt - 1);
  expect(await open('empty').call('items_list', { kind: 'snippets' })).toEqual([]);
});

it('takes the strip of a dock off every screen that has one', async () => {
  const free = async (query: string) => {
    const { monitors, workAreas } = await open(query).call('get_env', {});
    expect(workAreas).toEqual(monitors.map(({ x, y, width, height }) => ({ x, y, w: width, h: height })));
    return monitors.map((m) => m.height - m.workHeight > 0);
  };
  const dock = (change: object) => `&set=${encodeURIComponent(JSON.stringify({ dock: change, appearance: { dock: { edge: 'bottom' } } }))}`;
  expect(await free('')).toEqual([true]);
  expect(await free('monitors=2')).toEqual([true, false]);
  expect(await free(`monitors=2${dock({ screens: 'all' })}`)).toEqual([true, true]);
  expect(await free(`monitors=2${dock({ screens: 'chosen', monitors: [1] })}`)).toEqual([false, true]);
  expect(await free(`monitors=2${dock({ screens: 'all', autohide: true })}`)).toEqual([false, false]);
});

it('tells when the view for a second screen opens', async () => {
  for (const [query, monitor] of [['', 0], ['monitors=2', 1]] as const) {
    const mock = open(query);
    const heard = new Promise((done) => void mock.on('beside', done));
    await mock.call('beside_show', { on: true });
    expect(await heard).toEqual({ monitor, byHand: true });
  }
  expect(await open('monitors=2&beside=game').call('beside_state', {})).toEqual({ monitor: 1, byHand: false });
});

it('shows the states that the address asks for', async () => {
  const paste = (query: string) => open(query).call('snippet_paste', { text: 'id\nwhoami', how: 'ask' });
  expect([await paste(''), await paste('paste=terminal'), await paste('paste=game')].map(({ outcome }) => outcome)).toEqual(['pasted', 'ask', 'copied']);
  expect((await open('rewards=48').call('rewards_state', {})).total).toBe(48);
  expect(await open('shot=large').call('shot_open', {})).toMatchObject({ width: 3840, scale: 1.5 });
  const bytes = new Uint8Array(4);
  expect(await open().call('shot_save', bytes)).toContain('.png');
  await expect(open('shot=gone').call('shot_open', {})).rejects.toThrow('the picture is gone');
});
