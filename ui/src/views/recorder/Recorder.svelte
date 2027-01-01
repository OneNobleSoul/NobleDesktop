<script lang="ts">
  import Check from '@lucide/svelte/icons/check';
  import FolderOpen from '@lucide/svelte/icons/folder-open';
  import Mic from '@lucide/svelte/icons/mic';
  import MicOff from '@lucide/svelte/icons/mic-off';
  import Pause from '@lucide/svelte/icons/pause';
  import Play from '@lucide/svelte/icons/play';
  import Square from '@lucide/svelte/icons/square';
  import Trash from '@lucide/svelte/icons/trash-2';
  import Volume2 from '@lucide/svelte/icons/volume-2';
  import VolumeX from '@lucide/svelte/icons/volume-x';
  import X from '@lucide/svelte/icons/x';
  import Button from '$lib/components/Button.svelte';
  import IconButton from '$lib/components/IconButton.svelte';
  import Segmented from '$lib/components/Segmented.svelte';
  import Toaster from '$lib/components/Toaster.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import Glass from '$lib/glass/Glass.svelte';
  import { call, isTauri } from '$lib/ipc';
  import { app, patch } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import { live } from '$lib/tools/live';
  import { clockText } from './formats';
  import { RecorderSession } from './session.svelte';

  const t = translator({
    bar: ['Bildschirmaufnahme', 'Screen recording'],
    start: ['Aufnehmen', 'Record'],
    systemOn: ['Ton des PCs wird aufgenommen', 'Sound of the PC is recorded'],
    systemOff: ['Ohne Ton des PCs', 'Without sound of the PC'],
    micOn: ['Mikrofon wird aufgenommen', 'Microphone is recorded'],
    micOff: ['Ohne Mikrofon', 'Without microphone'],
    fps: ['Bilder pro Sekunde', 'Frames per second'],
    close: ['Schließen', 'Close'],
    choosing: ['Wähle aus, was du aufnehmen willst', 'Choose what to record'],
    soon: ['Gleich geht es los', 'Starting in a moment'],
    cancel: ['Abbrechen', 'Cancel'],
    pause: ['Pause', 'Pause'],
    resume: ['Weiter aufnehmen', 'Resume recording'],
    stop: ['Fertig', 'Finish'],
    discard: ['Verwerfen', 'Discard'],
    ask: ['Aufnahme verwerfen?', 'Discard recording?'],
    keep: ['Behalten', 'Keep'],
    paused: ['Angehalten', 'Paused'],
    noMic: ['ohne Mikrofon', 'no microphone'],
    saving: ['Wird gespeichert', 'Saving'],
    saved: ['Gespeichert', 'Saved'],
    reveal: ['Im Ordner zeigen', 'Show in folder'],
    again: ['Neue Aufnahme', 'New recording'],
    unsupported: ['Dieses System kann den Bildschirm nicht aufnehmen.', 'This system cannot record the screen.'],
    capture: ['Die Aufnahme wurde vom System beendet.', 'The system ended the recording.'],
    write: ['Die Datei ließ sich nicht schreiben. Prüfe den Speicherplatz.', 'The file could not be written. Check the free disk space.'],
    slow: ['Der Datenträger ist zu langsam für diese Aufnahme.', 'The disk is too slow for this recording.'],
    partial: ['Der Anfang ist gespeichert.', 'The beginning is saved.'],
    discreet: ['Diskret ist an. Fenster von NobleDesktop fehlen in der Aufnahme.', 'Discreet mode is on. NobleDesktop windows are missing in the recording.'],
  });

  const session = new RecorderSession();
  const options = $derived(app.settings.recorder);
  const rates = $derived([...new Set([30, 60, options.fps])].sort((a, b) => a - b));
  const file = $derived(session.path.split(/[\\/]/).pop() ?? '');
  let asking = $state(false);
  let isDiscreet = $state(false);
  let box = $state<HTMLElement>();
  let size = $state({ width: 0, height: 0 });
  let area = $state({ width: 0, height: 0 });

  $effect(() => () => session.destroy());
  $effect(() => live('discreet', () => call('discreet_state'), ({ status }) => (isDiscreet = status === 'on' || status === 'partly')));
  $effect(() => {
    if (!box || !size.width || !area.width) return;
    const { left, top } = box.getBoundingClientRect();
    void attempt(() => call('set_hit_regions', { regions: [{ x: left, y: top, w: size.width, h: size.height }] }));
  });

  const start = () => void session.start({ fps: options.fps, systemAudio: options.systemAudio, microphone: options.microphone });
  const close = () => void attempt(async () => (await import('@tauri-apps/api/window')).getCurrentWindow().close());
  function discard(): void {
    asking = false;
    void session.discard();
  }
  function keys(e: KeyboardEvent): void {
    if (e.key !== 'Escape') return;
    if (asking) asking = false;
    else if (session.phase === 'countdown') void session.discard();
    else if (isTauri && ['idle', 'saved', 'failed'].includes(session.phase)) close();
  }
</script>

<svelte:window onkeydown={keys} />

{#snippet closeButton()}
  {#if isTauri}<IconButton label={t('close')} onclick={close}><X /></IconButton>{/if}
{/snippet}

<main bind:clientWidth={null, (w) => (area.width = w ?? 0)} bind:clientHeight={null, (h) => (area.height = h ?? 0)}>
  <div class="box" bind:this={box} bind:offsetWidth={null, (w) => (size.width = w ?? 0)} bind:offsetHeight={null, (h) => (size.height = h ?? 0)} role="toolbar" aria-label={t('bar')} tabindex="-1">
    <Glass radius={Math.min(app.settings.appearance.surface.radius, 20)}>
      <div class="bar" data-tauri-drag-region>
        {#if session.phase === 'idle' || session.phase === 'choosing'}
          <IconButton label={t(options.systemAudio ? 'systemOn' : 'systemOff')} size={38} active={options.systemAudio} aria-pressed={options.systemAudio} onclick={() => patch({ recorder: { systemAudio: !options.systemAudio } })}>
            {#if options.systemAudio}<Volume2 />{:else}<VolumeX />{/if}
          </IconButton>
          <IconButton label={t(options.microphone ? 'micOn' : 'micOff')} size={38} active={options.microphone} aria-pressed={options.microphone} onclick={() => patch({ recorder: { microphone: !options.microphone } })}>
            {#if options.microphone}<Mic />{:else}<MicOff />{/if}
          </IconButton>
          <Segmented label={t('fps')} value={String(options.fps)} options={rates.map((r) => ({ value: String(r), label: String(r) }))} onchange={(v) => patch({ recorder: { fps: Number(v) } })} />
          {#if session.phase === 'choosing'}<p class="grow" role="status">{t('choosing')}</p>
          {:else}<Button class="record" onclick={start}><i></i>{t('start')}</Button>{/if}
          {@render closeButton()}
        {:else if session.phase === 'countdown'}
          {#key session.count}<b class="count" aria-live="assertive">{session.count}</b>{/key}
          <p class="grow">{t('soon')}</p>
          <Button onclick={() => void session.discard()}>{t('cancel')}</Button>
        {:else if asking}
          <p class="grow">{t('ask')}</p>
          <Button onclick={() => (asking = false)}>{t('keep')}</Button>
          <Button variant="danger" onclick={discard}>{t('discard')}</Button>
        {:else if session.phase === 'recording' || session.phase === 'paused'}
          <i class={{ live: session.phase === 'recording' }}></i>
          <span class="time" data-tauri-drag-region>
            <b role="timer">{clockText(session.elapsed)}</b>
            {#if session.phase === 'paused'}<small>{t('paused')}</small>{:else if session.mute}<small>{t('noMic')}</small>{/if}
          </span>
          <IconButton label={t('discard')} size={38} onclick={() => (asking = true)}><Trash /></IconButton>
          <IconButton label={t(session.phase === 'paused' ? 'resume' : 'pause')} size={38} onclick={() => session.togglePause()}>
            {#if session.phase === 'paused'}<Play />{:else}<Pause />{/if}
          </IconButton>
          <Button variant="primary" onclick={() => void session.stop()}><Square />{t('stop')}</Button>
        {:else if session.phase === 'saving'}
          <span class="spin" aria-hidden="true"></span>
          <p class="grow" role="status">{t('saving')}</p>
        {:else if session.phase === 'saved'}
          <span class="done"><Check /></span>
          <span class="file" role="status"><b>{t('saved')}</b><small title={session.path}>{file}</small></span>
          <Button variant="primary" onclick={() => void attempt(() => call('reveal_path', { path: session.path }))}><FolderOpen />{t('reveal')}</Button>
          <Button onclick={() => session.reset()}>{t('again')}</Button>
          {@render closeButton()}
        {:else if session.problem}
          <p class="grow error" role="alert" title={session.problem.detail}>{t(session.problem.kind)}{#if session.path} {t('partial')}{/if}</p>
          {#if session.path}<Button onclick={() => void attempt(() => call('reveal_path', { path: session.path }))}>{t('reveal')}</Button>{/if}
          {#if session.problem.kind !== 'unsupported'}<Button variant="primary" onclick={() => session.reset()}>{t('again')}</Button>{/if}
          {@render closeButton()}
        {/if}
      </div>
      {#if isDiscreet && ['idle', 'choosing', 'countdown'].includes(session.phase)}<small class="discreet">{t('discreet')}</small>{/if}
    </Glass>
  </div>
  <Toaster />
</main>

<style>
  main { position: absolute; inset: 0; display: grid; place-items: center; padding: 10px; overflow: hidden; }
  .box { max-width: 100%; }
  .bar { display: flex; align-items: center; gap: 8px; height: 60px; min-width: 380px; padding: 0 12px; }
  p { font-weight: 550; }
  .grow, .file { flex: 1; min-width: 0; padding: 0 8px; }
  .error { max-width: 44ch; line-height: 1.3; }
  i { flex: none; width: 12px; height: 12px; border-radius: 6px; background: #ef4a5f; opacity: 0.5; }
  .bar :global(.record) { flex: 1; min-width: 132px; margin-left: 6px; }
  .bar :global(.record i), .live { opacity: 1; }
  .bar > i { margin-left: 8px; }
  .live { animation: breathe 2s ease-in-out infinite; }
  .time { flex: 1; display: flex; align-items: baseline; gap: 10px; padding: 0 14px 0 6px; white-space: nowrap; }
  .time b { font: 650 24px/1 var(--font-display); font-variant-numeric: tabular-nums; pointer-events: none; }
  small { color: var(--muted); font-size: 13px; }
  .discreet { display: block; width: 0; min-width: 100%; padding: 0 18px 12px; text-wrap: pretty; }
  .count { width: 44px; text-align: center; font: 700 34px/1 var(--font-display); color: var(--accent); animation: pop 0.5s var(--ease); }
  .file { display: grid; max-width: 230px; line-height: 1.3; }
  .file small { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .done { display: grid; place-items: center; flex: none; width: 30px; height: 30px; margin-left: 4px; border-radius: 15px; background: var(--accent); color: var(--on-accent); }
  .done :global(svg) { width: 17px; height: 17px; stroke-width: 2.6; }
  .spin { width: 20px; height: 20px; margin-left: 8px; border: 2.5px solid var(--line); border-top-color: var(--accent); border-radius: 50%; animation: turn 0.8s linear infinite; }
  @keyframes breathe { 50% { opacity: 0.45; } }
  @keyframes pop { from { transform: scale(1.5); opacity: 0; } }
  @keyframes turn { to { transform: rotate(1turn); } }
</style>
