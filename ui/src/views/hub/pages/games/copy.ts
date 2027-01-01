import { attempt, toast } from '$lib/components/toast.svelte';
import { translator } from '$lib/state/i18n.svelte';

const t = translator({ copied: ['Kopiert: {text}', 'Copied: {text}'] });

export const copyText = (text: string): Promise<void> =>
  attempt(async () => {
    await navigator.clipboard.writeText(text);
    toast(t('copied', { text }));
  });
