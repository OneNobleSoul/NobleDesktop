import { attempt, toast } from '$lib/components/toast.svelte';
import { call, type Args } from '$lib/ipc';
import { app } from '$lib/state/app.svelte';
import { translator } from '$lib/state/i18n.svelte';

const t = translator({ demo: ['Dateien auswählen geht nur in der installierten App.', 'Choosing files only works in the installed app.'] });

/** Opens the file dialog. Resolves to null when nothing was chosen. */
export async function pickFile(kind: Args<'pick_file'>['kind']): Promise<string | null> {
  const path = (await attempt(() => call('pick_file', { kind }))) ?? null;
  if (!path && app.env.demo) toast(t('demo'));
  return path;
}

export const fileName = (path: string): string => path.split(/[\\/]/).filter(Boolean).pop() ?? path;
