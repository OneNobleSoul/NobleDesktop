<script lang="ts">
  import Field from '$lib/components/Field.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import { app, patch } from '$lib/state/app.svelte';
  import { local, translator } from '$lib/state/i18n.svelte';
  import { hideIconsHint, hideIconsName } from '../names';

  /** Both are only kept here. The end of the onboarding stores them, so nothing happens before. */
  interface Props { checkUpdates?: boolean; hideIcons?: boolean }
  let { checkUpdates = $bindable(true), hideIcons = $bindable(true) }: Props = $props();

  const t = translator({
    dock: ['Dock', 'Dock'], dockHint: ['Deine Programme am Bildschirmrand, zusätzlich zur Taskleiste.', 'Your programs at the edge of the screen, in addition to the taskbar.'],
    companion: ['Begleiter', 'Companion'], companionHint: ['Ein Tier, das über deine Fenster läuft und nichts kaputt macht.', 'An animal that walks across your windows and breaks nothing.'],
    cursor: ['Mauszeiger', 'Mouse pointer'], cursorHint: ['Passt sich in allen Programmen deinem Look an. Beim Ausschalten kommt dein bisheriger zurück.', 'Matches your look in every program. Your previous one comes back when you switch this off.'],
    autostart: ['Mit Windows starten', 'Start with Windows'], autostartHint: ['Dann ist dein Look nach dem Anmelden gleich da.', 'Then your look is there right after signing in.'],
    updates: ['Nach Updates suchen', 'Check for updates'],
    updatesHint: ['Fragt einmal am Tag bei GitHub nach, ob es eine neue Version gibt, und installiert nichts von allein.', 'Asks GitHub once a day whether there is a new version, and installs nothing by itself.'],
  });
  const m = $derived(app.settings.modules);
</script>

<Field label={t('dock')} hint={t('dockHint')}><Toggle checked={m.dock} label={t('dock')} onchange={(dock) => patch({ modules: { dock } })} /></Field>
<Field label={t('companion')} hint={t('companionHint')}><Toggle checked={m.companion} label={t('companion')} onchange={(companion) => patch({ modules: { companion } })} /></Field>
<Field label={t('cursor')} hint={t('cursorHint')}><Toggle checked={m.cursor} label={t('cursor')} onchange={(cursor) => patch({ modules: { cursor } })} /></Field>
<Field label={local(hideIconsName)} hint={local(hideIconsHint(m.dock))}><Toggle checked={hideIcons} label={local(hideIconsName)} onchange={(on) => (hideIcons = on)} /></Field>
<Field label={t('autostart')} hint={t('autostartHint')}><Toggle checked={app.settings.startup.autostart} label={t('autostart')} onchange={(autostart) => patch({ startup: { autostart } })} /></Field>
<Field label={t('updates')} hint={t('updatesHint')}><Toggle checked={checkUpdates} label={t('updates')} onchange={(on) => (checkUpdates = on)} /></Field>
