<script lang="ts">
  import Button from '$lib/components/Button.svelte';
  import Field from '$lib/components/Field.svelte';
  import { app, patch } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import Section from '../../parts/Section.svelte';
  import { pickFile } from '../../util/files';
  import { downloads, install } from './state.svelte';

  const t = translator({
    title: ['Einstellungen', 'Settings'], folder: ['Ordner', 'Folder'], usual: ['NobleDesktop in deinen Videos', 'NobleDesktop in your videos'],
    change: ['Ordner wählen', 'Choose a folder'], reset: ['Zurücksetzen', 'Reset'],
    update: ['Klappt es mit einer Seite nicht mehr, hilft oft eine neue Version.', 'When a site stops working, a new version often helps.'],
    check: ['Nach Update suchen', 'Look for an update'], running: ['Fenster ist offen', 'Window is open'],
  });
  const folder = $derived(app.settings.downloads.folder);

  async function choose(): Promise<void> {
    const path = await pickFile('folder');
    if (path) patch({ downloads: { folder: path } });
  }
</script>

<Section title={t('title')} id="download-settings">
  <div>
    <Field label={t('folder')} hint={folder || t('usual')}>
      {#if folder}<Button variant="ghost" onclick={() => patch({ downloads: { folder: '' } })}>{t('reset')}</Button>{/if}
      <Button onclick={() => void choose()}>{t('change')}</Button>
    </Field>
    {#if downloads.tools?.ytdlp}
      <Field label={`yt-dlp ${downloads.tools.ytdlp}`} hint={t('update')}>
        <Button disabled={downloads.installing} onclick={() => void install()}>{t(downloads.installing ? 'running' : 'check')}</Button>
      </Field>
    {/if}
  </div>
</Section>
