// Decides when the island opens and closes.

/** Long enough to pass by, short enough to feel immediate. */
const REST_MS = 150;
/** Above a maximized window people aim for its tabs and title bar more often than for the island. */
const REST_QUIET_MS = 400;
const LEAVE_MS = 300;

interface Options {
  /** Opens when the pointer rests there. */
  hover: () => boolean;
  quiet: () => boolean;
  /** Something else is on show that must not disappear below the panel. */
  blocked: () => boolean;
  /** The user is typing, so the panel has to stay. */
  held: () => boolean;
}

export class Opener {
  open = $state(false);
  /** The pointer is on the island. */
  over = $state(false);
  /** The closed island grows out of the panel for a moment after this. */
  closedAt = -Infinity;
  /** After Escape or a click on an announcement the pointer has to leave before the island opens again. */
  #armed = true;
  #timer: ReturnType<typeof setTimeout> | undefined;
  #options: Options;

  constructor(options: Options) {
    this.#options = options;
  }

  /** Where the pointer is, only called while no button is held. */
  pointer(over: boolean): void {
    if (over === this.over) return;
    this.over = over;
    if (!over) this.#armed = true;
    this.#plan();
  }

  show(): void {
    this.#set(true);
  }

  hide(): void {
    this.#armed = !this.over;
    this.#set(false);
  }

  /** Stays closed until the pointer has left and returned. */
  rest(): void {
    this.#armed = !this.over;
    this.#plan();
  }

  stop(): void {
    clearTimeout(this.#timer);
  }

  #set(open: boolean): void {
    if (this.open && !open) this.closedAt = performance.now();
    this.open = open;
    this.#plan();
  }

  #plan(): void {
    clearTimeout(this.#timer);
    const { hover, quiet } = this.#options;
    if (this.over === this.open || (this.over && !(this.#armed && hover()))) return;
    this.#timer = setTimeout(() => this.#act(), this.open ? LEAVE_MS : quiet() ? REST_QUIET_MS : REST_MS);
  }

  #act(): void {
    const { held, blocked } = this.#options;
    if (this.open ? held() : blocked()) this.#plan();
    else this.#set(!this.open);
  }
}
