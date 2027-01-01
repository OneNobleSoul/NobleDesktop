// Runs in the pages during discreet mode. Windows draws tooltips, suggestions and select lists in small
// windows of their own, and those cannot be left out of a capture. So tooltips become names for screen
// readers, and our own select lists open inside of the page. ENDING is the name of an event that only the
// app knows. It gives everything back. Remote pages learn nothing, they only miss their tooltips.
((on, own, ending) => {
  document.dispatchEvent(new Event(ending));
  if (!on) return;

  const MOVED = ['title', 'list'];
  const MARKED = MOVED.map((name) => `[${name}]`).join();
  const TEXT = 'input, textarea, [contenteditable]:not([contenteditable=false])';
  /** What an element had before, for the way back. */
  const kept = new WeakMap();

  const hasName = (el) =>
    ['aria-label', 'aria-labelledby', 'alt'].some((name) => el.getAttribute(name)) || !!el.labels?.length || el.textContent.trim() !== '';

  const take = (el) => {
    if (!MOVED.some((name) => el.hasAttribute(name))) return;
    const before = kept.get(el) ?? {};
    for (const name of MOVED) {
      before[name] = el.getAttribute(name) ?? before[name];
      el.removeAttribute(name);
    }
    const isOurs = before.label !== undefined && el.getAttribute('aria-label') === before.label;
    if (before.title && (isOurs || !hasName(el))) {
      before.label = before.title;
      el.setAttribute('aria-label', before.title);
    }
    kept.set(el, before);
  };

  const giveBack = (el) => {
    const before = kept.get(el);
    if (!before) return;
    if (before.label !== undefined && el.getAttribute('aria-label') === before.label) el.removeAttribute('aria-label');
    for (const name of MOVED) {
      if (before[name] != null && !el.hasAttribute(name)) el.setAttribute(name, before[name]);
    }
  };

  const takeAll = (root) => root.querySelectorAll(MARKED).forEach(take);
  const observer = new MutationObserver((changes) => {
    for (const { type, target, addedNodes } of changes) {
      if (type === 'attributes') take(target);
      for (const node of addedNodes) {
        if (!(node instanceof Element)) continue;
        take(node);
        takeAll(node);
      }
    }
  });
  takeAll(document);
  observer.observe(document, { subtree: true, childList: true, attributes: true, attributeFilter: MOVED });

  /** The menu of a text field is the only way to some of its actions. */
  const menu = (event) => {
    const [at] = event.composedPath();
    if (!(at instanceof Element && at.closest(TEXT))) event.preventDefault();
  };
  addEventListener('contextmenu', menu, true);

  let sheet;
  if (own) {
    document.documentElement.dataset.quiet = '';
    sheet = new CSSStyleSheet();
    sheet.replaceSync(`
      select, ::picker(select) { appearance: base-select !important; }
      select { align-items: center; gap: 8px; text-align: start; }
      select::picker-icon { font-size: 9px; opacity: 0.7; }
      ::picker(select) {
        margin-block: 4px; padding: 4px; max-height: 300px; border: 1px solid var(--line); border-radius: 12px;
        background: var(--surface); color: var(--text); box-shadow: 0 10px 30px rgb(0 0 0 / 0.35);
      }
      select option { padding: 7px 10px; border-radius: 8px; background: none; color: inherit; }
      select option:is(:hover, :focus-visible) { background: var(--hover); outline: none; }
    `);
    document.adoptedStyleSheets = [...document.adoptedStyleSheets, sheet];
  }

  document.addEventListener(ending, () => {
    observer.disconnect();
    removeEventListener('contextmenu', menu, true);
    document.querySelectorAll('*').forEach(giveBack);
    if (own) {
      delete document.documentElement.dataset.quiet;
      document.adoptedStyleSheets = document.adoptedStyleSheets.filter((other) => other !== sheet);
    }
  }, { once: true });
})(ON, OWN, ENDING);
