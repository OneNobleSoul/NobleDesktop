import { createRawSnippet, flushSync, mount, unmount, type Component } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import Button from './Button.svelte';
import IconButton from './IconButton.svelte';
import Modal from './Modal.svelte';
import Toggle from './Toggle.svelte';

HTMLDialogElement.prototype.showModal ??= function (this: HTMLDialogElement) {
  this.open = true;
};
HTMLDialogElement.prototype.close ??= () => {};

const children = createRawSnippet(() => ({ render: () => '<input>' }));
const settle = async () => {
  flushSync();
  await new Promise((done) => setTimeout(done));
};
const page = (html: string) => (document.body.innerHTML = html);
const el = (selector: string) => document.querySelector<HTMLElement>(selector)!;

afterEach(() => page(''));

it('goes back to the button that opened a dialog, or to the heading without it', async () => {
  for (const [opener, isThere, back] of [['#opener', true, '#opener'], ['#opener', false, 'h1'], ['body', true, 'h1']] as const) {
    page('<button id="first"></button><h1 tabindex="-1"></h1><button id="opener"></button>');
    el(opener).focus();
    const dialog = mount(Modal, { target: document.body, props: { title: 'Editor', onclose: () => {}, children } });
    flushSync();
    el('input').focus();
    if (!isThere) el('#opener').remove();
    await unmount(dialog);
    await settle();
    expect(document.activeElement).toBe(el(back));
  }
});

it('closes a dialog after a press beside it, not when a marked text ends there', async () => {
  const onclose = vi.fn();
  const dialog = mount(Modal, { target: document.body, props: { title: 'Report', onclose, children } });
  flushSync();
  const pressAndRelease = (from: HTMLElement) => {
    from.dispatchEvent(new MouseEvent('pointerdown', { bubbles: true }));
    // The browser sends the click to what both places have in common.
    el('dialog').dispatchEvent(new MouseEvent('click', { bubbles: true }));
  };
  pressAndRelease(el('input'));
  expect(onclose).not.toHaveBeenCalled();
  pressAndRelease(el('dialog'));
  expect(onclose).toHaveBeenCalledOnce();
  await unmount(dialog);
});

const parts: [string, Component<never>, object][] = [
  ['Button', Button as never, { children }],
  ['IconButton', IconButton as never, { label: 'Again', children }],
  ['Toggle', Toggle as never, { label: 'On', checked: true, onchange: () => {} }],
];
it.each(parts)('comes back to a %s that was disabled while it worked', async (_, part, fixed) => {
  page('<input id="other">');
  const props = $state({ ...fixed, disabled: false });
  const mounted = mount(part, { target: document.body, props: props as never });
  await settle();
  const work = async (meanwhile: () => void) => {
    el('button').focus();
    props.disabled = true;
    await settle();
    // What Chromium does with it. jsdom leaves the focus there.
    el('button').blur();
    meanwhile();
    props.disabled = false;
    await settle();
  };
  await work(() => {});
  expect(document.activeElement).toBe(el('button'));
  await work(() => el('#other').focus());
  expect(document.activeElement).toBe(el('#other'));
  await unmount(mounted);
});
