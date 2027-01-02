<script lang="ts">
  import { call } from '$lib/ipc';
  import { app, enabled, patch } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import { live } from '$lib/tools/live';
  import type { HotkeyAction, Workspace } from '$lib/types';
  import HotkeyField from '../../parts/HotkeyField.svelte';
  import Section from '../../parts/Section.svelte';
  import { actionName, hotkeyOwner } from './hotkeys';

  const t = translator({
    title: ['Überall erreichbar', 'Within reach everywhere'], hint: ['Diese Kürzel wirken in jedem Programm.', 'These hotkeys work in every program.'],
    palette: ['Programme starten, rechnen, Looks wechseln', 'Start programs, calculate, change looks'], paletteFiles: ['Programme und Dateien finden, rechnen, Looks wechseln', 'Find programs and files, calculate, change looks'],
    clipboard: ['Verlauf öffnen und einfügen', 'Open the history and paste'],
    shelf: ['Ein- und ausblenden', 'Show and hide'],
    mixer: ['Lautstärke je Programm', 'Volume per program'],
    focus: ['Timer starten und anhalten', 'Start and pause the timer'],
    nextLook: ['Durch deine Looks blättern', 'Flip through your looks'],
    quick: ['WLAN, Helligkeit, Ton und Ausschalten', 'Wi-Fi, brightness, sound and power'],
    board: ['Bilder sammeln und zeichnen', 'Collect pictures and draw'],
    discreet: ['Nimmt NobleDesktop aus Aufnahmen und geteilten Bildschirmen heraus', 'Leaves NobleDesktop out of recordings and shared screens'],
    screenText: ['Rahmen ziehen, Text ist kopiert', 'Drag a frame and the text is copied'],
    screenshot: ['Rahmen ziehen und das Bild bearbeiten', 'Drag a frame and edit the picture'],
    hideAll: ['Nimmt NobleDesktop vom Bildschirm und bringt Taskleiste und Desktop-Symbole zurück. Nochmal drücken holt es wieder.', 'Takes NobleDesktop off the screen and brings the taskbar and desktop icons back. Press again to restore it.'],
  });

  const hint = (id: HotkeyAction) => t(id === 'palette' && enabled('files') ? 'paletteFiles' : id);
  const actions: HotkeyAction[] = ['palette', 'clipboard', 'shelf', 'mixer', 'focus', 'nextLook', 'hideAll', 'quick', 'board', 'discreet', 'screenText', 'screenshot'];
  const keys = $derived(app.settings.hotkeys);
  /** Combinations another program holds. */
  let taken = $state.raw<string[]>([]);
  let workspaces = $state.raw<Workspace[]>([]);

  $effect(() => live('hotkeys:taken', () => call('hotkeys_taken'), (next) => (taken = next)));
  $effect(() => live('workspaces', () => call('workspaces_list'), (next) => (workspaces = next)));
</script>

<Section title={t('title')} hint={t('hint')} id="hotkeys">
  <div>
    {#each actions as id (id)}
      <HotkeyField
        label={actionName(id)}
        hint={hint(id)}
        value={keys[id]}
        taken={taken.includes(keys[id])}
        usedBy={(combo) => hotkeyOwner(combo, id, keys, workspaces)}
        onchange={(value) => patch({ hotkeys: { [id]: value } })}
      />
    {/each}
  </div>
</Section>
