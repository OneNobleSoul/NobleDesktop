import { tick } from 'svelte';

/** After an entry of a list is deleted, the keyboard goes on with the one that takes its place, or with the heading of the page. */
export async function focusRow(list: HTMLElement | undefined, at: number): Promise<void> {
  await tick();
  const row = list?.isConnected ? list.children[Math.min(at, list.children.length - 1)] : undefined;
  const target = row ? [...row.querySelectorAll('button')].at(-1) : document.querySelector<HTMLElement>('h1[tabindex]');
  target?.focus({ preventScroll: true });
}

/** The same for a list whose entries only go once the app has answered. Call the result before an entry is deleted. */
export function focusNext(list: () => HTMLElement | undefined, ids: () => readonly string[]): (id: string) => void {
  let gone: { id: string; at: number } | undefined;
  $effect(() => {
    const left = ids();
    if (!gone || left.includes(gone.id)) return;
    if (document.activeElement === document.body) void focusRow(list(), gone.at);
    gone = undefined;
  });
  return (id) => { gone = { id, at: ids().indexOf(id) }; };
}
