import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { GuestHost, type GuestPointer, type GuestState } from './host';

/** One end of a channel that answers at once. Like a real one it keeps what comes before somebody listens. */
class Port {
  #listener: ((e: { data: unknown }) => void) | undefined;
  #early: unknown[] = [];
  other!: Port;
  closed = false;
  set onmessage(listener: (e: { data: unknown }) => void) {
    this.#listener = listener;
    this.#early.splice(0).forEach((data) => listener({ data }));
  }
  postMessage(data: unknown): void {
    if (this.closed || this.other.closed) return;
    if (this.other.#listener) this.other.#listener({ data });
    else this.other.#early.push(data);
  }
  close(): void {
    this.closed = true;
  }
}
type Message = { type: string; [field: string]: unknown };

const state = (fields: Partial<GuestState> = {}): GuestState => ({
  theme: { '--accent': '#f00' }, scheme: 'dark', language: 'de', options: { minutes: 5 }, paused: false, instance: 'a', ...fields,
});
const move = (x: number, kind: GuestPointer['kind'] = 'move'): GuestPointer => ({ kind, x, y: 0, dx: 0, dy: 0, buttons: 0 });

let hosts: GuestHost[];
/** A widget and everything the desk hears of it. */
function setup() {
  const post = vi.fn();
  const frame = { parent: window, postMessage: post } as unknown as Window;
  const events = { ready: vi.fn(), save: vi.fn(), error: vi.fn(), stop: vi.fn() };
  const host = new GuestHost(() => frame, events);
  hosts.push(host);
  const say = (data: unknown, source: unknown = frame) => window.dispatchEvent(Object.assign(new Event('message'), { data, source }));
  const got: Message[] = [];
  let port: Port;
  const hello = () => {
    say({ noble: 1, type: 'hello' });
    const [, , ports] = post.mock.calls.at(-1)! as unknown as [unknown, string, Port[]];
    port = ports[0]!;
    port.onmessage = ({ data }) => {
      const message = data as Message;
      got.push(message);
      if (message.type === 'ping' && answers) send({ type: 'pong', n: message.n });
    };
  };
  const send = (data: unknown) => port.postMessage(data);
  let answers = true;
  return { frame, host, events, got, hello, say, send, hang: () => (answers = false), of: (type: string) => got.filter((m) => m.type === type) };
}

beforeEach(() => {
  hosts = [];
  vi.useFakeTimers({ now: 50_000, toFake: ['setTimeout', 'clearTimeout', 'performance', 'requestAnimationFrame', 'cancelAnimationFrame'] });
  vi.stubGlobal('MessageChannel', class {
    port1 = new Port();
    port2 = new Port();
    constructor() {
      this.port1.other = this.port2;
      this.port2.other = this.port1;
    }
  });
  vi.spyOn(console, 'warn').mockImplementation(() => {});
});
afterEach(() => {
  hosts.forEach((host) => host.destroy());
  vi.useRealTimers();
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
});

describe('the start', () => {
  it('tells everything once the widget has said hello, what it has stored first', () => {
    const w = setup();
    w.host.state(state({ fonts: [{ family: 'Nunito Variable', data: new ArrayBuffer(4) }] }));
    w.host.store({ n: 1 });
    w.hello();
    expect(w.frame.postMessage).toHaveBeenCalledExactlyOnceWith({ noble: 1 }, '*', [expect.anything()]);
    expect(w.got.map((m) => m.type)).toEqual(['store', 'state', 'ping']);
    expect(w.got[1]).toMatchObject({ theme: { '--accent': '#f00' }, options: { minutes: 5 }, fonts: [{ family: 'Nunito Variable' }] });
  });

  it('is over only when the widget has answered', () => {
    const w = setup();
    w.hang();
    w.host.state(state());
    w.hello();
    expect(w.events.ready).not.toHaveBeenCalled();
    w.send({ type: 'pong', n: 2 });
    expect(w.events.ready).not.toHaveBeenCalled();
    w.send({ type: 'pong', n: 1 });
    w.send({ type: 'pong', n: 1 });
    expect(w.events.ready).toHaveBeenCalledOnce();
  });

  it('listens to nobody else', () => {
    const w = setup();
    const hello = { noble: 1, type: 'hello' };
    w.say(hello, window);
    w.say(hello, { parent: window });
    w.say(hello, null);
    w.say({ noble: 2, type: 'hello' });
    w.say('hello');
    w.say(null);
    expect(w.frame.postMessage).not.toHaveBeenCalled();
    w.hello();
    expect(w.frame.postMessage).toHaveBeenCalledOnce();
  });

  it('gives no port to a frame inside the widget', () => {
    const w = setup();
    w.say({ noble: 1, type: 'hello' }, { parent: w.frame });
    expect(w.frame.postMessage).not.toHaveBeenCalled();
  });

  it('has 15 seconds', () => {
    const w = setup();
    vi.advanceTimersByTime(14_999);
    expect(w.events.stop).not.toHaveBeenCalled();
    vi.advanceTimersByTime(1);
    expect(w.events.stop).toHaveBeenCalledExactlyOnceWith('noStart');
    w.say({ noble: 1, type: 'hello' });
    expect(w.frame.postMessage).not.toHaveBeenCalled();
  });
});

describe('the state', () => {
  it('is sent when something has changed, fonts only for other families', () => {
    const w = setup();
    const fonts = (family: string) => [{ family, data: new ArrayBuffer(4) }];
    w.hello();
    w.host.state(state({ fonts: fonts('A') }));
    w.host.state(state({ fonts: fonts('A') }));
    w.host.state(state({ fonts: fonts('A'), paused: true }));
    w.host.state(state({ fonts: fonts('B'), paused: true }));
    expect(w.of('state').map((m) => [m.paused, 'fonts' in m])).toEqual([[false, true], [true, false], [true, true]]);
  });
});

describe('a widget is halted', () => {
  it('after two pings without an answer, and not for a slow one', () => {
    const w = setup();
    w.host.state(state());
    w.hello();
    vi.advanceTimersByTime(60_000);
    expect(w.of('ping')).toHaveLength(13);
    w.hang();
    vi.advanceTimersByTime(5000);
    vi.advanceTimersByTime(5000);
    // An old answer does not count, the last one does.
    w.send({ type: 'pong', n: 14 });
    w.send({ type: 'pong', n: 15 });
    vi.advanceTimersByTime(10_000);
    expect(w.events.stop).not.toHaveBeenCalled();
    w.send({ type: 'pong', n: 16 });
    vi.advanceTimersByTime(5000);
    expect(w.events.stop).toHaveBeenCalledExactlyOnceWith('silent');
    w.send({ type: 'pong', n: 17 });
    w.host.state(state({ paused: true }));
    expect(w.of('state')).toHaveLength(1);
  });

  it('above 100 messages in a second, without looking at the one too many', () => {
    const w = setup();
    w.hello();
    vi.advanceTimersByTime(1000);
    for (let second = 0; second < 3; second++) {
      for (let i = 0; i < 100; i++) (i % 2 ? w.send : w.say)('x');
      vi.advanceTimersByTime(1000);
    }
    expect(w.events.stop).not.toHaveBeenCalled();
    for (let i = 0; i < 100; i++) w.send(undefined);
    const last = Object.defineProperty(new Event('message'), 'data', { get: () => expect.unreachable() });
    window.dispatchEvent(Object.assign(last, { source: w.frame }));
    expect(w.events.stop).toHaveBeenCalledExactlyOnceWith('flood');
  });

  it('when a single message is huge', () => {
    const w = setup();
    w.hello();
    const huge = Object.defineProperty(new Event('message'), 'data', { get: () => vi.advanceTimersByTime(201) });
    window.dispatchEvent(Object.assign(huge, { source: w.frame }));
    expect(w.events.stop).toHaveBeenCalledExactlyOnceWith('flood');
  });

  it('for the messages of the frames in its page', () => {
    const [w, other] = [setup(), setup()];
    // Long after the last message of that kind.
    vi.advanceTimersByTime(5000);
    for (let i = 0; i < 101; i++) w.say(i, { parent: { parent: w.frame } });
    expect(w.events.stop).toHaveBeenCalledExactlyOnceWith('flood');
    // What was still on its way is nobody else's.
    for (let i = 0; i < 300; i++) w.say(i, null);
    expect(other.events.stop).not.toHaveBeenCalled();
  });

  it('with all others when nobody knows who sends so much', () => {
    // The clock starts anew for every test, so this has to be later than what the others have left.
    vi.advanceTimersByTime(600_000);
    const all = [setup(), setup()];
    for (let i = 0; i < 101; i++) all[0]!.say(i, null);
    for (const w of all) expect(w.events.stop).toHaveBeenCalledExactlyOnceWith('flood');
  });

  it('when it loads another page or says hello again', () => {
    const [a, b] = [setup(), setup()];
    a.host.loaded();
    expect(a.events.stop).not.toHaveBeenCalled();
    a.host.loaded();
    a.host.loaded();
    expect(a.events.stop).toHaveBeenCalledExactlyOnceWith('left');
    b.hello();
    b.say({ noble: 1, type: 'hello' });
    expect(b.events.stop).toHaveBeenCalledExactlyOnceWith('left');
  });
});

describe('what a widget saves', () => {
  const json = (n: unknown) => ({ type: 'save', json: JSON.stringify(n) });

  it('is written at once and then once a second, the last value wins', () => {
    const w = setup();
    w.hello();
    for (const n of [1, 2, 3]) w.send(json(n));
    expect(w.events.save.mock.calls).toEqual([[1]]);
    vi.advanceTimersByTime(999);
    expect(w.events.save).toHaveBeenCalledOnce();
    vi.advanceTimersByTime(1);
    expect(w.events.save.mock.calls).toEqual([[1], [3]]);
    vi.advanceTimersByTime(5000);
    w.send(json(4));
    expect(w.events.save).toHaveBeenLastCalledWith(4);
  });

  it('is not lost when it goes away or is halted', () => {
    const [a, b] = [setup(), setup()];
    for (const w of [a, b]) {
      w.hello();
      w.send(json(1));
      w.send(json({ last: true }));
    }
    a.host.destroy();
    b.host.halt('flood');
    for (const w of [a, b]) expect(w.events.save).toHaveBeenLastCalledWith({ last: true });
    expect(a.events.stop).not.toHaveBeenCalled();
    vi.advanceTimersByTime(20_000);
    expect(a.events.save).toHaveBeenCalledTimes(2);
  });

  it('is left alone when it is stored already', () => {
    const w = setup();
    w.hello();
    w.host.store({ n: 1 });
    w.send(json({ n: 1 }));
    expect(w.events.save).not.toHaveBeenCalled();
    w.send(json(null));
    expect(w.events.save).toHaveBeenCalledExactlyOnceWith(null);
  });

  it('has to be JSON of at most 16 KB', () => {
    const w = setup();
    w.hello();
    for (const bad of ['{', 'undefined', '', '['.repeat(9000), JSON.stringify('x'.repeat(16_383)), 5, null, { length: 1 }]) w.send({ type: 'save', json: bad });
    expect(w.events.save).not.toHaveBeenCalled();
    w.send(json('x'.repeat(16_382)));
    expect(w.events.save).toHaveBeenCalledOnce();
  });
});

describe('other messages', () => {
  it('shortens errors and ignores what it does not know', () => {
    const w = setup();
    w.hello();
    for (const odd of [null, undefined, 7, 'save', [], {}, { type: 'constructor' }, { type: 'error', text: { length: 1 } }, { type: 'pong' }]) w.send(odd);
    expect(w.events.error).not.toHaveBeenCalled();
    w.send({ type: 'error', text: 'x'.repeat(5000) });
    expect(w.events.error).toHaveBeenCalledExactlyOnceWith('x'.repeat(300));
    expect(w.events.stop).not.toHaveBeenCalled();
  });

  it('sends the mouse once per frame of the screen and never in the wrong order', () => {
    const w = setup();
    w.hello();
    for (const x of [0.1, 0.2, 0.3]) w.host.pointer(move(x));
    expect(w.got).toEqual([]);
    vi.advanceTimersByTime(20);
    w.host.pointer(move(0.4));
    w.host.pointer(move(0.5, 'down'));
    vi.advanceTimersByTime(20);
    expect(w.got.map((m) => [m.kind, m.x])).toEqual([['move', 0.3], ['move', 0.4], ['down', 0.5]]);
  });
});
