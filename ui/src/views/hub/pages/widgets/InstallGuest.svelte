<script lang="ts">
  // Question before an own widget is installed: who says to have made it, what it can see, and what it replaces.
  import Button from '$lib/components/Button.svelte';
  import Modal from '$lib/components/Modal.svelte';
  import { attempt, toast } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { app } from '$lib/state/app.svelte';
  import { local, translator } from '$lib/state/i18n.svelte';
  import type { GuestOffer } from '$lib/types';
  import { widgetDef, type WidgetDef } from '$lib/widgets/registry';

  interface Props { offer: GuestOffer; oncancel: () => void; onclose: () => void; onadd: (def: WidgetDef) => void }
  let { offer, oncancel, onclose, onadd }: Props = $props();

  const t = translator({
    title: ['„{name}“ hinzufügen?', 'Add “{name}”?'], replaceTitle: ['„{name}“ ersetzen?', 'Replace “{name}”?'],
    by: ['Von {author}, Version {version}. Der Name ist nicht geprüft.', 'By {author}, version {version}. The name is not verified.'],
    nobody: ['Version {version}, ohne Angabe des Autors.', 'Version {version}, no author given.'],
    sees: ['Das Widget sieht Farben, Schrift, Sprache und seine eigenen Einstellungen.', 'The widget sees colours, font, language and its own options.'],
    access: ['NobleDesktop gibt ihm keinen Zugang zum Internet, zu deinen Dateien und zur Zwischenablage.', 'NobleDesktop gives it no access to the internet, your files or the clipboard.'],
    replaces: ['Ersetzt Version {version}.', 'Replaces version {version}.'], replacesBy: ['Ersetzt Version {version} von {author}.', 'Replaces version {version} by {author}.'],
    inherits: ['Einstellungen und gespeicherte Daten bekommt das neue Widget.', 'The new widget gets its options and stored data.'],
    cancel: ['Abbrechen', 'Cancel'], add: ['Hinzufügen', 'Add'], replace: ['Ersetzen', 'Replace'],
    done: ['{name} ist da', '{name} is ready'], place: ['Auf den Desktop', 'Put on desktop'],
  });
  const widget = $derived(offer.widget);
  const old = $derived(offer.replaces);
  let isBusy = $state(false);

  function cancel(): void {
    // Too late once it is being installed.
    if (isBusy) return;
    oncancel();
    onclose();
  }
  async function install(): Promise<void> {
    isBusy = true;
    const installed = await attempt(() => call('install_guest', { token: offer.token }));
    onclose();
    if (!installed) return;
    const { kind } = installed;
    const isPlaced = app.settings.appearance.widgets.some((w) => w.kind === kind);
    const place = () => {
      const def = widgetDef(kind);
      if (def) onadd(def);
    };
    toast(t('done', { name: local(installed.name) }), isPlaced ? {} : { action: { label: t('place'), run: place } });
  }
</script>

<Modal title={t(old ? 'replaceTitle' : 'title', { name: local(widget.name) })} onclose={cancel}>
  {#if offer.preview}<img src={offer.preview} alt="" />{/if}
  {#if local(widget.description)}<p class="about">{local(widget.description)}</p>{/if}
  <p>{t(widget.author ? 'by' : 'nobody', { author: widget.author, version: widget.version })}</p>
  {#if old}<p>{t(old.author ? 'replacesBy' : 'replaces', old)} {t('inherits')}</p>{/if}
  <p>{t('sees')} {t('access')}</p>
  {#snippet actions()}
    <Button variant="ghost" disabled={isBusy} onclick={cancel}>{t('cancel')}</Button>
    <Button variant="primary" disabled={isBusy} onclick={() => void install()}>{t(old ? 'replace' : 'add')}</Button>
  {/snippet}
</Modal>

<style>
  img { display: block; width: 100%; height: 168px; margin-bottom: 16px; object-fit: contain; }
  /* Names and texts of others can be one long word. */
  p { color: var(--muted); text-wrap: pretty; overflow-wrap: anywhere; }
  p + p { margin-top: 10px; }
  .about { color: var(--text); }
</style>
