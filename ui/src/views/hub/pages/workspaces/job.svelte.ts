import { translated } from '$lib/components/toast.svelte';

/** An error in the language of the user, or as it came. */
export function reason(e: unknown): string {
  const message = e instanceof Error ? e.message : String(e);
  return translated(message) ?? message;
}

/** What a dialog does when it is done, one at a time. Its error stays in the dialog until the next try. */
export class Job {
  isBusy = $state(false);
  problem = $state('');

  async run(work: () => Promise<unknown>, then: () => void): Promise<void> {
    if (this.isBusy) return;
    this.isBusy = true;
    this.problem = '';
    try {
      await work();
      then();
    } catch (e) {
      this.problem = reason(e);
    } finally {
      this.isBusy = false;
    }
  }
}
