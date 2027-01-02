<script lang="ts">
  // The view for another screen while a game runs.
  import Button from '$lib/components/Button.svelte';
  import Field from '$lib/components/Field.svelte';
  import Select from '$lib/components/Select.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import { call, on } from '$lib/ipc';
  import { app, enabled, patch } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import { monitorOptions } from '$lib/tools/screens';
  import { BESIDE_TILES, type BesideState, type BesideTile, type ModuleId, type Settings } from '$lib/types';
  import Pill from '../../parts/Pill.svelte';
  import Section from '../../parts/Section.svelte';

  const t = translator({
    title: ['Zweiter Bildschirm', 'Second screen'],
    lead: [
      'Füllt ein Spiel einen Bildschirm, zeigt ein anderer Uhr, Musik, Mixer, Nachrichten und Spielzeit in groß. Ein Klick darauf nimmt dem Spiel nicht den Fokus, und Fenster wie Discord liegen davor.',
      'While a game fills one screen, another one shows clock, music, mixer, messages and playtime in large. A click on it does not take the focus from the game, and windows such as Discord lie in front of it.',
    ],
    auto: ['Beim Spielen von allein öffnen', 'Open by itself while you play'],
    autoHint: ['Zählt auch, wenn beim Spielen ein Video einen Bildschirm füllt.', 'Also counts when a video fills a screen while you play.'],
    autoOff: ['Das gilt erst, wenn Spiele erkannt werden.', 'This only counts once games are recognized.'],
    one: [
      'Gerade ist nur ein Bildschirm angeschlossen. Von allein öffnet sich die Ansicht erst mit einem zweiten. Ansehen kannst du sie trotzdem.',
      'Only one screen is connected. The view opens by itself only with a second one. You can still have a look.',
    ],
    monitor: ['Bildschirm', 'Screen'],
    monitorHint: ['Läuft das Spiel dort, nimmt die Ansicht einen freien.', 'If the game runs there, the view takes a free one.'],
    shows: ['Das ist zu sehen', 'What it shows'],
    clock: ['Uhr', 'Clock'], music: ['Musik', 'Music'], mixer: ['Mixer', 'Mixer'], messages: ['Nachrichten', 'Messages'], playtime: ['Spielzeit', 'Playtime'],
    missing: ['In den Einstellungen ausgeschaltet und darum nicht zu sehen: {names}.', 'Switched off in the settings and therefore not shown: {names}.'],
    look: ['Ansehen', 'Have a look'], close: ['Schließen', 'Close'],
    waits: ['Gerade füllt ein Programm den Bildschirm. Die Ansicht öffnet sich, sobald einer frei ist.', 'A program fills the screen right now. The view opens as soon as one is free.'],
  });
  const MODULES: Partial<Record<BesideTile, ModuleId>> = { music: 'media', mixer: 'mixer', messages: 'messages', playtime: 'games' };

  const s = $derived(app.settings.games.beside);
  const monitors = $derived(app.env.monitors);
  const isAlone = $derived(monitors.length < 2);
  /** With two screens there is nothing to choose: it is the one without the game. */
  const hasChoice = $derived(monitors.length > 2 || (!isAlone && !monitors.some((m) => m.index === s.monitor)));
  const missing = $derived(s.tiles.filter((tile) => MODULES[tile] && !enabled(MODULES[tile])));

  let view = $state.raw<BesideState>({ monitor: null, byHand: false });
  const isOpen = $derived(view.monitor !== null);
  const isWanted = $derived(isOpen || view.byHand);
  $effect(() => {
    let heard = false;
    const off = on('beside', (now) => {
      heard = true;
      view = now;
    });
    call('beside_state').then((now) => heard || (view = now), () => {});
    return off;
  });

  const set = (beside: Partial<Settings['games']['beside']>) => patch({ games: { beside } });
  /** In a fixed order, so the settings do not depend on the order of the clicks. */
  const toggle = (tile: BesideTile) => set({ tiles: BESIDE_TILES.filter((other) => s.tiles.includes(other) !== (other === tile)) });
  const isLast = (tile: BesideTile): boolean => s.tiles.length === 1 && s.tiles[0] === tile;
</script>

{#snippet button()}<Button size="sm" onclick={() => attempt(() => call('beside_show', { on: !isWanted }))}>{t(isWanted ? 'close' : 'look')}</Button>{/snippet}

<Section title={t('title')} hint={t('lead')} id="second-screen" aside={button}>
  <div>
    {#if isAlone}<p class="note">{t('one')}</p>{/if}
    <p class="note" role="status">{#if view.byHand && !isOpen}{t('waits')}{/if}</p>
    <Field label={t('auto')} hint={t(enabled('games') ? 'autoHint' : 'autoOff')}><Toggle checked={s.auto} label={t('auto')} onchange={(auto) => set({ auto })} /></Field>
    {#if hasChoice}
      <Field label={t('monitor')} hint={t('monitorHint')} stacked={s.monitor >= monitors.length}><Select label={t('monitor')} value={String(s.monitor)} options={monitorOptions(monitors, s.monitor)} onchange={(v) => set({ monitor: Number(v) })} /></Field>
    {/if}
    <Field label={t('shows')} hint={missing.length ? t('missing', { names: missing.map((tile) => t(tile)).join(', ') }) : ''}>
      <div class="tiles" role="group" aria-label={t('shows')}>
        {#each BESIDE_TILES as tile (tile)}<Pill pressed={s.tiles.includes(tile)} onclick={() => isLast(tile) || toggle(tile)}>{t(tile)}</Pill>{/each}
      </div>
    </Field>
  </div>
</Section>

<style>
  .note { margin-bottom: 6px; max-width: 64ch; color: var(--muted); text-wrap: pretty; }
  .note:empty { display: none; }
  .tiles { display: flex; flex-wrap: wrap; gap: 6px; }
</style>
