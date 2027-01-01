<script lang="ts">
  // Leaving our own windows out of recordings and shared screens: by hand, during calls, a picture of what
  // others see, and what stays visible. Promises nothing beyond that.
  import Field from '$lib/components/Field.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { app, patch } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import { live } from '$lib/tools/live';
  import type { DiscreetState } from '$lib/types';
  import Section from '../../parts/Section.svelte';

  const t = translator({
    title: ['Diskret-Modus', 'Discreet mode'],
    hint: ['Nimmt NobleDesktop aus Bildschirmaufnahmen und geteilten Bildschirmen heraus. Wer neben dir sitzt, sieht weiter alles.', 'Leaves NobleDesktop out of recordings and shared screens. Someone next to you still sees everything.'],
    on: ['Diskret-Modus einschalten', 'Switch on discreet mode'], old: ['Braucht Windows 10 ab Version 2004.', 'Needs Windows 10 version 2004 or later.'],
    partly: ['Nicht alles ist ausgeblendet.', 'Not everything is left out.'], unproven: ['Auf deiner Windows-Version klappt das nicht immer.', 'On your version of Windows this does not always work.'],
    auto: ['Automatisch im Anruf', 'Automatically during calls'],
    autoHint: ['Schaltet sich ein, sobald ein anderes Programm dein Mikrofon nutzt. Eine Bildschirmfreigabe ohne Mikrofon wird nicht erkannt.', 'Turns on as soon as another program uses your microphone. Sharing your screen without a microphone is not noticed.'],
  });

  let now = $state.raw<DiscreetState | null>(null);
  $effect(() => live('discreet', () => call('discreet_state'), (next) => (now = next)));

  const isOld = $derived(now?.status === 'unsupported');
  const isOn = $derived(now?.status === 'on' || now?.status === 'partly');
  const remark = $derived(isOld ? t('old') : now?.status === 'partly' ? t('partly') : now?.proven === false ? t('unproven') : '');

  async function set(on: boolean): Promise<void> {
    now = (await attempt(() => call('discreet_set', { on }))) ?? now;
  }
</script>

<Section title={t('title')} hint={t('hint')} id="discreet">
  <div>
    <Field label={t('on')} hint={remark}><Toggle checked={isOn} label={t('on')} disabled={!now || isOld} onchange={(on) => void set(on)} /></Field>
    <Field label={t('auto')} hint={t('autoHint')}><Toggle checked={app.settings.discreet.auto} label={t('auto')} disabled={!now || isOld} onchange={(auto) => patch({ discreet: { auto } })} /></Field>
  </div>
</Section>
