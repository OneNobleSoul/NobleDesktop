<script lang="ts">
  // Shown when a hotkey opens a panel whose module is switched off.
  import Button from '$lib/components/Button.svelte';
  import { patch } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';

  interface Props { module: 'clipboard' | 'shelf' | 'mixer' | 'quick'; hide: () => void }
  let { module, hide }: Props = $props();
  const t = translator({
    clipboard: ['Der Verlauf ist ausgeschaltet', 'The history is switched off'],
    clipboardText: ['NobleDesktop merkt sich gerade nicht, was du kopierst.', 'NobleDesktop does not remember what you copy right now.'],
    shelf: ['Die Ablage ist ausgeschaltet', 'The shelf is switched off'],
    shelfText: ['Sie hält Dateien bereit, bis du sie woanders brauchst.', 'It holds files until you need them somewhere else.'],
    mixer: ['Der Mixer ist ausgeschaltet', 'The mixer is switched off'],
    mixerText: ['Mit ihm regelst du jedes Programm einzeln.', 'It adjusts the volume of every program on its own.'],
    quick: ['Die Schnelleinstellungen sind ausgeschaltet', 'The quick settings are switched off'],
    quickText: ['WLAN, Lautstärke, Helligkeit und Ausschalten an einem Ort.', 'Wi-Fi, volume, brightness and power in one place.'],
    enable: ['Einschalten', 'Switch on'],
    later: ['Nicht jetzt', 'Not now'],
  });
</script>

<div>
  <h2>{t(module)}</h2>
  <p>{t(`${module}Text`)}</p>
  <span>
    <Button variant="primary" onclick={() => patch({ modules: { [module]: true } })}>{t('enable')}</Button>
    <Button variant="ghost" onclick={hide}>{t('later')}</Button>
  </span>
</div>

<style>
  div { flex: 1; display: grid; align-content: center; justify-items: start; gap: 6px; min-height: 190px; padding: 24px 28px; }
  h2 { font: 650 21px/1.25 var(--font-display); }
  p { max-width: 38ch; color: var(--muted); }
  span { display: flex; gap: 6px; margin-top: 12px; }
</style>
