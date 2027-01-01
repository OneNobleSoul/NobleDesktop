<script lang="ts">
  import Check from '@lucide/svelte/icons/check';
  import FileIcon from '@lucide/svelte/icons/file';
  import Plus from '@lucide/svelte/icons/plus';
  import Button from '$lib/components/Button.svelte';
  import Modal from '$lib/components/Modal.svelte';
  import TextField from '$lib/components/TextField.svelte';
  import { call } from '$lib/ipc';
  import { translator } from '$lib/state/i18n.svelte';
  import { fuzzy } from '$lib/tools/fuzzy';
  import type { StartApp } from '$lib/types';
  import AppIcon from '../../parts/AppIcon.svelte';
  import { fileName, pickFile } from '../../util/files';

  interface Props {
    /** Targets that are chosen already. */
    pinned?: string[];
    title?: string;
    /** What a click does, with `{name}`. */
    action?: string;
    onpick: (app: StartApp) => void;
    onclose: () => void;
  }
  let { pinned = [], title, action, onpick, onclose }: Props = $props();

  const t = translator({
    title: ['Programm anheften', 'Pin a program'],
    search: ['Im Startmenü suchen', 'Search the Start menu'],
    loading: ['Startmenü wird gelesen', 'Reading the Start menu'],
    failed: ['Das Startmenü lässt sich nicht lesen. Du kannst die Datei selbst auswählen.', 'The Start menu cannot be read. You can choose the file yourself.'],
    none: ['Nichts gefunden', 'Nothing found'],
    file: ['Andere Datei wählen', 'Choose another file'],
    done: ['Fertig', 'Done'],
    pin: ['{name} anheften', 'Pin {name}'],
  });

  let query = $state('');
  const apps = call('apps_list');
  const find = (list: StartApp[]) =>
    list.map((app) => ({ app, match: fuzzy(query, app.name) })).filter((x) => x.match).sort((a, b) => b.match!.score - a.match!.score || a.app.name.localeCompare(b.app.name)).slice(0, 80);

  async function browse(): Promise<void> {
    const path = await pickFile('any');
    if (path) onpick({ id: path, name: fileName(path).replace(/\.(exe|lnk)$/i, ''), target: path });
  }
</script>

<Modal title={title ?? t('title')} {onclose}>
  <TextField bind:value={query} type="search" label={t('search')} placeholder={t('search')} />
  <div class="list">
    {#await apps}
      <p>{t('loading')}</p>
    {:then list}
      {#each find(list) as { app } (app.id)}
        {const taken = $derived(pinned.includes(app.target))}
        <button type="button" disabled={taken} aria-label={action?.replace('{name}', () => app.name) ?? t('pin', { name: app.name })} onclick={() => onpick(app)}>
          <AppIcon name={app.name} target={app.target} size={28} />{app.name}
          {#if taken}<Check />{:else}<Plus />{/if}
        </button>
      {:else}
        <p>{t('none')}</p>
      {/each}
    {:catch}
      <p>{t('failed')}</p>
    {/await}
  </div>
  {#snippet actions()}
    <Button variant="ghost" onclick={() => void browse()}><FileIcon />{t('file')}</Button>
    <Button variant="primary" onclick={onclose}>{t('done')}</Button>
  {/snippet}
</Modal>

<style>
  .list { display: grid; align-content: start; height: min(380px, 46vh); margin: 12px -10px 0; overflow-y: auto; }
  button { display: flex; align-items: center; gap: 12px; height: 44px; padding: 0 12px; border: 0; border-radius: 10px; background: transparent; text-align: left; font-weight: 550; }
  button:hover { background: var(--hover); }
  button:disabled { color: var(--muted); }
  button > :global(svg) { width: 17px; height: 17px; margin-left: auto; color: var(--accent); }
  p { padding: 24px 12px; color: var(--muted); }
</style>
