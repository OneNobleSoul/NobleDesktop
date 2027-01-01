<script lang="ts">
  // The question before a workspace from a file may start anything. Nothing is shortened or hidden here.
  import Button from '$lib/components/Button.svelte';
  import Modal from '$lib/components/Modal.svelte';
  import { call } from '$lib/ipc';
  import { translator } from '$lib/state/i18n.svelte';
  import type { Workspace } from '$lib/types';
  import EntryIcon from './EntryIcon.svelte';
  import { Job } from './job.svelte';
  import { visible } from './layout';

  interface Props { workspace: Workspace; onclose: () => void }
  let { workspace, onclose }: Props = $props();

  const t = translator({
    title: ['Dieser Arbeitsbereich kommt aus einer Datei', 'This workspace comes from a file'],
    text: ['{name} startet die folgenden Programme. Prüfe sie, bevor du zustimmst.', '{name} starts the following programs. Check them before you agree.'],
    empty: ['{name} startet keine Programme.', '{name} starts no programs.'],
    args: ['Startparameter', 'Start parameters'],
    remove: ['Löschen', 'Delete'], later: ['Später', 'Later'], allow: ['Passt, freigeben', 'Looks right, allow'],
  });

  const job = new Job();
</script>

<Modal title={t('title')} wide {onclose}>
  <p>{t(workspace.entries.length ? 'text' : 'empty', { name: visible(workspace.name) })}</p>
  <ul>
    {#each workspace.entries as entry (entry.id)}
      <li>
        <EntryIcon {...entry} />
        <div>
          <strong>{visible(entry.name)}</strong>
          <code>{visible(entry.target)}</code>
          {#if entry.args}<small>{t('args')}</small><code>{visible(entry.args)}</code>{/if}
        </div>
      </li>
    {/each}
  </ul>
  {#snippet actions()}
    {#if job.problem}<p class="problem" role="alert">{job.problem}</p>{/if}
    <!-- A backup of one's own ends up here as well, so a press of Enter must not delete it. -->
    <Button variant="danger" disabled={job.isBusy} onclick={() => void job.run(() => call('workspace_remove', { id: workspace.id }), onclose)}>{t('remove')}</Button>
    <Button autofocus disabled={job.isBusy} onclick={onclose}>{t('later')}</Button>
    <Button variant="primary" disabled={job.isBusy} onclick={() => void job.run(() => call('workspace_confirm', { id: workspace.id }), onclose)}>{t('allow')}</Button>
  {/snippet}
</Modal>

<style>
  p { color: var(--muted); text-wrap: pretty; overflow-wrap: anywhere; }
  ul { margin: 10px 0 0; padding: 0; list-style: none; }
  li { display: flex; align-items: flex-start; gap: 14px; padding: 12px 0; }
  li + li { border-top: 1px solid var(--line); }
  div { display: grid; gap: 3px; min-width: 0; }
  strong { overflow-wrap: anywhere; }
  small { margin-top: 4px; color: var(--muted); font-size: 13px; }
  code { font: 13px/1.5 'JetBrains Mono Variable', monospace; font-variant-ligatures: none; white-space: pre-wrap; overflow-wrap: anywhere; user-select: text; }
  .problem { flex: 1; align-self: center; margin: 0; color: color-mix(in srgb, #e2485c 70%, var(--text)); font-size: 13px; overflow-wrap: anywhere; }
</style>
