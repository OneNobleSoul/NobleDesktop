// The desk's side of a widget from somebody else. Whatever its page says counts as hostile, and so does how much
// it says: too many or too large messages would stop the whole desk. The other side is noble-1.js.
import type { GuestStop } from '../../types';

/** Everything a widget is told, always complete. */
export interface GuestState {
  /** Variables of the theme, with the colours of the surface the widget lies on. */
  theme: Record<string, string>;
  scheme: 'dark' | 'light';
  language: 'de' | 'en';
  /** Only the options it has declared. */
  options: Record<string, string | number | boolean>;
  paused: boolean;
  /** Its place on the desk. */
  instance: string;
  /** Reach the widget only the first time and when a family changes. */
  fonts?: { family: string; data: ArrayBuffer }[];
}

/** `x` and `y` are fractions of the frame, outside of 0..1 only while the button is held. */
export interface GuestPointer { kind: 'down' | 'move' | 'up' | 'leave' | 'wheel'; x: number; y: number; dx: number; dy: number; buttons: number }

export interface GuestEvents {
  /** The first answer has arrived, so the frame can be shown. */
  ready: () => void;
  /** At most once a second, at most 16384 characters as JSON, the last value wins. */
  save: (value: unknown) => void;
  /** Uncaught error of the widget, at most 300 characters. */
  error: (text: string) => void;
  /** The widget was halted. Nothing arrives after this. */
  stop: (reason: GuestStop) => void;
}

const HELLO_MS = 15_000;
const PING_MS = 5_000;
const MAX_MISSED = 2;
const SECOND = 1_000;
/** Messages of a widget in a second. */
const MAX_MESSAGES = 100;
/** What unpacking them may take in a second. A single one can have hundreds of megabytes. */
const MAX_UNPACKING_MS = 200;
const MAX_DATA = 16_384;
const MAX_ERROR = 300;

/** Whether a message comes from a frame or from one that its page has put into itself to get around the limits. */
function isInside(source: MessageEventSource, frame: Window): boolean {
  let at = source as Window | null;
  while (at && at !== frame && at !== at.parent) at = at.parent;
  return at === frame;
}

/**
 * A page can put frames into itself and remove them after they have said something. Then nobody knows whose
 * message it was, so it counts for every widget. Only what is left of a halted one does not, until there is
 * a second without such messages.
 */
const lost = { areLeftovers: false, last: 0 };
function isLeftover(now: number): boolean {
  if (now - lost.last >= SECOND) lost.areLeftovers = false;
  lost.last = now;
  return lost.areLeftovers;
}

/**
 * Talks to the frame of one widget. Answers exactly one `hello` of that frame with a port, and uses only the
 * port afterwards. Halts the widget as `noStart` without a hello after 15 s, `silent` after two unanswered
 * pings 5 s apart, `left` after a second hello or page and `flood` above 100 messages in a second.
 */
export class GuestHost {
  #port: MessagePort | undefined;
  #ended = false;
  #pages = 0;
  #timer: ReturnType<typeof setTimeout>;

  #state: GuestState | undefined;
  /** What the widget knows, as JSON. */
  #told = '';
  #families = '';
  #store: { value: unknown } | undefined;

  #ping = 0;
  #missed = 0;
  #ready = false;

  #second = { start: 0, messages: 0, unpacking: 0 };

  #unsaved: { value: unknown } | undefined;
  #saveTimer: ReturnType<typeof setTimeout> | undefined;
  /** What is stored, as JSON. Two places that answer each other's saves would otherwise never stop. */
  #stored = '';

  #move: GuestPointer | undefined;
  #frame = 0;

  /** Starts listening. `source` is the window of the frame. */
  constructor(readonly source: () => Window | null, readonly events: GuestEvents) {
    window.addEventListener('message', this.#greet);
    window.addEventListener('messageerror', this.#greet);
    this.#timer = setTimeout(() => this.halt('noStart'), HELLO_MS);
  }

  /** Sends the state, or keeps it until the widget has said hello. */
  state(next: GuestState): void {
    this.#state = next;
    if (!this.#port) return;
    const { fonts = [], ...state } = next;
    const families = fonts.map((f) => f.family).join();
    const told = JSON.stringify(state);
    if (told === this.#told && families === this.#families) return;
    this.#send({ type: 'state', ...state, ...(families !== this.#families && { fonts }) });
    const isFirst = !this.#told;
    this.#told = told;
    this.#families = families;
    if (isFirst) this.#watch();
  }

  /** Sends what the widget has stored, before the first state and after another place has saved. */
  store(value: unknown): void {
    this.#store = { value };
    this.#stored = JSON.stringify(value);
    this.#send({ type: 'store', value });
  }

  /** Forwards the mouse, moves at most once per frame of the screen. */
  pointer(event: GuestPointer): void {
    if (event.kind === 'move') {
      this.#move = event;
      this.#frame ||= requestAnimationFrame(this.#sendMove);
      return;
    }
    // What happens there has to come after the way to it.
    this.#sendMove();
    this.#send({ type: 'pointer', ...event });
  }

  /** The frame has finished loading a page. A widget has only one. */
  loaded(): void {
    if (++this.#pages > 1) this.halt('left');
  }

  halt(reason: GuestStop): void {
    if (this.#ended) return;
    lost.areLeftovers = true;
    lost.last = performance.now();
    this.destroy();
    this.events.stop(reason);
  }

  /** Writes what is waiting, then closes the port and stops listening. */
  destroy(): void {
    if (this.#ended) return;
    this.#ended = true;
    window.removeEventListener('message', this.#greet);
    window.removeEventListener('messageerror', this.#greet);
    clearTimeout(this.#timer);
    clearTimeout(this.#saveTimer);
    cancelAnimationFrame(this.#frame);
    this.#port?.close();
    this.#write();
  }

  #send(message: { type: string; [field: string]: unknown }): void {
    if (!this.#ended) this.#port?.postMessage(message);
  }

  #sendMove = (): void => {
    cancelAnimationFrame(this.#frame);
    this.#frame = 0;
    if (this.#move) this.#send({ type: 'pointer', ...this.#move });
    this.#move = undefined;
  };

  #watch(): void {
    const ping = () => {
      if (this.#missed >= MAX_MISSED) return this.halt('silent');
      this.#missed++;
      this.#send({ type: 'ping', n: ++this.#ping });
      this.#timer = setTimeout(ping, PING_MS);
    };
    ping();
  }

  #isTooMany(now: number): boolean {
    if (now - this.#second.start >= SECOND) this.#second = { start: now, messages: 0, unpacking: 0 };
    return ++this.#second.messages > MAX_MESSAGES;
  }

  /** The content of a message, or nothing when the widget has to stop because of it. Counts before it looks. */
  #unpack(e: MessageEvent): Record<string, unknown> | undefined {
    const now = performance.now();
    if (this.#isTooMany(now)) return void this.halt('flood');
    // The browser unpacks it only now.
    const data: unknown = e.data;
    this.#second.unpacking += performance.now() - now;
    if (this.#second.unpacking > MAX_UNPACKING_MS) return void this.halt('flood');
    return typeof data === 'object' && data !== null ? (data as Record<string, unknown>) : undefined;
  }

  #greet = (e: MessageEvent): void => {
    const frame = this.source();
    if (!frame) return;
    if (!e.source) {
      const now = performance.now();
      if (isLeftover(now) || !this.#isTooMany(now)) return;
      this.halt('flood');
      // The next widget could be the one.
      lost.areLeftovers = false;
      return;
    }
    if (!isInside(e.source, frame)) return;
    const data = this.#unpack(e);
    if (e.source !== frame || data?.noble !== 1 || data.type !== 'hello') return;
    if (this.#port) return this.halt('left');
    clearTimeout(this.#timer);
    const { port1, port2 } = new MessageChannel();
    this.#port = port1;
    port1.onmessage = port1.onmessageerror = this.#receive;
    // The sandbox leaves the page no origin to name here.
    frame.postMessage({ noble: 1 }, '*', [port2]);
    if (this.#store) this.#send({ type: 'store', ...this.#store });
    if (this.#state) this.state(this.#state);
  };

  #receive = (e: MessageEvent): void => {
    if (this.#ended) return;
    const data = this.#unpack(e);
    if (!data) return;
    if (data.type === 'pong' && data.n === this.#ping) {
      this.#missed = 0;
      if (!this.#ready) this.events.ready();
      this.#ready = true;
    } else if (data.type === 'error' && typeof data.text === 'string') {
      this.events.error(data.text.slice(0, MAX_ERROR));
    } else if (data.type === 'save') this.#save(data.json);
  };

  /** Our script never sends anything else than JSON of the right size. */
  #save(json: unknown): void {
    if (typeof json !== 'string' || json.length > MAX_DATA) return console.warn('a widget wants to store too much');
    if (json === this.#stored) return;
    let value: unknown;
    try {
      value = JSON.parse(json);
    } catch {
      return console.warn('a widget wants to store something that is not JSON');
    }
    this.#stored = json;
    this.#unsaved = { value };
    if (this.#saveTimer === undefined) this.#write();
  }

  #write = (): void => {
    this.#saveTimer = undefined;
    const unsaved = this.#unsaved;
    if (!unsaved) return;
    this.#unsaved = undefined;
    if (!this.#ended) this.#saveTimer = setTimeout(this.#write, SECOND);
    this.events.save(unsaved.value);
  };
}
