<script lang="ts">
  import Button from '$lib/components/Button.svelte';
  import Modal from '$lib/components/Modal.svelte';
  import TextField from '$lib/components/TextField.svelte';
  import { toast } from '$lib/components/toast.svelte';
  import { app, patch } from '$lib/state/app.svelte';
  import { local, translator } from '$lib/state/i18n.svelte';
  import type { Look } from '$lib/types';
  import MiniDesk from '../../mini/MiniDesk.svelte';
  import { saveLook } from './actions';
  import { newLookId } from './compose';
  import { library, loadLooks } from './library.svelte';

  interface Props {
    /** Look to rename. Without it the current desktop becomes a new look. */
    look?: Look;
    onsaved?: (id: string) => void;
    onclose: () => void;
  }
  let { look, onsaved, onclose }: Props = $props();

  const t = translator({
    title: ['Als Look sichern', 'Save as look'],
    rename: ['Look umbenennen', 'Rename look'],
    name: ['Name', 'Name'],
    namePlaceholder: ['Zum Beispiel: Abends am Schreibtisch', 'For example: evening at the desk'],
    text: ['Beschreibung', 'Description'],
    textPlaceholder: ['Freiwillig, ein Satz reicht', 'Optional, one sentence is enough'],
    cancel: ['Abbrechen', 'Cancel'],
    save: ['Sichern', 'Save'],
    saved: ['{name} liegt in deiner Galerie', '{name} is in your gallery'],
  });

  // The dialog edits a copy, the look itself changes on save.
  // svelte-ignore state_referenced_locally
  let name = $state(look ? local(look.name) : '');
  // svelte-ignore state_referenced_locally
  let description = $state(look ? local(look.description) : '');
  let busy = $state(false);
  const appearance = $derived(look?.appearance ?? app.settings.appearance);

  async function save(e: SubmitEvent): Promise<void> {
    e.preventDefault();
    const title = name.trim();
    if (!title || busy) return;
    busy = true;
    if (library.state !== 'ready') await loadLooks();
    const saved = await saveLook({
      format: 1, author: '', tags: [appearance.palette.scheme], builtin: false, ...look,
      id: look?.id ?? newLookId(title, library.looks.map((l) => l.id)), name: title, description: description.trim(), appearance: $state.snapshot(appearance),
    });
    busy = false;
    if (!saved) return;
    // What was just saved is what the desktop wears.
    if (!look) patch({ activeLook: saved.id });
    toast(t('saved', { name: title }));
    onsaved?.(saved.id);
    onclose();
  }
</script>

<Modal title={t(look ? 'rename' : 'title')} {onclose}>
  <form onsubmit={save}>
    <div class="screen"><MiniDesk {appearance} /></div>
    <label><span>{t('name')}</span><TextField bind:value={name} label={t('name')} placeholder={t('namePlaceholder')} maxlength={60} /></label>
    <label><span>{t('text')}</span><TextField bind:value={description} label={t('text')} placeholder={t('textPlaceholder')} maxlength={160} /></label>
    <footer>
      <Button variant="ghost" onclick={onclose}>{t('cancel')}</Button>
      <Button variant="primary" type="submit" disabled={!name.trim() || busy}>{t('save')}</Button>
    </footer>
  </form>
</Modal>

<style>
  form, label { display: grid; gap: 6px; }
  form { gap: 16px; }
  .screen { border-radius: 12px; overflow: hidden; }
  label span { font-size: 13px; color: var(--muted); }
  label :global(.field) { font-size: 15px; }
  footer { display: flex; justify-content: flex-end; gap: 8px; }
</style>
