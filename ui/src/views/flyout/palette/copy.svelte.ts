import { toast } from '$lib/components/toast.svelte';
import { translator } from '$lib/state/i18n.svelte';

const t = translator({ failed: ['Kopieren hat nicht geklappt. Markiere den Text und drücke Strg+C.', 'Copying did not work. Select the text and press Ctrl+C.'] });

/** Remembers for a moment which row was copied, so the row can show it. */
export class Copier {
  done = $state<string | null>(null);
  private timer: ReturnType<typeof setTimeout> | undefined;

  async copy(key: string, text: string): Promise<boolean> {
    try {
      await navigator.clipboard.writeText(text);
    } catch {
      toast(t('failed'), { tone: 'error' });
      return false;
    }
    this.done = key;
    clearTimeout(this.timer);
    this.timer = setTimeout(() => (this.done = null), 1400);
    return true;
  }
  destroy(): void {
    clearTimeout(this.timer);
  }
}
