<script lang="ts">
  // Everything about one workspace: programs with parameters and places, look and hotkey.
  import { untrack } from 'svelte';
  import AppWindow from '@lucide/svelte/icons/app-window';
  import Folder from '@lucide/svelte/icons/folder';
  import Globe from '@lucide/svelte/icons/globe';
  import X from '@lucide/svelte/icons/x';
  import Button from '$lib/components/Button.svelte';
  import Field from '$lib/components/Field.svelte';
  import { takeFocus } from '$lib/components/focus.svelte';
  import IconButton from '$lib/components/IconButton.svelte';
  import Modal from '$lib/components/Modal.svelte';
  import Select from '$lib/components/Select.svelte';
  import TextField from '$lib/components/TextField.svelte';
  import { call } from '$lib/ipc';
  import { app } from '$lib/state/app.svelte';
  import { local, translator } from '$lib/state/i18n.svelte';
  import type { Look, StartApp, Workspace, WorkspaceEntry, WorkspaceWindow } from '$lib/types';
  import Confirm from '../../parts/Confirm.svelte';
  import HotkeyField from '../../parts/HotkeyField.svelte';
  import { fileName, pickFile } from '../../util/files';
  import AppPicker from '../dock/AppPicker.svelte';
  import { hotkeyOwner } from '../settings/hotkeys';
  import EntryIcon from './EntryIcon.svelte';
  import { Job, reason } from './job.svelte';
  import { isConnected, MAX_ENTRIES, monitorAt, monitorRefs, placeOf, PLACES, webAddress, windowAt, type MonitorRef, type Place } from './layout';
  import Picture from './Picture.svelte';

  interface Props {
    workspace: Workspace;
    all: Workspace[];
    /** Combinations another program holds. */
    taken: string[];
    onclose: () => void;
  }
  let { workspace, all, taken, onclose }: Props = $props();

  const t = translator({
    title: ['{name} bearbeiten', 'Edit {name}'], fresh: ['Neuer Arbeitsbereich', 'New workspace'], name: ['Name', 'Name'], example: ['Zum Beispiel Coden oder Schreiben', 'For example Coding or Writing'],
    entries: ['Programme, Ordner und Webseiten', 'Programs, folders and web pages'], front: ['Was oben steht, liegt vorn.', 'What is at the top lies in front.'],
    empty: ['Noch nichts ausgewählt.', 'Nothing chosen yet.'], full: ['Mehr als {max} Einträge gehen nicht.', 'There can be at most {max} entries.'],
    args: ['Startparameter', 'Start parameters'], argsHint: ['Startparameter sind zum Beispiel ein Ordner. Nur eintragen, was du verstehst.', 'Start parameters can be a folder, for example. Only enter what you understand.'],
    entryName: ['Name von {name}', 'Name of {name}'], entryArgs: ['Startparameter von {name}', 'Start parameters of {name}'], place: ['Platz von {name}', 'Place of {name}'], screen: ['Bildschirm von {name}', 'Screen of {name}'],
    remove: ['{name} entfernen', 'Remove {name}'],
    maximized: ['Ganzer Bildschirm', 'Full screen'], left: ['Linke Hälfte', 'Left half'], right: ['Rechte Hälfte', 'Right half'], top: ['Obere Hälfte', 'Top half'], bottom: ['Untere Hälfte', 'Bottom half'],
    topLeft: ['Oben links', 'Top left'], topRight: ['Oben rechts', 'Top right'], bottomLeft: ['Unten links', 'Bottom left'], bottomRight: ['Unten rechts', 'Bottom right'],
    minimized: ['Minimiert', 'Minimised'], open: ['Nur öffnen', 'Only open'], own: ['Gemerkter Platz', 'Remembered place'],
    monitor: ['Bildschirm {n}', 'Screen {n}'], away: ['Nicht da: {name}', 'Missing: {name}'], unnamed: ['Bildschirm', 'Screen'],
    app: ['Programm', 'Program'], folder: ['Ordner', 'Folder'], url: ['Webseite', 'Web page'], pick: ['Programm hinzufügen', 'Add a program'], pickOne: ['{name} hinzufügen', 'Add {name}'],
    address: ['Adresse der Webseite', 'Address of the web page'], add: ['Hinzufügen', 'Add'], badAddress: ['Das ist keine Webadresse. Sie sieht zum Beispiel so aus: example.org', 'This is not a web address. One looks like this: example.org'],
    look: ['Look', 'Look'], lookHint: ['Wird beim Starten gewechselt.', 'Changes when it starts.'], keep: ['So lassen, wie er ist', 'Leave it as it is'], lost: ['Diesen Look gibt es nicht mehr', 'This look no longer exists'],
    hotkey: ['Tastenkürzel', 'Hotkey'], hotkeyHint: ['Startet den Arbeitsbereich aus jedem Programm.', 'Starts the workspace from every program.'],
    cancel: ['Abbrechen', 'Cancel'], save: ['Speichern', 'Save'],
    discard: ['Änderungen verwerfen?', 'Discard the changes?'], discardText: ['Was du hier geändert hast, ist noch nicht gespeichert.', 'What you have changed here is not saved yet.'], discardDo: ['Verwerfen', 'Discard'],
  });

  const stored = untrack(() => workspace);
  const before = JSON.stringify(stored);
  let draft = $state(structuredClone(stored));
  /** A place the user has arranged once comes back, also after trying others. */
  const own = new Map<string, WorkspaceWindow>(stored.entries.flatMap(({ id, window }) => (window && placeOf(window) === 'own' ? [[id, window] as const] : [])));
  let looks = $state.raw<Look[] | null>(null);
  // Without the list the chosen look keeps its id as the name.
  $effect(() => void call('list_looks').then((list) => (looks = list), (e: unknown) => (job.problem = reason(e))));

  let picking = $state(false);
  let address = $state<string | null>(null);
  let addressProblem = $state('');
  const job = new Job();
  let leaving = $state(false);

  const refs = $derived(monitorRefs(app.env.monitors));
  const isFull = $derived(draft.entries.length >= MAX_ENTRIES);
  const takesArgs = (entry: WorkspaceEntry) => entry.kind === 'app' && /\.exe$/i.test(entry.target) && !/^shell:/i.test(entry.target);
  const places = (entry: WorkspaceEntry) => [...(own.has(entry.id) ? (['own'] as const) : []), ...PLACES].map((value) => ({ value: value as Place, label: t(value) }));

  function move(entry: WorkspaceEntry, place: Place): void {
    const primary = refs.find((m) => m.primary) ?? refs[0] ?? { name: '', nth: 0, index: 0, primary: true };
    const window = place === 'own' ? { ...own.get(entry.id)!, monitor: entry.window?.monitor ?? own.get(entry.id)!.monitor } : windowAt(place, entry.window, primary);
    entry.window = window;
  }

  /** The monitors to choose from, with the remembered one when it is not connected. */
  const screens = (wanted: MonitorRef) => [
    ...refs.map((m, at) => ({ value: String(at), label: m.name ? `${m.index + 1}: ${m.name}` : t('monitor', { n: m.index + 1 }) })),
    ...(isConnected(wanted, refs) ? [] : [{ value: 'away', label: t('away', { name: wanted.name || t('unnamed') }) }]),
  ];
  const screenOf = (wanted: MonitorRef) => (isConnected(wanted, refs) ? String(monitorAt(wanted, refs)) : 'away');

  function add(fields: Pick<WorkspaceEntry, 'kind' | 'name' | 'target'>): void {
    if (!isFull) draft.entries.push({ id: crypto.randomUUID(), args: '', identity: '', window: null, ...fields });
  }
  function addApp({ name, target }: StartApp): void {
    picking = false;
    const isProgram = /^shell:appsfolder\\|\.(exe|lnk)$/i.test(target);
    job.problem = isProgram ? '' : reason('this cannot be started');
    if (isProgram) add({ kind: 'app', name, target });
  }
  async function addFolder(): Promise<void> {
    const target = await pickFile('folder');
    if (target) add({ kind: 'folder', name: fileName(target), target });
  }
  function addPage(): void {
    const target = webAddress(address ?? '');
    addressProblem = target ? '' : t('badAddress');
    if (!target) return;
    add({ kind: 'url', name: new URL(target).hostname.replace(/^www\./, ''), target });
    address = null;
  }

  const save = () => job.run(() => call('workspace_save', { workspace: { ...$state.snapshot(draft), name: draft.name.trim() } }), onclose);
  const close = () => (JSON.stringify(draft) === before ? onclose() : (leaving = true));
</script>

<Modal title={workspace.id ? t('title', { name: workspace.name }) : t('fresh')} wide onclose={close}>
  <form id="workspace" onsubmit={(e) => { e.preventDefault(); void save(); }}>
    <div class="top">
      <div>
        <!-- svelte-ignore a11y_autofocus -->
        <TextField bind:value={draft.name} label={t('name')} placeholder={t('example')} maxlength={60} autofocus />
        <h3>{t('entries')}</h3>
        <p>{draft.entries.length ? t('front') : t('empty')} {draft.entries.some(takesArgs) ? t('argsHint') : ''}</p>
      </div>
      <Picture entries={draft.entries} width={190} height={110} />
    </div>

    {#if draft.entries.length}
      <ul>
        {#each draft.entries as entry, at (entry.id)}
          <li>
            <EntryIcon {...entry} size={32} />
            <div class="what">
              <TextField bind:value={entry.name} label={t('entryName', { name: entry.name })} maxlength={100} />
              <small title={entry.target}>{entry.target}</small>
              {#if takesArgs(entry)}<TextField bind:value={entry.args} label={t('entryArgs', { name: entry.name })} placeholder={t('args')} maxlength={1000} class="args" />{/if}
            </div>
            <div class="where">
              {#if entry.kind !== 'url'}
                <Select label={t('place', { name: entry.name })} value={placeOf(entry.window)} options={places(entry)} onchange={(place) => move(entry, place)} />
                {#if entry.window && (refs.length > 1 || (refs.length && !isConnected(entry.window.monitor, refs)))}
                  {const wanted = $derived(entry.window.monitor)}
                  <Select label={t('screen', { name: entry.name })} value={screenOf(wanted)} options={screens(wanted)} onchange={(value) => value !== 'away' && entry.window && (entry.window.monitor = refs[Number(value)]!)} />
                {/if}
              {:else}
                <small>{t('open')}</small>
              {/if}
            </div>
            <IconButton label={t('remove', { name: entry.name })} onclick={() => draft.entries.splice(at, 1)}><X /></IconButton>
          </li>
        {/each}
      </ul>
    {/if}
  </form>

  <div class="add">
    <Button size="sm" disabled={isFull} onclick={() => (picking = true)}><AppWindow />{t('app')}</Button>
    <Button size="sm" disabled={isFull} onclick={() => void addFolder()}><Folder />{t('folder')}</Button>
    <Button size="sm" disabled={isFull} aria-expanded={address !== null} onclick={() => { address = address === null ? '' : null; addressProblem = ''; }}><Globe />{t('url')}</Button>
    {#if isFull}<small>{t('full', { max: MAX_ENTRIES })}</small>{/if}
  </div>
  {#if address !== null && !isFull}
    <form class="page" onsubmit={(e) => { e.preventDefault(); addPage(); }}>
      <TextField bind:value={address} label={t('address')} placeholder="example.org" error={addressProblem} maxlength={2048} {@attach takeFocus} />
      <Button type="submit">{t('add')}</Button>
    </form>
  {/if}

  <div class="more">
    <Field label={t('look')} hint={t('lookHint')}>
      <Select
        label={t('look')}
        value={draft.look}
        options={[{ value: '', label: t('keep') }, ...(looks ?? []).map((look) => ({ value: look.id, label: local(look.name) })), ...(draft.look && !looks?.some((look) => look.id === draft.look) ? [{ value: draft.look, label: looks ? t('lost') : draft.look }] : [])]}
        onchange={(look) => (draft.look = look)}
      />
    </Field>
    <HotkeyField
      label={t('hotkey')}
      hint={t('hotkeyHint')}
      value={draft.hotkey}
      taken={draft.hotkey === workspace.hotkey && taken.includes(draft.hotkey)}
      usedBy={(keys) => hotkeyOwner(keys, draft.id, app.settings.hotkeys, all)}
      onchange={(hotkey) => (draft.hotkey = hotkey)}
    />
  </div>
  {#snippet actions()}
    {#if job.problem}<p class="problem" role="alert">{job.problem}</p>{/if}
    <Button variant="ghost" onclick={close}>{t('cancel')}</Button>
    <Button type="submit" form="workspace" variant="primary" disabled={job.isBusy || !draft.name.trim() || (!draft.entries.length && !draft.look)}>{t('save')}</Button>
  {/snippet}
</Modal>
{#if picking}<AppPicker title={t('pick')} action={t('pickOne')} onpick={addApp} onclose={() => (picking = false)} />{/if}
{#if leaving}<Confirm title={t('discard')} text={t('discardText')} confirm={t('discardDo')} danger onconfirm={onclose} onclose={() => (leaving = false)} />{/if}

<style>
  .top { display: grid; grid-template-columns: minmax(0, 1fr) auto; align-items: start; gap: 24px; }
  h3 { margin: 18px 0 2px; font: 650 15px/1.3 var(--font); }
  p, small { color: var(--muted); font-size: 13px; }
  ul { margin: 8px 0 0; padding: 0; list-style: none; }
  li { display: grid; grid-template-columns: 32px minmax(0, 1fr) 190px auto; align-items: start; gap: 14px; padding: 12px 0; border-top: 1px solid var(--line); }
  .what, .where { display: grid; grid-template-columns: minmax(0, 1fr); gap: 6px; min-width: 0; }
  .what small { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .what :global(.args input) { font: 13px 'JetBrains Mono Variable', monospace; font-variant-ligatures: none; }
  .where small { line-height: 34px; }
  .add { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; margin-top: 12px; padding-top: 12px; border-top: 1px solid var(--line); }
  .page { display: flex; align-items: flex-start; gap: 10px; margin-top: 10px; }
  .page :global(.field) { flex: 1; }
  .more { margin-top: 12px; border-top: 1px solid var(--line); }
  .problem { flex: 1; align-self: center; margin: 0; color: color-mix(in srgb, #e2485c 70%, var(--text)); font-size: 13px; overflow-wrap: anywhere; }
</style>
