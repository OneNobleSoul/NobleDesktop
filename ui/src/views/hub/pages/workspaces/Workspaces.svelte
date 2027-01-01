<script lang="ts">
  // Programs, windows and a look with one click: the list, remembering the windows that are open, and
  // starting. One from a file shows what it starts and waits for a yes.
  import PanelsTopLeft from '@lucide/svelte/icons/panels-top-left';
  import Play from '@lucide/svelte/icons/play';
  import Button from '$lib/components/Button.svelte';
  import Field from '$lib/components/Field.svelte';
  import TextField from '$lib/components/TextField.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { translator } from '$lib/state/i18n.svelte';
  import { live } from '$lib/tools/live';
  import type { Workspace, WorkspaceState } from '$lib/types';
  import Empty from '../../parts/Empty.svelte';
  import Page from '../../parts/Page.svelte';
  import Section from '../../parts/Section.svelte';

  const t = translator({
    title: ['Arbeitsbereiche', 'Workspaces'],
    lead: ['Ein Klick öffnet deine Programme, schiebt die Fenster an ihren Platz und wechselt den Look.', 'One click opens your programs, puts the windows in place and changes the look.'],
    mine: ['Deine Arbeitsbereiche', 'Your workspaces'], none: ['Noch keiner da', 'None yet'],
    start: ['Starten', 'Start'], running: ['Wird eingerichtet', 'Setting up'],
    fresh: ['Anordnung der Fenster merken', 'Remember the window layout'],
    freshText: ['Ordne deine Fenster so an, wie du sie magst, und lass NobleDesktop sich das merken.', 'Arrange your windows the way you like and let NobleDesktop remember it.'],
    name: ['Name', 'Name'], example: ['Zum Beispiel Schreiben', 'For example Writing'], remember: ['Jetzige Anordnung merken', 'Remember this layout'],
  });

  let list = $state.raw<Workspace[] | null>(null);
  let progress = $state.raw<WorkspaceState>({ running: '', last: '', canUndo: false, results: [] });
  let name = $state('');

  $effect(() => live('workspaces', () => call('workspaces_list'), (next) => (list = next)));
  $effect(() => live('workspace:state', () => call('workspace_state'), (next) => (progress = next)));

  async function remember(): Promise<void> {
    const windows = await call('workspace_capture');
    const entries = windows.map(({ title: _, minimized: __, ...entry }) => entry);
    await call('workspace_save', { workspace: { id: '', name: name.trim(), entries, look: '', hotkey: '', confirmed: false } });
    name = '';
  }
</script>

<Page title={t('title')} lead={t('lead')} module="workspaces">
  <Section title={t('mine')} id="workspaces">
    {#if list?.length}
      <div>
        {#each list as workspace (workspace.id)}
          <Field label={workspace.name} hint={workspace.entries.map((e) => e.name).join(', ')}>
            <Button disabled={!!progress.running} onclick={() => void attempt(() => call('workspace_start', { id: workspace.id }))}><Play />{t(progress.running === workspace.id ? 'running' : 'start')}</Button>
          </Field>
        {/each}
      </div>
    {:else if list}
      <Empty icon={PanelsTopLeft} title={t('none')} text={t('freshText')} />
    {/if}
  </Section>
  <Section title={t('fresh')} hint={list?.length ? t('freshText') : ''} id="workspace-new">
    <form onsubmit={(e) => { e.preventDefault(); void attempt(remember); }}>
      <TextField bind:value={name} label={t('name')} placeholder={t('example')} maxlength={60} />
      <Button type="submit" variant="primary" disabled={!name.trim()}>{t('remember')}</Button>
    </form>
  </Section>
</Page>

<style>
  form { display: flex; align-items: center; gap: 10px; }
  form :global(.field) { width: min(320px, 50%); }
</style>
