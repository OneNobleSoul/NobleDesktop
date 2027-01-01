/** Gives the focus back to where it was before a panel opened, unless something else has taken it. */
export function returnFocus(): void {
  const opener = document.activeElement;
  $effect(() => () => {
    queueMicrotask(() => {
      if (document.activeElement === document.body && opener instanceof HTMLElement && opener.isConnected) opener.focus({ preventScroll: true });
    });
  });
}
