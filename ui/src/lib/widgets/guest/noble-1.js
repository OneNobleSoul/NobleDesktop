// The script every own widget loads as /noble-1.js, its only way to the desk. Guide: docs/wiki/Eigene-Widgets.md
// Version 1 never changes in a way that breaks a widget. The other side is host.ts.
(() => {
  'use strict';
  /** What a widget may store, in bytes of JSON. */
  const MAX_DATA = 16384;
  /** The desk halts a widget that sends too much. A save per mouse move or an error per picture must not do that. */
  const SAVE_REST_MS = 100;
  const ERROR_REST_MS = 1000;
  /** What a mouse can use. The page gets no real mouse, so `:hover` never applies and `data-hover` takes its place. */
  const USABLE = 'button, a, input, select, label, summary, [data-click]';

  const root = document.documentElement;
  const listeners = { state: [], store: [] };
  /** Last value of each kind. */
  const last = {};
  let port;
  /** Element under the held mouse button. It gets all events until the button is released. */
  let pressed = null;
  let hovered = null;

  /** Calls `run` at once, then at most every `ms` with the newest value. Nothing is lost before there is a port. */
  function spaced(ms, run) {
    let next;
    let resting = false;
    const step = () => {
      resting = false;
      if (!next) return;
      const [value] = next;
      next = undefined;
      resting = true;
      setTimeout(step, ms);
      run(value);
    };
    return { push: (value) => { next = [value]; if (port && !resting) step(); }, start: step };
  }
  const saves = spaced(SAVE_REST_MS, (json) => port.postMessage({ type: 'save', json }));
  const errors = spaced(ERROR_REST_MS, (text) => port.postMessage({ type: 'error', text }));
  const report = (text) => errors.push(String(text).slice(0, 300));

  /** A mistake in one function must not keep the others from running. It is reported like any other error. */
  function tell(listener, value) {
    try {
      listener(value);
    } catch (error) {
      reportError(error);
    }
  }
  function publish(type, value) {
    last[type] = value;
    for (const listener of listeners[type]) tell(listener, value);
  }

  // The frame is see-through only as long as its root has the colour scheme of the element around it, which is
  // always light. The body gets the real one, for fields. The bar of the page itself needs colours of its own.
  const SEE_THROUGH = ':root { color-scheme: only light !important } :where(:root) { scrollbar-color: rgb(var(--text-rgb) / 0.4) transparent } :where(*) { scrollbar-width: thin }';
  const scheme = document.createElement('style');
  scheme.textContent = SEE_THROUGH;
  root.append(scheme);

  function state({ fonts = [], ...next }) {
    for (const [name, value] of Object.entries(next.theme)) if (name.startsWith('--')) root.style.setProperty(name, value);
    scheme.textContent = `${SEE_THROUGH} body { color-scheme: ${next.scheme} }`;
    for (const { family, data } of fonts) document.fonts.add(new FontFace(family, data, { weight: '100 900' }));
    publish('state', next);
  }

  function hover(element) {
    if (element === hovered) return;
    hovered?.removeAttribute('data-hover');
    hovered = element;
    hovered?.setAttribute('data-hover', '');
  }

  const isHidden = (element) => /hidden|clip/.test(getComputedStyle(element).overflowY);
  const canScroll = (element) => (element === root ? !isHidden(root) && !isHidden(document.body) : /auto|scroll/.test(getComputedStyle(element).overflow));
  /** Scrolls the innermost element that still can. */
  function scroll(element, x, y) {
    for (let at = element; at; at = at.parentElement) {
      if (!canScroll(at)) continue;
      const before = [at.scrollLeft, at.scrollTop];
      at.scrollBy(x, y);
      if (at.scrollLeft !== before[0] || at.scrollTop !== before[1]) return;
    }
  }

  function pointer({ kind, x, y, dx, dy, buttons }) {
    const place = { clientX: x * innerWidth, clientY: y * innerHeight };
    const element = kind === 'leave' ? null : document.elementFromPoint(place.clientX, place.clientY);
    root.toggleAttribute('data-hover', kind !== 'leave');
    hover(element?.closest(USABLE) ?? null);
    const target = pressed ?? element ?? root;
    const init = { ...place, buttons, bubbles: true, cancelable: true, composed: true };
    if (kind === 'wheel') {
      if (target.dispatchEvent(new WheelEvent('wheel', { ...init, deltaX: dx, deltaY: dy }))) scroll(target, dx, dy);
      return;
    }
    const held = pressed;
    if (kind === 'down') pressed = element;
    else if (kind !== 'move') pressed = null;
    // Without a held button nobody waits for an end.
    if (kind === 'leave' && !held) return;
    target.dispatchEvent(new PointerEvent(kind === 'leave' ? 'pointercancel' : `pointer${kind}`, { ...init, pointerId: 1, pointerType: 'mouse', isPrimary: true }));
    if (kind !== 'up' || !held || !element) return;
    // As with a real mouse, the click goes to what both ends have in common.
    let both = held;
    while (both && !both.contains(element)) both = both.parentElement;
    if (both && !both.closest(':disabled')) both.dispatchEvent(new MouseEvent('click', { ...init, detail: 1 }));
  }

  const receive = {
    state,
    pointer,
    store: ({ value }) => publish('store', value),
    ping: ({ n }) => port.postMessage({ type: 'pong', n }),
  };
  addEventListener('message', function connect(event) {
    if (event.source !== parent || event.data?.noble !== 1 || !event.ports[0]) return;
    removeEventListener('message', connect);
    port = event.ports[0];
    port.onmessage = ({ data }) => receive[data.type]?.(data);
    saves.start();
    errors.start();
  });

  // Also catches files that are missing. Their events only reach those who listen on the way down.
  addEventListener('error', (event) => {
    const { message, filename, lineno, target } = event;
    if (message === undefined) return report(`${target.src || target.href || target.tagName} could not be loaded`);
    if (!filename) return report(`${message} For details load your scripts with type="module".`);
    report(`${message} (${filename.split('/').pop()}:${lineno})`);
  }, true);
  addEventListener('unhandledrejection', (event) => report(event.reason));
  addEventListener('securitypolicyviolation', (event) => report(`Not allowed in a widget: ${event.effectiveDirective} ${event.blockedURI}`));

  globalThis.noble = Object.freeze({
    version: 1,
    /** The last state, undefined before the first one. */
    get state() {
      return last.state;
    },
    /** `on('state' | 'store', fn)` calls `fn` at once when there is a value already. */
    on(type, fn) {
      if (!Object.hasOwn(listeners, type) || typeof fn !== 'function') throw new TypeError("noble.on needs 'state' or 'store' and a function");
      listeners[type].push(fn);
      if (type in last) tell(fn, last[type]);
    },
    /** Stores a value for all places of this widget. */
    save(value) {
      const json = JSON.stringify(value ?? null);
      if (json === undefined) throw new TypeError('noble.save needs something that fits into JSON');
      if (new TextEncoder().encode(json).length > MAX_DATA) throw new RangeError('noble.save: more than 16 KB');
      last.store = value;
      saves.push(json);
    },
  });
  parent.postMessage({ noble: 1, type: 'hello' }, '*');
})();
