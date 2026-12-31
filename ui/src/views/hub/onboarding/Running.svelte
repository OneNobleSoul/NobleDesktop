<script lang="ts">
  import Field from '$lib/components/Field.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import { app, patch } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';

  const t = translator({
    dock: ['Dock', 'Dock'], dockHint: ['Deine Programme am Bildschirmrand, zusätzlich zur Taskleiste.', 'Your programs at the edge of the screen, in addition to the taskbar.'],
    companion: ['Begleiter', 'Companion'], companionHint: ['Ein Tier, das über deine Fenster läuft und nichts kaputt macht.', 'An animal that walks across your windows and breaks nothing.'],
    autostart: ['Mit Windows starten', 'Start with Windows'], autostartHint: ['Dann ist dein Look nach dem Anmelden gleich da.', 'Then your look is there right after signing in.'],
  });
  const m = $derived(app.settings.modules);
</script>

<Field label={t('dock')} hint={t('dockHint')}><Toggle checked={m.dock} label={t('dock')} onchange={(dock) => patch({ modules: { dock } })} /></Field>
<Field label={t('companion')} hint={t('companionHint')}><Toggle checked={m.companion} label={t('companion')} onchange={(companion) => patch({ modules: { companion } })} /></Field>
<Field label={t('autostart')} hint={t('autostartHint')}><Toggle checked={app.settings.startup.autostart} label={t('autostart')} onchange={(autostart) => patch({ startup: { autostart } })} /></Field>
