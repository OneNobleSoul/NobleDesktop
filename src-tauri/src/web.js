// Runs in every page of the web window before the page itself. Shows a button over pictures that
// puts them on the mood board. Pages must not break because of it: no globals, nothing in their
// markup except one element with a closed shadow root.
((texts) => {
  const MIN_SIDE = 120;
  const MAX_BYTES = 40 * 1024 * 1024;
  const READABLE = { 'image/png': 'png', 'image/jpeg': 'jpg', 'image/webp': 'webp', 'image/gif': 'gif', 'image/bmp': 'bmp' };
  // Many servers send AVIF when they may, and the board cannot read that.
  const ACCEPT = 'image/webp,image/png,image/jpeg,image/gif;q=0.9,image/*;q=0.5';

  const css = `
    :host { all: initial; position: fixed; inset: 0; z-index: 2147483647; pointer-events: none; }
    button, p {
      box-sizing: border-box; margin: 0; border: 1px solid rgb(255 255 255 / 0.22); background: rgb(17 19 28 / 0.94); color: #fff;
      font: 600 13px/1.3 "Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif; box-shadow: 0 4px 18px rgb(0 0 0 / 0.35);
    }
    button {
      position: absolute; display: flex; align-items: center; gap: 7px; height: 34px; padding: 0 13px 0 10px; border-radius: 17px;
      white-space: nowrap; cursor: pointer; pointer-events: auto; transition: background-color 120ms, opacity 120ms;
    }
    button:hover { background: rgb(48 53 74 / 0.97); }
    button:active { background: rgb(66 72 98 / 0.97); }
    button:focus-visible { outline: 2px solid #fff; outline-offset: 2px; }
    button[aria-disabled=true] { opacity: 0.75; cursor: progress; }
    [hidden] { display: none; }
    svg { width: 16px; height: 16px; fill: none; stroke: currentColor; stroke-width: 1.6; stroke-linecap: round; stroke-linejoin: round; }
    p {
      position: absolute; left: 50%; bottom: 28px; translate: -50% 0; max-width: min(440px, calc(100% - 32px)); padding: 11px 17px;
      border-radius: 14px; font-weight: 500; font-size: 14px; text-align: center; text-wrap: balance;
    }
    p.bad { background: rgb(92 24 32 / 0.97); }
    @media (prefers-reduced-motion: no-preference) { p { animation: rise 180ms ease-out; } }
    @keyframes rise { from { opacity: 0; translate: -50% 10px; } }
  `;

  /** Made when it is needed for the first time, most pages never show it. */
  let parts;
  function build() {
    const host = document.createElement('div');
    const root = host.attachShadow({ mode: 'closed' });
    // A style element would be refused by pages with a strict policy.
    const sheet = new CSSStyleSheet();
    sheet.replaceSync(css);
    root.adoptedStyleSheets = [sheet];

    const button = document.createElement('button');
    button.type = 'button';
    button.hidden = true;
    const icon = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
    icon.setAttribute('viewBox', '0 0 16 16');
    icon.setAttribute('aria-hidden', 'true');
    const line = document.createElementNS('http://www.w3.org/2000/svg', 'path');
    line.setAttribute('d', 'M5.5 2h5M6.3 2v4.2L4 9h8L9.7 6.2V2M8 9v5');
    icon.append(line);
    const label = document.createElement('span');
    label.textContent = texts.add;
    button.append(icon, label);
    for (const type of ['pointerdown', 'mousedown', 'pointerup', 'mouseup', 'click', 'dblclick']) {
      button.addEventListener(type, (event) => {
        event.stopPropagation();
        event.preventDefault();
        if (type === 'click' && event.isTrusted) void send();
      });
    }

    const message = document.createElement('p');
    message.hidden = true;
    message.setAttribute('role', 'status');
    root.append(button, message);
    return { host, button, label, message };
  }

  /** Keeps the element where it is visible: inside an open dialog or the part that fills the screen. */
  function attach(near) {
    parts ??= build();
    const place = near?.closest?.('dialog[open]') ?? document.fullscreenElement ?? document.documentElement;
    if (parts.host.parentNode !== place) place.append(parts.host);
    return parts;
  }

  let timer;
  function tell(text, bad = false) {
    const { message } = attach(picture);
    clearTimeout(timer);
    message.hidden = true;
    message.textContent = text;
    message.className = bad ? 'bad' : '';
    // Hidden for a moment, so that the same text is read out and moves in again.
    requestAnimationFrame(() => (message.hidden = false));
    timer = setTimeout(() => (message.hidden = true), 2500 + text.length * 45);
  }

  // Finding the picture ---------------------------------------------------------

  let picture;

  /** The picture below the pointer. Pages often put links or shades on top of it. */
  function pictureAt(event) {
    const target = event.composedPath()[0];
    const root = target?.getRootNode?.();
    const stack = root?.elementsFromPoint?.(event.clientX, event.clientY) ?? [];
    return stack.slice(0, 12).find((element) => {
      if (element.localName !== 'img') return false;
      const box = element.getBoundingClientRect();
      return box.width >= MIN_SIDE && box.height >= MIN_SIDE;
    });
  }

  function hide() {
    if (parts) parts.button.hidden = true;
    picture = undefined;
  }

  function look(event) {
    if (event.pointerType === 'touch') return;
    if (parts && event.composedPath()[0] === parts.host) return;
    const found = pictureAt(event);
    if (!found) return hide();
    picture = found;
    const { button } = attach(found);
    const box = found.getBoundingClientRect();
    button.style.left = `${Math.max(box.left, 0) + 10}px`;
    button.style.top = `${Math.max(box.top, 0) + 10}px`;
    button.hidden = false;
  }

  addEventListener('pointerover', look, { capture: true, passive: true });
  addEventListener('scroll', hide, { capture: true, passive: true });
  document.addEventListener('pointerleave', hide, { passive: true });

  // Fetching it -----------------------------------------------------------------

  /** Addresses of a srcset, largest first. They may contain commas themselves. */
  function sizes(srcset) {
    return [...(srcset ?? '').matchAll(/[\s,]*(\S*[^\s,])(?:\s+([^,]*))?(?:,|$)/g)]
      .map(([, url, size]) => ({ url: absolute(url), size: parseFloat(size) || 1 }))
      .filter(({ url }) => url)
      .sort((a, b) => b.size - a.size)
      .map(({ url }) => url);
  }

  function absolute(url) {
    try {
      return url ? new URL(url, document.baseURI).href : '';
    } catch {
      return '';
    }
  }

  /** Where to get the picture from, best address first. */
  function addresses(img) {
    const shown = img.currentSrc || absolute(img.src);
    const sources = img.parentElement?.localName === 'picture' ? [...img.parentElement.querySelectorAll('source')] : [];
    const sets = [...sources, img].map((element) => sizes(element.srcset));
    // The browser has picked one of the sources, the others may show something else.
    const picked = sets.find((set) => set.includes(shown)) ?? [];
    // A picture that is still waiting for its turn shows a tiny placeholder.
    const later = [...sizes(img.dataset.srcset), ...['src', 'original', 'lazySrc'].map((name) => absolute(img.dataset[name]))];
    const waiting = !shown || img.naturalWidth < 40;
    const all = waiting ? [...later, ...picked, shown] : [picked[0], shown, ...later];
    return [...new Set(all)].filter((url) => /^(https?|data|blob):/.test(url)).slice(0, 4);
  }

  async function load(url) {
    try {
      const answer = await fetch(url, { headers: { Accept: ACCEPT } });
      if (answer.ok && !(Number(answer.headers.get('Content-Length')) > MAX_BYTES)) {
        const blob = await answer.blob();
        if (blob.type in READABLE) return blob;
        if (blob.type.startsWith('image/')) return await paint(await createImageBitmap(blob));
      }
    } catch {
      // Refused by the site. Some allow it as a picture all the same.
    }
    try {
      const img = new Image();
      img.crossOrigin = 'anonymous';
      img.src = url;
      await img.decode();
      return await paint(img);
    } catch {
      return null;
    }
  }

  /** The same picture in a format the board can read. */
  function paint(image) {
    const canvas = document.createElement('canvas');
    canvas.width = image.naturalWidth ?? image.width;
    canvas.height = image.naturalHeight ?? image.height;
    canvas.getContext('2d').drawImage(image, 0, 0);
    return new Promise((done) => canvas.toBlob(done, 'image/webp', 0.95));
  }

  let answered;
  async function send() {
    const img = picture;
    const { button, label } = parts;
    if (!img || button.getAttribute('aria-disabled') === 'true') return;
    button.setAttribute('aria-disabled', 'true');
    label.textContent = texts.busy;
    try {
      let blob = null;
      for (const url of addresses(img)) if ((blob = await load(url))) break;
      if (!blob) return tell(texts.refused);
      if (blob.size > MAX_BYTES) return tell(texts.large, true);
      const link = document.createElement('a');
      link.href = URL.createObjectURL(blob);
      link.download = `picture.${READABLE[blob.type] ?? 'webp'}`;
      const answer = new Promise((done) => (answered = done));
      link.click();
      setTimeout(() => URL.revokeObjectURL(link.href), 60_000);
      // Pages can forbid downloads altogether, then nobody ever answers.
      const heard = await Promise.race([answer, new Promise((done) => setTimeout(() => done(false), 12_000))]);
      if (!heard) tell(texts.refused);
    } finally {
      button.removeAttribute('aria-disabled');
      label.textContent = texts.add;
    }
  }

  // The app says what became of a download. A page can imitate this, but only fool itself.
  document.addEventListener('nobledesktop', (event) => {
    answered?.(true);
    const { text, bad } = event.detail ?? {};
    if (typeof text === 'string') tell(text, !!bad);
  });
})(TEXTS);
