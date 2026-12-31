<script lang="ts">
  // Asks what to do when a board or a note cannot be saved and somebody leaves it or closes the window.
  // The harmless answer has the focus, because the question can appear in the middle of typing.
  import Button from '$lib/components/Button.svelte';
  import Modal from '$lib/components/Modal.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import { unsaved, type Draft } from '$lib/state/unsaved.svelte';
  import { finishWork } from './state/closing';
  import { hub, open } from './state/hub.svelte';

  const t = translator({
    title: ['Noch nicht gesichert', 'Not saved yet'],
    left: ['Diese Änderungen sind noch nicht auf deinem PC gespeichert. Solange das Fenster offen ist, versucht NobleDesktop es weiter.', 'These changes are not stored on your PC yet. NobleDesktop keeps trying while this window is open.'],
    closing: ['Diese Änderungen sind noch nicht auf deinem PC gespeichert. Wenn du das Fenster jetzt schließt, gehen sie verloren.', 'These changes are not stored on your PC yet. If you close the window now, they are lost.'],
    board: ['Pinnwand ohne Namen', 'Untitled board'], note: ['Notiz ohne Titel', 'Untitled note'],
    discard: ['Verwerfen', 'Discard'], wait: ['Weiter versuchen', 'Keep trying'],
    toBoard: ['Zurück zur Pinnwand', 'Back to the board'], toNote: ['Zurück zur Notiz', 'Back to the note'],
    close: ['Trotzdem schließen', 'Close anyway'], again: ['Noch einmal', 'Try again'], trying: ['Wird gesichert', 'Saving'], stay: ['Hier bleiben', 'Stay here'],
  });

  const drafts = $derived([...unsaved.values()]);
  const left = $derived(drafts.find((draft) => draft.place === 'left' && draft.problem));
  let trying = $state(false);

  $effect(() => {
    // Somebody wanted to close it, and nothing would be lost any more.
    if (hub.closing && !drafts.length) void close();
  });
  async function close(): Promise<void> {
    const { getCurrentWindow } = await import('@tauri-apps/api/window');
    await getCurrentWindow().destroy();
  }
  async function again(): Promise<void> {
    trying = true;
    // A failure can come so quickly that the click would seem to do nothing.
    await Promise.all([finishWork(), new Promise((done) => setTimeout(done, 600))]);
    trying = false;
  }
  function back({ kind, id }: Draft): void {
    if (kind === 'board') open('board', { tab: id });
    else open('notes', { tab: 'write', note: id });
  }
</script>

{#snippet list(shown: Draft[])}
  <ul>
    {#each shown as draft (draft)}<li><strong>{draft.title || t(draft.kind)}</strong>{#if draft.problem}<span>{draft.problem}</span>{/if}</li>{/each}
  </ul>
{/snippet}

{#if hub.closing && drafts.length}
  <Modal title={t('title')} onclose={() => (hub.closing = false)}>
    <p>{t('closing')}</p>
    {@render list(drafts)}
    {#snippet actions()}
      <Button variant="danger" onclick={() => void close()}>{t('close')}</Button>
      <Button disabled={trying} onclick={() => void again()}>{t(trying ? 'trying' : 'again')}</Button>
      <Button autofocus variant="primary" onclick={() => (hub.closing = false)}>{t('stay')}</Button>
    {/snippet}
  </Modal>
{:else if left}
  <Modal title={t('title')} onclose={() => (left.place = 'kept')}>
    <p>{t('left')}</p>
    {@render list([left])}
    {#snippet actions()}
      <Button variant="danger" onclick={() => left.discard()}>{t('discard')}</Button>
      <Button onclick={() => back(left)}>{t(left.kind === 'board' ? 'toBoard' : 'toNote')}</Button>
      <Button autofocus variant="primary" onclick={() => (left.place = 'kept')}>{t('wait')}</Button>
    {/snippet}
  </Modal>
{/if}

<style>
  p { color: var(--muted); text-wrap: pretty; }
  ul { display: grid; grid-template-columns: minmax(0, 1fr); gap: 8px; max-height: 30vh; margin: 14px 0 0; padding: 0; overflow-y: auto; list-style: none; }
  li { display: grid; grid-template-columns: minmax(0, 1fr); gap: 2px; padding: 10px 14px; border-radius: var(--r-small); background: var(--hover); }
  li strong { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  li span { overflow-wrap: anywhere; color: var(--bad); font-size: 13.5px; }
</style>
