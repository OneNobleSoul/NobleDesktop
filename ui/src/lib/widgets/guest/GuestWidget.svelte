<script lang="ts">
  // An own widget. Its code runs only on the desk, everywhere else there is a picture of it.
  import Puzzle from '@lucide/svelte/icons/puzzle';
  import RotateCw from '@lucide/svelte/icons/rotate-cw';
  import { isTauri } from '../../ipc';
  import { translator } from '../../state/i18n.svelte';
  import type { GuestStop } from '../../types';
  import { isPreview } from '../context';
  import { guestDef, guests } from '../guests.svelte';
  import type { WidgetProps } from '../registry';
  import GuestCard from './GuestCard.svelte';
  import GuestFrame from './GuestFrame.svelte';

  let { widget }: WidgetProps = $props();

  const t = translator({
    old: ['Eigene Widgets brauchen WebView2 152 oder neuer. Windows aktualisiert es normalerweise von selbst.', 'Custom widgets need WebView2 152 or newer. Windows usually updates it by itself.'],
    silent: ['Dieses Widget reagiert nicht mehr und wurde angehalten.', 'This widget stopped responding and was halted.'],
    flood: ['Dieses Widget wollte zu viel auf einmal und wurde angehalten.', 'This widget asked for too much at once and was halted.'],
    left: ['Dieses Widget hat seine Seite verlassen und wurde angehalten.', 'This widget left its page and was halted.'],
    noStart: ['Dieses Widget ist nicht gestartet.', 'This widget did not start.'],
    unreadable: ['Was dieses Widget gespeichert hat, ist gerade nicht lesbar.', 'What this widget has stored cannot be read right now.'],
    retry: ['Neu laden', 'Reload'],
  } satisfies Record<GuestStop | 'old' | 'unreadable' | 'retry', [string, string]>);

  const isDrawn = isPreview() || !isTauri;
  const guest = $derived(guestDef(widget.kind)?.guest);
  /** Grows with every try of the user. */
  let tries = $state(0);
  /** One run of the page. A new file starts another one. */
  const run = $derived(guest && `${guest.slot} ${guest.revision} ${tries}`);
  let halted = $state.raw<{ run: string; reason: GuestStop | 'unreadable' }>();
</script>

{#snippet note(text: string, retry = false)}
  <div class="note" title={text}>
    <p>{text}</p>
    {#if retry}
      <button type="button" aria-label={t('retry')} onclick={() => tries++}><RotateCw /><span>{t('retry')}</span></button>
    {:else}
      <Puzzle />
    {/if}
  </div>
{/snippet}

{#if guest && run}
  {#if isDrawn}
    <GuestCard {guest} />
  {:else if !guests.supported}
    {@render note(t('old'))}
  {:else if halted?.run === run}
    {@render note(t(halted.reason), true)}
  {:else}
    {#key run}<GuestFrame {guest} {widget} onstop={(reason) => (halted = { run, reason })} />{/key}
  {/if}
{/if}

<style>
  .note { display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 10px; height: 100%; padding: var(--pad); text-align: center; color: var(--muted); }
  p { min-height: 0; max-width: 30ch; overflow: hidden; line-height: 1.35; text-wrap: balance; }
  button { flex: none; display: flex; align-items: center; gap: 6px; border: 0; border-radius: 9px; padding: 6px 13px; background: var(--accent); color: var(--on-accent); font-weight: 650; font-size: 13px; }
  button:hover { filter: brightness(1.08); }
  button:active { transform: scale(0.97); }
  .note :global(svg) { display: none; width: 18px; height: 18px; }
  @container (max-width: 200px) or (max-height: 170px) {
    .note { gap: 7px; font-size: 12px; }
    p { line-height: 1.25; text-wrap: wrap; }
    p:not(:has(+ button)) { font-size: 11px; }
    button { padding-block: 4px; font-size: 12px; }
  }
  /* Low: both side by side. */
  @container (max-height: 105px) and (min-width: 180px) {
    .note { flex-direction: row; gap: 12px; padding-block: 0; }
    p { max-width: 46ch; text-align: left; }
    button span { display: none; }
    .note button :global(svg) { display: block; }
  }
  @container (max-height: 75px) and (max-width: 300px) {
    p:not(:has(+ button)) { display: none; }
    .note > :global(svg) { display: block; }
  }
  /* Too small for words. The title still has them. */
  @container (max-width: 115px) or ((max-height: 105px) and (max-width: 179px)) {
    p, span { display: none; }
    .note :global(svg) { display: block; }
    .note { padding: 0; }
  }
</style>
