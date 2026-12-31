import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { RecorderSession } from './session.svelte';

const mocks = vi.hoisted(() => ({ call: vi.fn(), stop: vi.fn() }));
vi.mock('$lib/ipc', () => ({ call: mocks.call }));
vi.mock('./capture', () => ({
  openScreen: async () => ({}),
  addSound: async () => ({ stream: {}, picture: { addEventListener() {}, getSettings: () => ({}) }, microphone: true, stop: mocks.stop }),
}));

const options = { fps: 30, systemAudio: false, microphone: false };
let refuses: 'new' | 'start' | null;

beforeEach(() => {
  vi.useFakeTimers();
  mocks.stop.mockReset();
  mocks.call.mockReset().mockImplementation(async (command: string) => (command === 'rec_begin' ? 'f1' : { path: '' }));
  refuses = null;
  vi.stubGlobal(
    'MediaRecorder',
    class {
      static isTypeSupported = () => true;
      state = 'inactive';
      constructor() {
        if (refuses === 'new') throw new Error('size not supported');
      }
      start(): void {
        if (refuses === 'start') throw new Error('size not supported');
        this.state = 'recording';
      }
    },
  );
  vi.stubGlobal('navigator', { ...navigator, mediaDevices: { getDisplayMedia: () => {} } });
});
afterEach(() => vi.unstubAllGlobals());

const ended = () => mocks.call.mock.calls.filter(([command]) => command === 'rec_end').map(([, args]) => args);

it.each(['new', 'start'] as const)('removes the empty file when the encoder refuses (%s)', async (when) => {
  refuses = when;
  const session = new RecorderSession();
  void session.start(options);
  await vi.advanceTimersByTimeAsync(3500);
  expect(ended()).toEqual([{ id: 'f1', discard: true }]);
  expect(session.phase).toBe('failed');
  expect(session.problem).toEqual({ kind: 'capture', detail: 'size not supported' });
  expect(mocks.stop).toHaveBeenCalled();
});

it('blames the disk when the file cannot be created', async () => {
  mocks.call.mockRejectedValue(new Error('disk full'));
  const session = new RecorderSession();
  void session.start(options);
  await vi.advanceTimersByTimeAsync(3500);
  expect(ended()).toEqual([]);
  expect(session.problem).toEqual({ kind: 'write', detail: 'disk full' });
});

it('stays quiet when the user cancels while the file is removed', async () => {
  refuses = 'start';
  let remove = () => {};
  mocks.call.mockImplementation((command: string) => (command === 'rec_begin' ? Promise.resolve('f1') : new Promise<void>((resolve) => (remove = resolve))));
  const session = new RecorderSession();
  void session.start(options);
  await vi.advanceTimersByTimeAsync(3500);
  void session.discard();
  remove();
  await vi.advanceTimersByTimeAsync(0);
  expect(session.phase).toBe('idle');
  expect(session.problem).toBeNull();
  expect(ended()).toHaveLength(1);
});
