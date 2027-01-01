// The script every own widget loads as /noble-1.js. Version 1 never changes in a way that breaks a widget.
// Has to say hello, set theme, fonts and options, answer pings, turn forwarded mouse positions into events
// and store up to 16 KB.
globalThis.noble = Object.freeze({
  version: 1,
  /** The last state, undefined before the first one. */
  state: undefined,
  /** `on('state' | 'store', fn)` calls `fn` at once when there is a value already. */
  on(_event, _fn) {},
  /** Stores a value for all places of this widget. */
  save(_value) {},
});
