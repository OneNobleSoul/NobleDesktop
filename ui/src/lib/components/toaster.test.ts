import { createRawSnippet, flushSync, mount, unmount } from 'svelte';
import { expect, it } from 'vitest';
import Modal from './Modal.svelte';
import { dismiss, toast, toasts } from './toast.svelte';
import Toaster from './Toaster.svelte';

HTMLDialogElement.prototype.showModal ??= () => {};
HTMLDialogElement.prototype.close ??= () => {};
// Every transition is over at once.
Element.prototype.animate ??= () => {
  const animation = { cancel: () => {}, onfinish: () => {}, currentTime: 0 } as unknown as Animation;
  queueMicrotask(() => animation.onfinish?.(new Event('finish') as AnimationPlaybackEvent));
  return animation;
};

const children = createRawSnippet(() => ({ render: () => '<p>Text</p>' }));
const dialog = (title: string) => mount(Modal, { target: document.body, props: { title, onclose: () => {}, children } });
/** Where the messages are: the titles of the dialogs, or `page`. */
const shown = async () => {
  flushSync();
  await new Promise((done) => setTimeout(done));
  return [...document.querySelectorAll('.toast')].map((el) => el.closest('dialog')?.getAttribute('aria-label') ?? 'page');
};

it('shows a message once, in front of everything that is open', async () => {
  // A dialog that is open from the start comes before the messages of the page.
  const first = dialog('Editor');
  const page = mount(Toaster, { target: document.body });
  toast('Gespeichert');
  expect(await shown()).toEqual(['Editor']);
  const second = dialog('Programm wählen');
  expect(await shown()).toEqual(['Programm wählen']);
  await unmount(second);
  expect(await shown()).toEqual(['Editor']);
  await unmount(first);
  expect(await shown()).toEqual(['page']);
  toasts.forEach(({ id }) => dismiss(id));
  await unmount(page);
});
