<script lang="ts">
  // Programs, windows and a look with one click. A workspace from a file shows what it starts and waits
  // for a yes.
  import PanelsTopLeft from '@lucide/svelte/icons/panels-top-left';
  import Pencil from '@lucide/svelte/icons/pencil';
  import Pin from '@lucide/svelte/icons/pin';
  import PinOff from '@lucide/svelte/icons/pin-off';
  import Play from '@lucide/svelte/icons/play';
  import RefreshCw from '@lucide/svelte/icons/refresh-cw';
  import ShieldQuestion from '@lucide/svelte/icons/shield-question-mark';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import Undo2 from '@lucide/svelte/icons/undo-2';
  import Button from '$lib/components/Button.svelte';
  import IconButton from '$lib/components/IconButton.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { app, enabled, patch } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import { live } from '$lib/tools/live';
  import type { Workspace, WorkspaceOutcome, WorkspaceState } from '$lib/types';
  import Confirm from '../../parts/Confirm.svelte';
  import Empty from '../../parts/Empty.svelte';
  import Keys from '../../parts/Keys.svelte';
  import Note from '../../parts/Note.svelte';
  import Page from '../../parts/Page.svelte';
  import Section from '../../parts/Section.svelte';
  import { hub } from '../../state/hub.svelte';
  import Capture from './Capture.svelte';
  import Editor from './Editor.svelte';
  import EntryIcon from './EntryIcon.svelte';
  import { reason } from './job.svelte';
  import Picture from './Picture.svelte';
  import Review from './Review.svelte';

  const t = translator({
    title: ['Arbeitsbereiche', 'Workspaces'],
    lead: ['Ein Klick öffnet deine Programme, schiebt die Fenster an ihren Platz und wechselt den Look.', 'One click opens your programs, puts the windows in place and changes the look.'],
    off: ['Ausgeschaltet starten Arbeitsbereiche auch nicht über Dock, Schnellsuche oder Tastenkürzel.', 'While switched off, workspaces do not start from the dock, the quick search or a hotkey either.'],
    mine: ['Deine Arbeitsbereiche', 'Your workspaces'], none: ['Noch kein Arbeitsbereich', 'No workspace yet'],
    loading: ['Die Arbeitsbereiche werden gelesen.', 'Reading the workspaces.'], failed: ['Die Arbeitsbereiche lassen sich nicht lesen', 'The workspaces cannot be read'], retry: ['Noch einmal', 'Try again'],
    fresh: ['Anordnung der Fenster merken', 'Remember the window layout'],
    freshText: ['Ordne deine Fenster so an, wie du sie magst, und lass NobleDesktop sich das merken.', 'Arrange your windows the way you like and let NobleDesktop remember it.'],
    remember: ['Jetzige Anordnung merken', 'Remember this layout'], build: ['Selbst zusammenstellen', 'Put one together yourself'], full: ['Mehr als 20 Arbeitsbereiche gehen nicht. Lösche zuerst einen.', 'There can be at most 20 workspaces. Delete one first.'],
    start: ['Starten', 'Start'], startName: ['{name} starten', 'Start {name}'], running: ['Wird eingerichtet, {n} von {all} fertig', 'Setting up, {n} of {all} done'],
    ready: ['{name} steht.', '{name} is ready.'], partly: ['Nicht alles hat geklappt:', 'Not everything worked:'],
    undo: ['Rückgängig', 'Undo'], undoHint: ['Gestartete Programme bleiben offen.', 'Programs that were started stay open.'],
    noWindow: ['{name} läuft, aber sein Fenster kam nicht rechtzeitig.', '{name} is running, but its window did not appear in time.'],
    denied: ['{name} läuft als Administrator. Windows lässt es nicht verschieben.', '{name} runs as administrator. Windows does not allow moving it.'],
    notStarted: ['{name} ließ sich nicht starten.', '{name} could not be started.'],
    foreign: ['Kommt aus einer Datei. Starte ihn erst, wenn du geprüft hast, was er öffnet.', 'Comes from a file. Start it once you have checked what it opens.'], check: ['Prüfen', 'Check'], checkName: ['{name} prüfen', 'Check {name}'],
    taken: ['Das Tastenkürzel ist von einem anderen Programm belegt.', 'The hotkey is taken by another program.'],
    edit: ['{name} bearbeiten', 'Edit {name}'], again: ['{name}: Anordnung neu merken', '{name}: remember the layout again'],
    pin: ['{name} ins Dock', 'Add {name} to the dock'], unpin: ['{name} aus dem Dock nehmen', 'Take {name} out of the dock'],
    remove: ['{name} löschen', 'Delete {name}'], ask: ['{name} löschen?', 'Delete {name}?'], askText: ['Deine Programme, Ordner und offenen Fenster bleiben, wie sie sind.', 'Your programs, folders and open windows stay as they are.'], delete: ['Löschen', 'Delete'],
    onlyLook: ['Wechselt nur den Look', 'Only changes the look'],
  });

  const SHOWN = 8;
  const LIMIT = 20;
  const problems: Partial<Record<WorkspaceOutcome, 'noWindow' | 'denied' | 'notStarted'>> = { noWindow: 'noWindow', denied: 'denied', failed: 'notStarted' };

  let list = $state.raw<Workspace[] | null>(null);
  let problem = $state('');
  let attempts = $state(0);
  let progress = $state.raw<WorkspaceState>({ running: '', last: '', canUndo: false, results: [] });
  let taken = $state.raw<string[]>([]);
  /** What is open above the page, with the workspace it is about. */
  let dialog = $state.raw<{ kind: 'capture' | 'edit' | 'review' | 'remove'; workspace: Workspace | null } | null>(null);
  const close = () => (dialog = null);

  async function load(): Promise<Workspace[]> {
    try {
      problem = '';
      return await call('workspaces_list');
    } catch (e) {
      problem = reason(e);
      throw e;
    }
  }
  $effect(() => {
    void attempts;
    return live('workspaces', load, (next) => (list = next));
  });
  $effect(() => live('workspace:state', () => call('workspace_state'), (next) => (progress = next)));
  $effect(() => live('hotkeys:taken', () => call('hotkeys_taken'), (next) => (taken = next)));
  $effect(() => {
    // Dock, tray or a hotkey wanted to start one that is not confirmed yet. An open dialog comes first.
    if (!list || dialog) return;
    const wanted = list.find((workspace) => workspace.id === hub.tabs.workspaces);
    delete hub.tabs.workspaces;
    if (wanted && !wanted.confirmed) dialog = { kind: 'review', workspace: wanted };
  });

  const active = $derived(enabled('workspaces'));
  const isPinned = (id: string) => app.settings.dock.pinned.some((pin) => pin.target === `workspace:${id}`);
  function pin({ id, name }: Workspace): void {
    const others = $state.snapshot(app.settings.dock.pinned).filter((entry) => entry.target !== `workspace:${id}`);
    patch({ dock: { pinned: isPinned(id) ? others : [...others, { id: crypto.randomUUID(), name, target: `workspace:${id}` }] } });
  }
  const blank = (): Workspace => ({ id: '', name: '', entries: [], look: '', hotkey: '', confirmed: false });
</script>

{#snippet outcome(workspace: Workspace)}
  {const wrong = $derived(progress.results.flatMap((result) => (problems[result.outcome] ? [{ id: result.entry, text: t(problems[result.outcome]!, { name: result.name }) }] : [])))}
  <div class="outcome" role="status">
    <div>
      <strong>{wrong.length ? t('partly') : t('ready', { name: workspace.name })}</strong>
      {#each wrong as { id, text } (id)}<p>{text}</p>{/each}
    </div>
    {#if progress.canUndo}
      <small>{t('undoHint')}</small>
      <Button size="sm" onclick={() => void attempt(() => call('workspace_undo'))}><Undo2 />{t('undo')}</Button>
    {/if}
  </div>
{/snippet}

<Page title={t('title')} lead={t('lead')} module="workspaces">
  {#if !active}<Note>{t('off')}</Note>{/if}

  <Section title={list?.length ? t('mine') : ''} id="workspaces">
    {#if list?.length}
      <ul>
        {#each list as workspace (workspace.id)}
          {const { id, name, entries, hotkey, confirmed } = $derived(workspace)}
          {const isRunning = $derived(progress.running === id)}
          <li>
            <div class="main">
              <Picture {entries} width={176} height={104} />
              <div class="about">
                <h3><span>{name}</span>{#if hotkey && confirmed}<Keys keys={hotkey} />{/if}</h3>
                {#if entries.length}
                  <div class="icons" title={entries.map((entry) => entry.name).join(', ')}>
                    {#each entries.slice(0, SHOWN) as entry (entry.id)}<EntryIcon {...entry} size={24} />{/each}
                    {#if entries.length > SHOWN}<span>+{entries.length - SHOWN}</span>{/if}
                  </div>
                {:else}
                  <p>{t('onlyLook')}</p>
                {/if}
                {#if isRunning}
                  <p role="status">{t('running', { n: progress.results.length, all: entries.length })}</p>
                {:else if !confirmed}
                  <p>{t('foreign')}</p>
                {:else if hotkey && active && taken.includes(hotkey)}
                  <p>{t('taken')}</p>
                {/if}
              </div>
              <div class="actions">
                {#if confirmed}
                  <IconButton label={t('edit', { name })} disabled={isRunning} onclick={() => (dialog = { kind: 'edit', workspace })}><Pencil /></IconButton>
                  <IconButton label={t('again', { name })} disabled={isRunning} onclick={() => (dialog = { kind: 'capture', workspace })}><RefreshCw /></IconButton>
                  {#if enabled('dock')}<IconButton label={t(isPinned(id) ? 'unpin' : 'pin', { name })} active={isPinned(id)} onclick={() => pin(workspace)}>{#if isPinned(id)}<PinOff />{:else}<Pin />{/if}</IconButton>{/if}
                {/if}
                <IconButton label={t('remove', { name })} disabled={isRunning} onclick={() => (dialog = { kind: 'remove', workspace })}><Trash2 /></IconButton>
                {#if confirmed}
                  <Button variant="primary" aria-label={t('startName', { name })} disabled={!active || !!progress.running} onclick={() => void attempt(() => call('workspace_start', { id }))}><Play />{t('start')}</Button>
                {:else}
                  <Button variant="primary" aria-label={t('checkName', { name })} onclick={() => (dialog = { kind: 'review', workspace })}><ShieldQuestion />{t('check')}</Button>
                {/if}
              </div>
            </div>
            {#if progress.last === id && !progress.running && (progress.canUndo || progress.results.length)}{@render outcome(workspace)}{/if}
          </li>
        {/each}
      </ul>
    {:else if list}
      <Empty icon={PanelsTopLeft} title={t('none')} text={t('freshText')} />
    {:else if problem}
      <Empty icon={PanelsTopLeft} title={t('failed')} text={problem}><Button onclick={() => (attempts += 1)}>{t('retry')}</Button></Empty>
    {:else}
      <p role="status">{t('loading')}</p>
    {/if}
  </Section>

  {#if list}
    <Section title={list.length ? t('fresh') : ''} hint={list.length < LIMIT ? t('freshText') : t('full')} id="workspace-new">
      <div class={['new', { center: !list.length }]}>
        <Button variant="primary" disabled={list.length >= LIMIT} onclick={() => (dialog = { kind: 'capture', workspace: null })}>{t('remember')}</Button>
        <Button variant="ghost" disabled={list.length >= LIMIT} onclick={() => (dialog = { kind: 'edit', workspace: blank() })}>{t('build')}</Button>
      </div>
    </Section>
  {/if}
</Page>

{#if dialog?.kind === 'capture'}
  <Capture workspace={dialog.workspace} onclose={close} />
{:else if dialog?.kind === 'edit' && dialog.workspace}
  <Editor workspace={dialog.workspace} all={list ?? []} {taken} onclose={close} />
{:else if dialog?.kind === 'review' && dialog.workspace}
  <Review workspace={dialog.workspace} onclose={close} />
{:else if dialog?.kind === 'remove' && dialog.workspace}
  {const { id, name } = $derived(dialog.workspace)}
  <Confirm title={t('ask', { name })} text={t('askText')} confirm={t('delete')} danger onconfirm={() => void attempt(() => call('workspace_remove', { id }))} onclose={close} />
{/if}

<style>
  ul { display: grid; grid-template-columns: minmax(0, 1fr); margin: 0; padding: 0; list-style: none; }
  li { display: grid; grid-template-columns: minmax(0, 1fr); gap: 12px; padding: 18px 0; }
  li + li { border-top: 1px solid var(--line); }
  .main { display: grid; grid-template-columns: auto minmax(0, 1fr) auto; align-items: center; gap: 24px; }
  .about { display: grid; grid-template-columns: minmax(0, 1fr); gap: 8px; min-width: 0; }
  h3 { display: flex; flex-wrap: wrap; align-items: center; gap: 6px 12px; font: 680 18px/1.25 var(--font-display); }
  h3 span:first-child { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  p, small, .icons span { color: var(--muted); font-size: 14px; text-wrap: pretty; }
  .icons { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  .icons > span { font-weight: 600; }
  .actions { display: flex; align-items: center; gap: 2px; }
  .actions > :global(.btn) { margin-left: 10px; }
  .outcome { display: flex; align-items: center; gap: 14px; padding: 12px 16px; border-radius: var(--r-tile); background: rgb(var(--accent-rgb) / 0.1); }
  .outcome div { flex: 1; min-width: 0; }
  .outcome p { color: var(--text); overflow-wrap: anywhere; }
  .outcome small { max-width: 24ch; text-align: right; }
  .new { display: flex; gap: 8px; }
  .center { justify-content: center; }
</style>
