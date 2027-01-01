<script lang="ts">
  // The closed island: one thing at a time, just wide enough for it.
  import Bell from '@lucide/svelte/icons/bell';
  import MessageCircle from '@lucide/svelte/icons/message-circle';
  import AlarmClock from '@lucide/svelte/icons/alarm-clock';
  import CalendarClock from '@lucide/svelte/icons/calendar-clock';
  import EyeOff from '@lucide/svelte/icons/eye-off';
  import Mic from '@lucide/svelte/icons/mic';
  import MicOff from '@lucide/svelte/icons/mic-off';
  import { fade } from 'svelte/transition';
  import Glass from '$lib/glass/Glass.svelte';
  import { app } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import AppIcon from '$lib/tools/AppIcon.svelte';
  import type { CallState, FocusState } from '$lib/types';
  import { countdownText } from '$lib/widgets/data/time';
  import Record from '$lib/widgets/parts/Record.svelte';
  import Ring from '$lib/widgets/parts/Ring.svelte';
  import Bars from './Bars.svelte';
  import type { Frame } from './geometry';
  import type { Song } from '$lib/media/player.svelte';
  import type { Topic } from './topic';

  interface Props {
    topic: Topic;
    call: CallState;
    focus: FocusState;
    song: Song;
    /** Until the appointment that begins soon. */
    minutes: number;
    /** Discreet mode is on. */
    discreet: boolean;
    /** Milliseconds, moves on every second. */
    now: number;
    still: boolean;
    frame: Frame;
    /** Tells how wide the island is. */
    width: number;
    /** Width of the button at the right end, 0 without one. */
    button: number;
    onclick: (e: MouseEvent) => void;
    onjoin: (id: string) => void;
  }
  let { topic, call, focus, song, minutes, discreet, now, still, frame, width = $bindable(), button = $bindable(), onclick, onjoin }: Props = $props();

  const t = translator({
    open: ['Insel öffnen: {text}', 'Open the island: {text}'],
    call: ['Gespräch mit {name}', 'Call with {name}'],
    muted: ['Mikrofon ist stumm', 'Microphone is muted'],
    heard: ['Mikrofon ist an', 'Microphone is on'],
    work: ['Fokus', 'Focus'],
    break: ['Pause', 'Break'],
    longBreak: ['Lange Pause', 'Long break'],
    untitled: ['Ohne Titel', 'Untitled'],
    nameless: ['Termin ohne Titel', 'Appointment without a title'],
    soon: ['in {n} min', 'in {n} min'],
    begins: ['jetzt', 'now'],
    join: ['Beitreten', 'Join'],
    joinName: ['{title} beitreten mit {name}', 'Join {title} with {name}'],
    discreet: ['Diskret ist an', 'Discreet mode is on'],
  });
  const ICONS = { message: MessageCircle, notification: Bell, reminder: AlarmClock, appointment: CalendarClock };

  /** Lyrics change every few seconds. The island must not change its width that often. */
  const LYRICS_W = 340;
  const MAX_W = 380;
  /** Between the button and the right end. */
  const SIDE = 5;

  let content = $state(0);
  let joinWidth = $state(0);
  const media = $derived(song.media);
  const lyric = $derived(topic.kind === 'music' && song.line >= 0 ? song.lyrics.lines[song.line]?.text.trim() : '');
  const hasLyrics = $derived(topic.kind === 'music' && song.lyrics.lines.length > 0);
  const remaining = $derived(focus.running ? Math.max(0, focus.endsAt - now) : focus.remainingMs);
  const lasted = $derived(countdownText(Math.floor(Math.max(0, now - call.since) / 1000) * 1000));

  const event = $derived(topic.kind === 'event' ? topic.event : undefined);
  const title = $derived(event?.title || t('nameless'));
  const until = $derived(minutes ? t('soon', { n: minutes }) : t('begins'));
  const reserved = $derived(event?.joinName ? joinWidth + SIDE : 0);

  $effect(() => {
    button = reserved;
    return () => (button = 0);
  });
  $effect(() => {
    if (content) width = hasLyrics ? LYRICS_W : Math.min(MAX_W, Math.ceil(content));
  });

  const label = $derived.by(() => {
    const texts = {
      note: () => (topic.kind === 'note' ? [topic.note.title, topic.note.text] : []),
      call: () => [t('call', { name: call.name }), t(call.muted ? 'muted' : 'heard')],
      event: () => [title, until],
      focus: () => [t(focus.phase as 'work')],
      music: () => [media.title || t('untitled'), media.artist],
      discreet: () => [],
    }[topic.kind]();
    const text = [...texts, discreet ? t('discreet') : ''].filter(Boolean).join(', ');
    return topic.kind === 'note' ? text : t('open', { text });
  });
  const key = $derived(topic.kind === 'note' ? topic.note.subject : event ? event.id : topic.kind);
</script>

<div class="capsule" style:width="{width || content}px" style:height="{frame.h}px" style:--gap="{frame.gap}px">
  <Glass radius={Math.min(frame.h / 2, app.settings.appearance.surface.radius)}>
    {#key key}
      <span class={['row', topic.kind, { wide: hasLyrics }]} style:padding-right={reserved ? `${reserved + 10}px` : undefined} bind:offsetWidth={content} in:fade={{ duration: 180 }}>
        {#if topic.kind === 'call'}
          <AppIcon name={call.name} target={call.exe} size={22} />
          <b>{call.name}</b>
          <span class="time">{lasted}</span>
          <span class={['mic', { muted: call.muted }]}>{#if call.muted}<MicOff />{:else}<Mic />{/if}</span>
        {:else if topic.kind === 'note'}
          {const note = $derived(topic.note)}
          {const Icon = $derived(ICONS[note.kind])}
          {#if note.picture}<img src={note.picture} alt="" />{:else}<span class="glyph"><Icon /></span>{/if}
          <b>{note.title}</b>
          {#if note.text}<span class="quiet">{note.text}</span>{/if}
        {:else if topic.kind === 'event'}
          <span class="glyph"><CalendarClock /></span>
          <b>{title}</b>
          <span class="time soon">{until}</span>
        {:else if topic.kind === 'focus'}
          <span class="ring"><Ring value={focus.totalMs ? remaining / focus.totalMs : 1} width={16} color={focus.phase === 'work' ? undefined : 'var(--accent2)'} /></span>
          <b class="time">{countdownText(remaining)}</b>
          <span class="quiet">{focus.label || t(focus.phase as 'work')}</span>
        {:else if topic.kind === 'music'}
          <span class="cover">{#if media.art}<img src={media.art} alt="" />{:else}<Record seed={media.title + media.artist} />{/if}</span>
          {#if lyric}
            {#key song.line}<span class="lyric" in:fade={{ duration: 220 }}>{lyric}</span>{/key}
          {:else}
            <b>{media.title || t('untitled')}</b>
            {#if media.artist}<span class="quiet">{media.artist}</span>{/if}
          {/if}
          <Bars {still} />
        {/if}
        {#if discreet}<span class="discreet-sign"><EyeOff /></span>{/if}
      </span>
    {/key}
    <button type="button" aria-label={label} title={topic.kind === 'discreet' ? t('discreet') : undefined} {onclick}></button>
    {#if event?.joinName}
      <button type="button" class="join" style:right="{SIDE}px" bind:offsetWidth={joinWidth} title={event.joinHost} aria-label={t('joinName', { title, name: event.joinName })} onclick={() => onjoin(event.id)}>{t('join')}</button>
    {/if}
  </Glass>
  <!-- The gap up to the screen edge belongs to the island, so a pointer thrown there hits it. -->
  <button type="button" class="gap" tabindex="-1" aria-hidden="true" {onclick}></button>
</div>

<style>
  .capsule { position: relative; pointer-events: auto; transition: width 0.32s var(--ease); }
  .capsule > :global(.glass) { height: 100%; font-size: 13.5px; }
  .capsule > :global(.glass)::before { content: ''; position: absolute; inset: 0; background: rgb(var(--glass-base, var(--surface-rgb)) / calc((1 - var(--glass-opacity, 1)) * 0.6)); }
  .capsule > :global(.glass > .picture) { animation-duration: 0.15s; }
  .row { position: absolute; inset: 0 auto 0 50%; translate: -50% 0; display: flex; align-items: center; gap: 9px; width: max-content; max-width: 380px; padding: 0 16px 0 8px; white-space: nowrap; }
  .wide { width: 100%; }
  .focus { padding-left: 9px; }
  b { font-weight: 650; }
  b, .quiet, .lyric { min-width: 0; overflow: hidden; text-overflow: ellipsis; }
  .quiet { flex: 0 10 auto; color: var(--muted); }
  .note .quiet, .note b { max-width: 24ch; }
  .note .quiet { max-width: 34ch; }
  .lyric { flex: 1; font-weight: 550; }
  .wide > b { flex: 0 1 auto; }
  .wide > :global(.bars) { margin-left: auto; }
  .time { font-variant-numeric: tabular-nums; }
  .call .time, .soon { color: var(--muted); }
  .ring { width: 20px; }
  .cover { position: relative; flex: none; width: 24px; height: 24px; overflow: hidden; border-radius: min(7px, var(--radius)); }
  .cover img { display: block; width: 100%; height: 100%; object-fit: cover; }
  .row > img { width: 22px; height: 22px; border-radius: 6px; object-fit: contain; }
  .glyph { display: grid; place-items: center; flex: none; width: 24px; height: 24px; border-radius: min(8px, var(--radius)); background: var(--accent); color: var(--on-accent); }
  .glyph :global(svg) { width: 15px; height: 15px; }
  .mic { display: grid; place-items: center; width: 22px; height: 22px; margin-right: -5px; border-radius: min(8px, var(--radius)); color: var(--accent); }
  .mic :global(svg) { width: 16px; height: 16px; }
  .muted { background: var(--text); color: var(--bg); }
  .discreet-sign { display: grid; place-items: center; flex: none; margin-right: -4px; color: var(--muted); }
  .discreet-sign :global(svg) { width: 17px; height: 17px; }
  .discreet { padding: 0 14px; }
  .discreet .discreet-sign { margin: 0; color: var(--text); }
  button { position: absolute; z-index: 2; inset: 0; padding: 0; border: 0; border-radius: inherit; background: none; }
  button:hover { background: var(--hover); }
  button:focus-visible { outline-offset: -3px; }
  .join { z-index: 3; inset: 5px 5px 5px auto; padding: 0 12px; border-radius: max(0px, min(13px, var(--radius) - 5px)); background: var(--accent); color: var(--on-accent); font-size: 13px; font-weight: 650; white-space: nowrap; }
  .join:hover { background: color-mix(in srgb, var(--accent) 86%, var(--text)); }
  .join:focus-visible { outline-offset: 2px; }
  .gap { inset: calc(var(--gap) * -1) 0 100%; }
  .gap:hover { background: none; }
</style>
