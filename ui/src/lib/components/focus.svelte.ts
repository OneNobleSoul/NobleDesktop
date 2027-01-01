import type { Attachment } from 'svelte/attachments';

const isFree = () => document.activeElement === document.body;

/** Remembers what has the focus. The result gives it back, unless something else has taken it meanwhile. */
function remember(): () => void {
  const opener = document.activeElement;
  return () => queueMicrotask(() => {
    if (!isFree()) return;
    // What was pressed can be gone after it has deleted its own row. Without a press it is the body.
    const target = opener?.isConnected && opener !== document.body ? opener : document.querySelector('h1[tabindex]');
    (target as HTMLElement | null)?.focus({ preventScroll: true });
  });
}

/** Gives the focus back to where it was before a panel or dialog opened. */
export function returnFocus(): void {
  const back = remember();
  $effect(() => back);
}

/** For a field that appears after a press of a button. `autofocus` only works while nothing has the focus. */
export const takeFocus: Attachment<HTMLElement> = (element) => {
  const back = remember();
  element.focus();
  return back;
};

/** A button that is disabled while it works loses the focus. This gives it back at the end. */
export function keepFocus(button: () => HTMLElement | undefined, disabled: () => boolean | null | undefined): void {
  let had = false;
  $effect.pre(() => {
    if (disabled()) had = document.activeElement === button();
  });
  $effect(() => {
    if (disabled() || !had) return;
    had = false;
    if (isFree()) button()?.focus({ preventScroll: true });
  });
}
