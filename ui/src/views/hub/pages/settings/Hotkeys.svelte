<script lang="ts">
  import TriangleAlert from '@lucide/svelte/icons/triangle-alert';
  import X from '@lucide/svelte/icons/x';
  import Button from '$lib/components/Button.svelte';
  import Field from '$lib/components/Field.svelte';
  import IconButton from '$lib/components/IconButton.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import { call, on } from '$lib/ipc';
  import { app, enabled, patch } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import type { HotkeyAction } from '$lib/types';
  import Keys from '../../parts/Keys.svelte';
  import Section from '../../parts/Section.svelte';
  import { hotkeyFrom, hotkeyProblem } from './hotkeys';

  const t = translator({
    title: ['Überall erreichbar', 'Within reach everywhere'], hint: ['Diese Kürzel wirken in jedem Programm.', 'These hotkeys work in every program.'],
    palette: ['Schnellsuche', 'Quick search'], paletteHint: ['Programme starten, rechnen, Looks wechseln', 'Start programs, calculate, change looks'], paletteFiles: ['Programme und Dateien finden, rechnen, Looks wechseln', 'Find programs and files, calculate, change looks'],
    clipboard: ['Zwischenablage', 'Clipboard'], clipboardHint: ['Verlauf öffnen und einfügen', 'Open the history and paste'],
    shelf: ['Dateiablage', 'File shelf'], shelfHint: ['Ein- und ausblenden', 'Show and hide'],
    mixer: ['Lautstärkemixer', 'Volume mixer'], mixerHint: ['Lautstärke je Programm', 'Volume per program'],
    focus: ['Fokus', 'Focus'], focusHint: ['Timer starten und anhalten', 'Start and pause the timer'],
    nextLook: ['Nächster Look', 'Next look'], nextLookHint: ['Durch deine Looks blättern', 'Flip through your looks'],
    quick: ['Schnelleinstellungen', 'Quick settings'], quickHint: ['WLAN, Helligkeit, Ton und Ausschalten', 'Wi-Fi, brightness, sound and power'],
    board: ['Pinnwand', 'Board'], boardHint: ['Bilder sammeln und zeichnen', 'Collect pictures and draw'],
    discreet: ['Diskret', 'Discreet mode'], discreetHint: ['Nimmt NobleDesktop aus Aufnahmen und geteilten Bildschirmen heraus', 'Leaves NobleDesktop out of recordings and shared screens'],
    screenText: ['Text vom Bildschirm', 'Text from the screen'], screenTextHint: ['Rahmen ziehen, Text ist kopiert', 'Drag a frame and the text is copied'],
    hideAll: ['Alles ausblenden', 'Hide everything'], hideAllHint: ['Nimmt NobleDesktop vom Bildschirm und bringt die Taskleiste zurück. Nochmal drücken holt es wieder.', 'Takes NobleDesktop off the screen and brings the taskbar back. Press again to restore it.'],
    record: ['Tasten drücken', 'Press keys'], unset: ['Nicht belegt', 'Not set'], change: ['{name}: Kürzel ändern', '{name}: change hotkey'], clear: ['{name}: Kürzel entfernen', '{name}: remove hotkey'],
    modifier: ['Nimm Strg oder Alt dazu, sonst fehlt dir die Taste beim Schreiben.', 'Add Ctrl or Alt, otherwise you lose the key for typing.'],
    windows: ['Das braucht Windows oder fast jedes Programm selbst.', 'Windows or almost every program needs this one.'],
    used: ['Schon belegt durch „{name}“.', 'Already used by “{name}”.'],
    taken: ['Von einem anderen Programm belegt, wirkt gerade nicht.', 'Taken by another program, does nothing right now.'], changeTaken: ['{name}: von einem anderen Programm belegt, Kürzel ändern', '{name}: taken by another program, change hotkey'],
    cancel: ['Esc bricht ab.', 'Esc cancels.'],
  });

  const hint = (id: HotkeyAction) => t(id === 'palette' && enabled('files') ? 'paletteFiles' : `${id}Hint`);
  const actions: HotkeyAction[] = ['palette', 'clipboard', 'shelf', 'mixer', 'focus', 'nextLook', 'hideAll', 'quick', 'board', 'discreet', 'screenText'];
  const keys = $derived(app.settings.hotkeys);
  let recording = $state<HotkeyAction | null>(null);
  let message = $state('');
  /** Combinations another program holds. */
  let taken = $state.raw<string[]>([]);

  $effect(() => {
    let news = false;
    const stop = on('hotkeys:taken', (list) => {
      news = true;
      taken = list;
    });
    // An event says more than an answer that arrives after it.
    void attempt(() => call('hotkeys_taken')).then((list) => list && !news && (taken = list));
    return stop;
  });

  // Otherwise a combination that is in use would run its action instead of arriving here.
  const paused = $derived(recording !== null);
  $effect(() => {
    if (!paused) return;
    void attempt(() => call('hotkeys_pause', { on: true }));
    return () => void attempt(() => call('hotkeys_pause', { on: false }));
  });

  function start(action: HotkeyAction): void {
    recording = recording === action ? null : action;
    message = '';
  }
  function press(e: KeyboardEvent): void {
    if (!recording) return;
    if (e.key === 'Tab' && !e.ctrlKey && !e.altKey) return void (recording = null);
    e.preventDefault();
    e.stopPropagation();
    if (e.key === 'Escape') return void (recording = null);
    const combo = hotkeyFrom(e);
    if (!combo) return;
    const problem = hotkeyProblem(combo, recording, keys);
    if (problem) return void (message = typeof problem === 'string' ? t(problem) : t('used', { name: t(problem.usedBy) }));
    patch({ hotkeys: { [recording]: combo } });
    recording = null;
  }
</script>

<svelte:window onkeydowncapture={press} />

<Section title={t('title')} hint={t('hint')} id="hotkeys">
  <div>
    {#each actions as id (id)}
      {const blocked = $derived(taken.includes(keys[id]))}
      <Field label={t(id)} hint={recording === id ? message || t('cancel') : blocked ? t('taken') : hint(id)}>
        {#if blocked}<TriangleAlert class="taken" aria-hidden="true" />{/if}
        <Button aria-label={t(blocked ? 'changeTaken' : 'change', { name: t(id) })} aria-pressed={recording === id} variant={recording === id ? 'primary' : 'ghost'} onclick={() => start(id)} onblur={() => (recording = null)}>
          {#if recording === id}{t('record')}{:else if keys[id]}<Keys keys={keys[id]} />{:else}{t('unset')}{/if}
        </Button>
        <IconButton label={t('clear', { name: t(id) })} disabled={!keys[id]} onclick={() => patch({ hotkeys: { [id]: '' } })}><X /></IconButton>
      </Field>
    {/each}
  </div>
</Section>

<style>
  div :global(.taken) { flex: none; width: 18px; height: 18px; color: var(--warn); }
</style>
