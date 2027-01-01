<script lang="ts">
  // Question before an own widget is installed: who says to have made it, what it sees, and what it replaces.
  import Button from '$lib/components/Button.svelte';
  import Modal from '$lib/components/Modal.svelte';
  import { attempt, toast } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { local, translator } from '$lib/state/i18n.svelte';
  import type { GuestOffer } from '$lib/types';

  interface Props { offer: GuestOffer; onclose: () => void }
  let { offer, onclose }: Props = $props();

  const t = translator({
    title: ['„{name}“ hinzufügen?', 'Add “{name}”?'],
    by: ['Von {author}, Version {version}. Der Name ist nicht geprüft.', 'By {author}, version {version}. The name is not verified.'], nobody: ['Version {version}, ohne Angabe des Autors.', 'Version {version}, no author given.'],
    sees: ['Das Widget sieht Farben, Schrift, Sprache und seine eigenen Einstellungen.', 'The widget sees colours, font, language and its own options.'],
    replaces: ['Ersetzt Version {version}. Einstellungen und gespeicherte Daten bekommt das neue Widget.', 'Replaces version {version}. The new widget gets its options and stored data.'],
    cancel: ['Abbrechen', 'Cancel'], add: ['Hinzufügen', 'Add'], replace: ['Ersetzen', 'Replace'], done: ['{name} ist da', '{name} is ready'],
  });
  const widget = $derived(offer.widget);

  async function install(): Promise<void> {
    const installed = await attempt(() => call('install_guest', { token: offer.token }));
    if (installed) toast(t('done', { name: local(installed.name) }));
    onclose();
  }
</script>

<Modal title={t('title', { name: local(widget.name) })} {onclose}>
  {#if offer.preview}<img src={offer.preview} alt="" />{/if}
  <p>{local(widget.description)}</p>
  <p>{t(widget.author ? 'by' : 'nobody', { author: widget.author, version: widget.version })}</p>
  <p>{t('sees')}</p>
  {#if offer.replaces}<p>{t('replaces', { version: offer.replaces.version })}</p>{/if}
  {#snippet actions()}
    <Button variant="ghost" onclick={onclose}>{t('cancel')}</Button>
    <Button variant="primary" onclick={() => void install()}>{t(offer.replaces ? 'replace' : 'add')}</Button>
  {/snippet}
</Modal>

<style>
  img { display: block; max-width: 100%; height: 160px; margin-bottom: 14px; border-radius: 12px; }
  p { color: var(--muted); text-wrap: pretty; }
  p + p { margin-top: 8px; }
</style>
