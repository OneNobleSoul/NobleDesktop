import { tick } from 'svelte';

/** After an entry of a list is deleted, the keyboard goes on with the one that takes its place, or with the heading of the page. */
export async function focusRow(list: HTMLElement | undefined, at: number): Promise<void> {
  await tick();
  const row = list?.isConnected ? list.children[Math.min(at, list.children.length - 1)] : undefined;
  const target = row ? [...row.querySelectorAll('button')].at(-1) : document.querySelector<HTMLElement>('h1[tabindex]');
  target?.focus({ preventScroll: true });
}
