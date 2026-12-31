<script lang="ts">
  // The open island: tabs at the left, the chosen one beside them.
  import ClipboardList from '@lucide/svelte/icons/clipboard-list';
  import Inbox from '@lucide/svelte/icons/inbox';
  import ListChecks from '@lucide/svelte/icons/list-checks';
  import Music2 from '@lucide/svelte/icons/music-2';
  import Phone from '@lucide/svelte/icons/phone';
  import Timer from '@lucide/svelte/icons/timer';
  import Volume2 from '@lucide/svelte/icons/volume-2';
  import type { Component } from 'svelte';
  import Glass from '$lib/glass/Glass.svelte';
  import { app } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import type { AudioState, CallState } from '$lib/types';
  import type { Live } from '$lib/widgets/data/live.svelte';
  import Kind from './Kind.svelte';
  import type { Song } from '$lib/media/player.svelte';
  import { step, type Tab } from './tabs';
  import Call from './tabs/Call.svelte';
  import Music from './tabs/Music.svelte';
  import Shelf from './tabs/Shelf.svelte';
  import Sound from './tabs/Sound.svelte';

  interface Props { tabs: Tab[]; tab: Tab; call: CallState; audio: Live<AudioState>; song: Song; now: number; onpick: (tab: Tab) => void }
  let { tabs, tab, call, audio, song, now, onpick }: Props = $props();

  const t = translator({
    label: ['Insel', 'Island'],
    call: ['Gespräch', 'Call'],
    music: ['Musik', 'Music'],
    sound: ['Ton', 'Sound'],
    focus: ['Fokus', 'Focus'],
    tasks: ['Aufgaben', 'Tasks'],
    clipboard: ['Zwischenablage', 'Clipboard'],
    shelf: ['Ablage', 'Shelf'],
  });
  const ICONS: Record<Tab, Component> = { call: Phone, music: Music2, sound: Volume2, focus: Timer, tasks: ListChecks, clipboard: ClipboardList, shelf: Inbox };

  let rail: HTMLElement;
  function key(e: KeyboardEvent): void {
    const next = step(tabs, tab, e.key);
    if (!next) return;
    e.preventDefault();
    onpick(next);
    rail.querySelectorAll('button')[tabs.indexOf(next)]?.focus();
  }
</script>

<Glass radius={Math.min(26, app.settings.appearance.surface.radius)}>
  <div class="panel">
    <div class="rail" role="tablist" aria-orientation="vertical" aria-label={t('label')} tabindex="-1" bind:this={rail} onkeydown={key}>
      {#each tabs as id (id)}
        {const Icon = $derived(ICONS[id])}
        <button type="button" role="tab" id="island-tab-{id}" aria-selected={id === tab} aria-controls="island-content" aria-label={t(id)} title={t(id)} tabindex={id === tab ? 0 : -1} onclick={() => onpick(id)}><Icon /></button>
      {/each}
    </div>
    <div class={['content', { padded: ['call', 'music', 'sound'].includes(tab) }]} role="tabpanel" id="island-content" aria-labelledby="island-tab-{tab}">
      {#key tab}
        <div class="page">
          {#if tab === 'call'}<Call state={call} {audio} {now} />
          {:else if tab === 'music'}<Music {song} />
          {:else if tab === 'sound'}<Sound {audio} />
          {:else if tab === 'tasks'}<Kind kind="tasks" config={{ show: 'today' }} />
          {:else if tab === 'shelf'}<Shelf />
          {:else}<Kind kind={tab} />{/if}
        </div>
      {/key}
    </div>
  </div>
</Glass>

<style>
  /* The windows below must not shine through while the picture of the wallpaper appears. */
  :global(.glass > .picture:has(~ .panel)) { animation: none; }
  .panel { display: flex; height: 100%; font-size: 14px; line-height: 1.4; }
  .panel::before { content: ''; position: absolute; z-index: -1; inset: 0; background: rgb(var(--glass-base, var(--surface-rgb)) / calc((1 - var(--glass-opacity, 1)) * 0.7)); }
  .rail { flex: none; display: flex; flex-direction: column; justify-content: center; gap: 2px; padding: 0 8px; border-right: 1px solid var(--line); }
  .rail button { display: grid; place-items: center; width: 38px; height: 38px; padding: 0; border: 0; border-radius: min(12px, var(--radius)); background: none; color: var(--muted); transition: background 0.15s, color 0.15s; }
  .rail button:not([aria-selected='true']):hover { background: var(--hover); color: var(--text); }
  .rail button :global(svg) { width: 19px; height: 19px; }
  .rail [aria-selected='true'] { background: rgb(var(--accent-rgb) / 0.2); color: var(--accent); }
  .content { flex: 1; min-width: 0; }
  .padded { padding: 20px 22px; }
  .page { display: flex; flex-direction: column; height: 100%; animation: arrive 0.22s var(--ease); }
  .page > :global(*) { flex: 1; min-height: 0; }
  @keyframes arrive { from { opacity: 0; transform: translateY(6px); } }
</style>
