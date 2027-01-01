import { attempt } from '../components/toast.svelte';

/** Copies codes and remembers for a moment which one it was, so its button can say so. */
export class Copier {
  done = $state('');
  #timer: ReturnType<typeof setTimeout> | undefined;

  constructor() {
    $effect(() => () => clearTimeout(this.#timer));
  }
  copy(id: string, code: string): void {
    void attempt(async () => {
      await navigator.clipboard.writeText(code);
      this.done = id;
      clearTimeout(this.#timer);
      this.#timer = setTimeout(() => (this.done = ''), 1500);
    });
  }
}
