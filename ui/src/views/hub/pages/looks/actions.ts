import { attempt, toast } from '$lib/components/toast.svelte';
import { call } from '$lib/ipc';
import { flushSettings } from '$lib/state/app.svelte';
import { local, translator } from '$lib/state/i18n.svelte';
import type { AppearancePart, Look } from '$lib/types';
import { newLookId } from './compose';
import { library, loadLooks } from './library.svelte';

const t = translator({
  applied: ['{name} ist aktiv', '{name} is active'],
  undo: ['Rückgängig', 'Undo'],
  copy: ['{name} Kopie', '{name} copy'],
  exported: ['Gespeichert unter {path}', 'Saved to {path}'],
  show: ['Im Explorer zeigen', 'Show in Explorer'],
  imported: ['{name} ist jetzt in deiner Galerie', '{name} is now in your gallery'],
  deleted: ['{name} gelöscht', '{name} deleted'],
});

export async function applyLook(look: Look, keep: AppearancePart[]): Promise<void> {
  await flushSettings();
  const done = await attempt(() => call('apply_look', { id: look.id, keep }));
  if (!done) return;
  toast(t('applied', { name: local(look.name) }), { action: { label: t('undo'), run: () => void attempt(() => call('undo_look')) } });
}

export async function saveLook(look: Look): Promise<Look | undefined> {
  const saved = await attempt(() => call('save_look', { look }));
  if (saved) await loadLooks();
  return saved;
}

export function duplicateLook(look: Look): Promise<Look | undefined> {
  const name = t('copy', { name: local(look.name) });
  return saveLook({ ...look, id: newLookId(name, library.looks.map((l) => l.id)), name, builtin: false });
}

export async function exportLook(look: Look): Promise<void> {
  const path = await attempt(() => call('export_look', { id: look.id }));
  if (path) toast(t('exported', { path }), { action: { label: t('show'), run: () => void attempt(() => call('reveal_path', { path })) } });
}

export async function importLook(): Promise<Look | undefined> {
  const look = await attempt(() => call('import_look'));
  if (!look) return undefined;
  await loadLooks();
  toast(t('imported', { name: local(look.name) }));
  return look;
}

export async function deleteLook(look: Look): Promise<void> {
  if (!(await attempt(() => call('delete_look', { id: look.id }).then(() => true)))) return;
  await loadLooks();
  toast(t('deleted', { name: local(look.name) }), { action: { label: t('undo'), run: () => void saveLook(look) } });
}
