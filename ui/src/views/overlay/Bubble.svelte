<script lang="ts">
  // Speech bubble of the companion. Solid on purpose: it floats above any window and has to be readable.
  import Button from '$lib/components/Button.svelte';
  import { call } from '$lib/ipc';
  import { attempt } from '$lib/components/toast.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import type { Spot } from './place';
  import type { Speech } from './speech.svelte';

  interface Props {
    speech: Speech;
    spot: Spot;
    onclose: () => void;
    width?: number;
    height?: number;
  }
  let { speech, spot, onclose, width = $bindable(0), height = $bindable(0) }: Props = $props();

  const t = translator({
    nudge: ['{match} ist offen. Wolltest du nicht arbeiten?', '{match} is open. Weren’t you going to work?'],
    closeTab: ['Du bist bei {match}. In {time} schließe ich den Tab.', 'You are on {match}. I will close the tab in {time}.'],
    minimize: ['Du bist bei {match}. In {time} lege ich das Fenster weg.', 'You are on {match}. I will put the window away in {time}.'],
    second: ['einer Sekunde', 'one second'],
    seconds: ['{n} Sekunden', '{n} seconds'],
    more: ['Noch 5 Minuten', '5 more minutes'],
    agree: ['Du hast recht', 'You’re right'],
    reminder: ['Du wolltest daran denken:', 'You wanted to remember:'],
    done: ['Danke', 'Thanks'],
    oneMessage: ['Eine neue Nachricht in {name}', 'One new message in {name}'],
    messages: ['{n} neue Nachrichten in {name}', '{n} new messages in {name}'],
    open: ['Öffnen', 'Open'],
    later: ['Später', 'Later'],
    close: ['Sprechblase schließen', 'Close speech bubble'],
  });

  let now = $state(Date.now());
  $effect(() => {
    if (speech.kind !== 'guard') return;
    now = Date.now();
    const timer = setInterval(() => (now = Date.now()), 500);
    return () => clearInterval(timer);
  });
  const time = $derived.by(() => {
    const n = speech.kind === 'guard' ? Math.max(1, Math.ceil((speech.endsAt - now) / 1000)) : 1;
    return n === 1 ? t('second') : t('seconds', { n });
  });

  /** 0 minutes is "you're right": the guard waits a moment, so the page can be closed by hand. */
  async function dismiss(minutes: number): Promise<void> {
    if (await attempt(async () => (await call('guard_dismiss', { minutes }), true))) onclose();
  }
  async function openMessages(id: string): Promise<void> {
    onclose();
    await attempt(() => call('messages_open', { id }));
  }
</script>

<div
  class={['bubble', spot.side]}
  style:transform="translate({spot.x}px, {spot.y}px)"
  style:--tip="{spot.tip}px"
  bind:clientWidth={width}
  bind:clientHeight={height}
  role={speech.kind === 'guard' ? 'alert' : 'status'}
>
  <div class="card">
    {#if speech.kind === 'say'}
      <button class="plain" onclick={onclose} aria-label="{speech.text} {t('close')}">{speech.text}</button>
    {:else if speech.kind === 'guard'}
      <p>{t(speech.warning.action, { match: speech.warning.match, time })}</p>
      <div class="actions">
        <Button size="sm" variant="primary" onclick={() => dismiss(0)}>{t('agree')}</Button>
        <Button size="sm" onclick={() => dismiss(5)}>{t('more')}</Button>
      </div>
      {#key speech.endsAt}<span class="time" style:animation-duration="{Math.max(0, speech.endsAt - Date.now())}ms"></span>{/key}
    {:else if speech.kind === 'reminder'}
      <p class="quiet">{t('reminder')}</p>
      <p class="main">{speech.text}</p>
      <div class="actions"><Button size="sm" variant="primary" onclick={onclose}>{t('done')}</Button></div>
    {:else}
      <p>{speech.service.count === 1 ? t('oneMessage', { name: speech.service.name }) : t('messages', { n: speech.service.count, name: speech.service.name })}</p>
      <div class="actions">
        <Button size="sm" variant="primary" onclick={() => openMessages(speech.service.id)}>{t('open')}</Button>
        <Button size="sm" variant="ghost" onclick={onclose}>{t('later')}</Button>
      </div>
    {/if}
  </div>
</div>

<style>
  .bubble {
    position: absolute;
    left: 0;
    top: 0;
    width: max-content;
    max-width: 300px;
    pointer-events: auto;
    /* The first one is a hairline that also runs around the tip, for dark on dark. */
    filter: drop-shadow(0 0 0.6px rgb(var(--text-rgb) / 0.55)) drop-shadow(0 1px 1px rgb(0 0 0 / 0.22)) drop-shadow(0 8px 20px rgb(0 0 0 / 0.28));
  }
  .bubble::after {
    content: '';
    position: absolute;
    width: 14px;
    height: 14px;
    border-radius: 3px;
    background: var(--surface);
    transform: rotate(45deg);
  }
  .alone::after { display: none; }
  .above::after { left: calc(var(--tip) - 7px); bottom: -5px; }
  .right::after { left: -5px; top: calc(var(--tip) - 7px); }
  .left::after { right: -5px; top: calc(var(--tip) - 7px); }
  .card {
    position: relative;
    z-index: 1;
    overflow: hidden;
    padding: 12px 15px;
    border-radius: min(var(--radius), 18px);
    background: var(--surface);
    color: var(--text);
    font-size: 15px;
    line-height: 1.4;
    text-wrap: pretty;
    overflow-wrap: anywhere;
    animation: pop 0.28s var(--ease);
  }
  .above .card { transform-origin: var(--tip) 100%; }
  .right .card { transform-origin: 0 var(--tip); }
  .left .card { transform-origin: 100% var(--tip); }
  .plain { display: block; margin: -12px -15px; padding: 12px 15px; border: 0; background: none; text-align: start; line-height: inherit; }
  .quiet { color: var(--muted); font-size: 13px; }
  .main { font-weight: 600; }
  .actions { display: flex; flex-wrap: wrap; gap: 6px; margin-top: 10px; }
  .time {
    position: absolute;
    inset: auto 0 0;
    height: 3px;
    background: var(--accent);
    transform-origin: 0 50%;
    animation: run-out linear forwards;
  }
  @keyframes pop { from { opacity: 0; transform: scale(0.8); } }
  @keyframes run-out { to { transform: scaleX(0); } }
</style>
