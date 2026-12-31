<script lang="ts">
  import CircleCheck from '@lucide/svelte/icons/circle-check';
  import RotateCcw from '@lucide/svelte/icons/rotate-ccw';
  import Button from '$lib/components/Button.svelte';
  import Field from '$lib/components/Field.svelte';
  import { attempt, toast } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { formatDate, local, translator } from '$lib/state/i18n.svelte';
  import type { RestoreEntry } from '$lib/types';
  import Confirm from '../../parts/Confirm.svelte';
  import Empty from '../../parts/Empty.svelte';
  import Section from '../../parts/Section.svelte';

  const t = translator({
    title: ['Von NobleDesktop in Windows geändert', 'Changed in Windows by NobleDesktop'],
    hint: ['Vor jeder Änderung merkt sich NobleDesktop den alten Wert. Beim Deinstallieren wird alles davon zurückgesetzt.', 'NobleDesktop remembers the old value before every change. Uninstalling puts all of it back.'],
    before: ['Vorher: {value}', 'Before: {value}'], at: ['geändert am {when}', 'changed on {when}'],
    all: ['Alles zurücksetzen', 'Put everything back'], done: ['Windows ist wieder wie vorher', 'Windows is back to how it was'],
    allText: ['Mauszeiger, Taskleiste und alle anderen Einträge der Liste bekommen ihren alten Wert zurück. Deine Looks, Notizen und Aufgaben bleiben.', 'Pointer, taskbar and all other entries of the list get their old value back. Your looks, notes and tasks stay.'],
    none: ['Windows ist unverändert', 'Windows is unchanged'], noneText: ['Sobald NobleDesktop etwas umstellt, steht es hier.', 'As soon as NobleDesktop changes something, it is listed here.'],
    failed: ['Die Liste lässt sich nicht laden', 'The list cannot be loaded'], retry: ['Nochmal versuchen', 'Try again'],
    settings: ['Einstellungen', 'Settings'],
    reset: ['Einstellungen zurücksetzen', 'Reset settings'], resetHint: ['Alles auf Anfang. Eigene Looks, Notizen und Aufgaben bleiben.', 'Back to the start. Own looks, notes and tasks stay.'],
    resetText: ['Aussehen, Tastenkürzel, Dock und alle Schalter bekommen ihre Startwerte.', 'Appearance, hotkeys, dock and all switches get their initial values.'],
    resetDo: ['Zurücksetzen', 'Reset'], resetDone: ['Einstellungen zurückgesetzt', 'Settings reset'],
  });

  let entries = $state.raw<RestoreEntry[] | null>(null);
  let failed = $state(false);
  let asking = $state<'all' | 'reset' | null>(null);

  async function load(): Promise<void> {
    const list = await attempt(() => call('restore_list'));
    failed = !list;
    if (list) entries = list;
  }
  $effect(() => void load());

  async function restore(): Promise<void> {
    if (await attempt(() => call('restore_all'))) toast(t('done'));
    await load();
  }
  async function reset(): Promise<void> {
    if (await attempt(() => call('reset_settings'))) toast(t('resetDone'));
  }
</script>

<Section title={t('title')} hint={t('hint')} id="restore">
  {#if failed}
    <Empty icon={RotateCcw} title={t('failed')}><Button onclick={() => void load()}>{t('retry')}</Button></Empty>
  {:else if entries?.length}
    <ul>
      {#each entries as e (e.id)}
        <li><strong>{local(e.label)}</strong><span>{e.detail && t('before', { value: e.detail })}</span><small>{t('at', { when: formatDate(e.changedAt, { day: 'numeric', month: 'long', hour: '2-digit', minute: '2-digit' }) })}</small></li>
      {/each}
    </ul>
    <div><Button variant="primary" onclick={() => (asking = 'all')}><RotateCcw />{t('all')}</Button></div>
  {:else if entries}
    <Empty icon={CircleCheck} title={t('none')} text={t('noneText')} />
  {/if}
</Section>

<Section title={t('settings')} id="reset">
  <Field label={t('reset')} hint={t('resetHint')}><Button variant="danger" onclick={() => (asking = 'reset')}>{t('resetDo')}</Button></Field>
</Section>

{#if asking === 'all'}
  <Confirm title={t('all')} text={t('allText')} confirm={t('all')} onconfirm={() => void restore()} onclose={() => (asking = null)} />
{:else if asking === 'reset'}
  <Confirm title={t('reset')} text={t('resetText')} confirm={t('resetDo')} danger onconfirm={() => void reset()} onclose={() => (asking = null)} />
{/if}

<style>
  ul { margin: 0; padding: 0; list-style: none; }
  li { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr) auto; align-items: center; gap: 20px; min-height: 52px; }
  li + li { border-top: 1px solid var(--line); }
  strong { font-weight: 650; }
  span, small { color: var(--muted); font-size: 13.5px; }
</style>
