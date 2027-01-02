<script lang="ts">
  // How loud other programs are while a game runs.
  import Plus from '@lucide/svelte/icons/plus';
  import X from '@lucide/svelte/icons/x';
  import { tick } from 'svelte';
  import Button from '$lib/components/Button.svelte';
  import IconButton from '$lib/components/IconButton.svelte';
  import Slider from '$lib/components/Slider.svelte';
  import TextField from '$lib/components/TextField.svelte';
  import { programName } from '$lib/games/playtime';
  import { call } from '$lib/ipc';
  import { app, flushSettings } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import type { AudioSession, GameProfile, GameVolume } from '$lib/types';
  import { focusRow } from '../../parts/focusRow.svelte';
  import { MAX_VOLUMES, NEW_VOLUME, volumeChoices, volumeName } from './profiles';

  interface Props { profile: GameProfile; onchange: (volumes: GameVolume[]) => void }
  let { profile, onchange }: Props = $props();

  const t = translator({
    title: ['Lautstärke anderer Programme', 'Volume of other programs'], hint: ['Dein Spiel selbst bleibt unberührt.', 'Your game itself is left alone.'],
    volume: ['Lautstärke von {name}', 'Volume of {name}'], remove: ['{name} entfernen', 'Remove {name}'],
    add: ['Programm hinzufügen', 'Add program'], addName: ['{name} hinzufügen', 'Add {name}'], full: ['Mehr als {max} Programme gehen nicht.', 'There can be at most {max} programs.'],
    file: ['Name der Datei', 'Name of the file'], placeholder: ['Anderes Programm, zum Beispiel vlc.exe', 'Another program, for example vlc.exe'], submit: ['Hinzufügen', 'Add'],
    invalid: ['Bitte nur den Namen der Datei, zum Beispiel vlc.exe, ohne Ordner.', 'Only the name of the file please, for example vlc.exe, without folders.'],
    known: ['Steht schon in der Liste.', 'Already in the list.'],
    refused: ['{name} lässt sich hier nicht einstellen. Spiele bleiben unberührt.', '{name} cannot be set here. Games are left alone.'],
  });

  let sessions = $state.raw<AudioSession[]>([]);
  // Without sound on this PC the usual programs and the field are left.
  const load = () => void call('audio_state').then((audio) => (sessions = audio.sessions), () => {});
  $effect(load);

  const { volumes } = $derived(profile);
  const isFull = $derived(volumes.length >= MAX_VOLUMES);
  const choices = $derived(isFull ? [] : volumeChoices(sessions, profile, app.settings.games));

  /** The slider under the pointer. It is saved once it rests. */
  let moving = $state.raw<GameVolume | null>(null);
  let list = $state<HTMLElement>();
  let draft = $state('');
  let error = $state('');

  function set(program: string, volume: number): void {
    moving = null;
    onchange(volumes.map((other) => (other.program === program ? { program, volume } : other)));
  }
  const add = (program: string) => onchange([...volumes, { program, volume: NEW_VOLUME }]);
  /** The pressed button is gone, the keyboard goes on with the new slider. */
  async function choose(program: string): Promise<void> {
    add(program);
    await tick();
    list?.lastElementChild?.querySelector('input')?.focus();
  }
  function remove(program: string): void {
    const at = volumes.findIndex((other) => other.program === program);
    onchange(volumes.filter((other) => other.program !== program));
    void focusRow(list, at);
  }
  async function submit(e: SubmitEvent): Promise<void> {
    e.preventDefault();
    if (!draft.trim()) return;
    const program = programName(draft);
    if (!program) return void (error = t('invalid'));
    if (volumes.some((other) => other.program === program)) return void (error = t('known'));
    draft = '';
    add(program);
    // Only the other side knows the files of all games, and it does not keep them.
    await flushSettings();
    if (!volumes.some((other) => other.program === program)) error = t('refused', { name: program });
  }
</script>

<!-- Somebody starts a program and comes back to add it. -->
<svelte:window onfocus={load} />

<div class="head"><span>{t('title')}</span><small>{t('hint')}</small></div>
{#if volumes.length}
  <ul bind:this={list} aria-label={t('title')}>
    {#each volumes as { program, volume } (program)}
      {const name = $derived(volumeName(program, sessions))}
      {const shown = $derived(moving?.program === program ? moving.volume : volume)}
      <li>
        <span class="name" title={name}>{name}</span>
        <Slider label={t('volume', { name })} value={shown} min={0} max={100} step={5} valuetext="{shown} %" oninput={(volume) => (moving = { program, volume })} onchange={(volume) => set(program, volume)} />
        <output>{shown} %</output>
        <IconButton label={t('remove', { name })} onclick={() => remove(program)}><X /></IconButton>
      </li>
    {/each}
  </ul>
{/if}
{#if isFull}
  <p>{t('full', { max: MAX_VOLUMES })}</p>
{:else}
  {#if choices.length}
    <div class="choices" role="group" aria-label={t('add')}>
      <span aria-hidden="true">{t('add')}</span>
      {#each choices as { program, name } (program)}<Button size="sm" aria-label={t('addName', { name })} onclick={() => void choose(program)}><Plus />{name}</Button>{/each}
    </div>
  {/if}
  <form onsubmit={submit}>
    <TextField bind:value={draft} label={t('file')} placeholder={t('placeholder')} {error} oninput={() => (error = '')} />
    <Button type="submit" disabled={!draft.trim()}>{t('submit')}</Button>
  </form>
{/if}

<style>
  .head { display: grid; gap: 2px; }
  small, p, .choices span { color: var(--muted); font-size: 13px; }
  ul { display: grid; grid-template-columns: minmax(0, 1fr); margin: 0; padding: 0; list-style: none; }
  li { display: grid; grid-template-columns: minmax(0, 11rem) minmax(0, 1fr) 3.4rem auto; align-items: center; gap: 14px; min-height: 40px; }
  .name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-weight: 600; }
  output { text-align: right; font-variant-numeric: tabular-nums; }
  .choices { display: flex; flex-wrap: wrap; align-items: center; gap: 6px; }
  .choices span { margin-right: 6px; }
  form { display: flex; align-items: flex-start; gap: 8px; }
  form :global(.field) { flex: 1; max-width: 420px; }
</style>
