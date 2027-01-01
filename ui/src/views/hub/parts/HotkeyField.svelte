<script lang="ts">
  // One hotkey as a settings row. A click records the next combination.
  import TriangleAlert from '@lucide/svelte/icons/triangle-alert';
  import X from '@lucide/svelte/icons/x';
  import Button from '$lib/components/Button.svelte';
  import Field from '$lib/components/Field.svelte';
  import IconButton from '$lib/components/IconButton.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { translator } from '$lib/state/i18n.svelte';
  import { hotkeyFrom, hotkeyProblem } from '../pages/settings/hotkeys';
  import Keys from './Keys.svelte';

  interface Props {
    label: string;
    hint?: string;
    /** Such as `Ctrl+Alt+1`, or empty. */
    value: string;
    /** Another program holds the combination. */
    taken?: boolean;
    /** Name of what uses a combination already, or null. */
    usedBy: (keys: string) => string | null;
    onchange: (value: string) => void;
  }
  let { label, hint = '', value, taken = false, usedBy, onchange }: Props = $props();

  const t = translator({
    record: ['Tasten drücken', 'Press keys'], unset: ['Nicht belegt', 'Not set'], change: ['{name}: Kürzel ändern', '{name}: change hotkey'], clear: ['{name}: Kürzel entfernen', '{name}: remove hotkey'],
    modifier: ['Nimm Strg oder Alt dazu, sonst fehlt dir die Taste beim Schreiben.', 'Add Ctrl or Alt, otherwise you lose the key for typing.'],
    windows: ['Das braucht Windows oder fast jedes Programm selbst.', 'Windows or almost every program needs this one.'],
    used: ['Schon belegt durch „{name}“.', 'Already used by “{name}”.'],
    taken: ['Von einem anderen Programm belegt, wirkt gerade nicht.', 'Taken by another program, does nothing right now.'], changeTaken: ['{name}: von einem anderen Programm belegt, Kürzel ändern', '{name}: taken by another program, change hotkey'],
    cancel: ['Esc bricht ab.', 'Esc cancels.'],
  });

  let recording = $state(false);
  let message = $state('');

  // Otherwise a combination that is in use would run its action instead of arriving here.
  $effect(() => {
    if (!recording) return;
    void attempt(() => call('hotkeys_pause', { on: true }));
    return () => void attempt(() => call('hotkeys_pause', { on: false }));
  });

  function press(e: KeyboardEvent): void {
    if (!recording) return;
    if (e.key === 'Tab' && !e.ctrlKey && !e.altKey) return void (recording = false);
    e.preventDefault();
    e.stopPropagation();
    if (e.key === 'Escape') return void (recording = false);
    const keys = hotkeyFrom(e);
    if (!keys) return;
    const problem = hotkeyProblem(keys, usedBy);
    if (problem) return void (message = typeof problem === 'string' ? t(problem) : t('used', { name: problem.usedBy }));
    recording = false;
    if (keys !== value) onchange(keys);
  }
</script>

<svelte:window onkeydowncapture={press} />

<Field {label} hint={recording ? message || t('cancel') : taken ? t('taken') : hint}>
  {#if taken}<TriangleAlert class="taken-icon" aria-hidden="true" />{/if}
  <Button
    aria-label={t(taken ? 'changeTaken' : 'change', { name: label })}
    aria-pressed={recording}
    variant={recording ? 'primary' : 'ghost'}
    onclick={() => {
      recording = !recording;
      message = '';
    }}
    onblur={() => (recording = false)}
  >
    {#if recording}{t('record')}{:else if value}<Keys keys={value} />{:else}{t('unset')}{/if}
  </Button>
  <IconButton label={t('clear', { name: label })} disabled={!value} onclick={() => onchange('')}><X /></IconButton>
</Field>

<style>
  :global(.taken-icon) { flex: none; width: 18px; height: 18px; color: var(--warn); }
</style>
