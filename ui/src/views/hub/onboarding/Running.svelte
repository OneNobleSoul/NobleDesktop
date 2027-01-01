<script lang="ts">
  import Field from '$lib/components/Field.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import { app, patch } from '$lib/state/app.svelte';
  import { local, translator } from '$lib/state/i18n.svelte';
  import { hideIconsHint, hideIconsName } from '../names';

  /** Only kept here. The end of the onboarding stores it, so nothing happens before. */
  interface Props { hideIcons?: boolean }
  let { hideIcons = $bindable(true) }: Props = $props();

  const t = translator({
    dock: ['Dock', 'Dock'], dockHint: ['Deine Programme am Bildschirmrand.', 'Your programs at the edge of the screen.'],
    companion: ['Begleiter', 'Companion'], companionHint: ['Ein Tier, das über deine Fenster läuft.', 'An animal that walks across your windows.'],
    cursor: ['Mauszeiger', 'Mouse pointer'], cursorHint: ['Passt in allen Programmen zu deinem Look und lässt sich jederzeit zurücknehmen.', 'Matches your look in every program and can be undone at any time.'],
    autostart: ['Mit Windows starten', 'Start with Windows'], autostartHint: ['Dann ist dein Look nach dem Anmelden gleich da.', 'Then your look is there right after signing in.'],
  });
  const m = $derived(app.settings.modules);
</script>

<Field label={t('dock')} hint={t('dockHint')}><Toggle checked={m.dock} label={t('dock')} onchange={(dock) => patch({ modules: { dock } })} /></Field>
<Field label={t('companion')} hint={t('companionHint')}><Toggle checked={m.companion} label={t('companion')} onchange={(companion) => patch({ modules: { companion } })} /></Field>
<Field label={t('cursor')} hint={t('cursorHint')}><Toggle checked={m.cursor} label={t('cursor')} onchange={(cursor) => patch({ modules: { cursor } })} /></Field>
<Field label={local(hideIconsName)} hint={local(hideIconsHint(m.dock))}><Toggle checked={hideIcons} label={local(hideIconsName)} onchange={(on) => (hideIcons = on)} /></Field>
<Field label={t('autostart')} hint={t('autostartHint')}><Toggle checked={app.settings.startup.autostart} label={t('autostart')} onchange={(autostart) => patch({ startup: { autostart } })} /></Field>
