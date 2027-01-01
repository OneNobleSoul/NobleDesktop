<script lang="ts">
  // A volume slider that is also its own label: the filled part of the pill is the volume.
  import Volume2 from '@lucide/svelte/icons/volume-2';
  import VolumeX from '@lucide/svelte/icons/volume-x';
  import type { Snippet } from 'svelte';

  interface Props {
    value: number;
    muted: boolean;
    name: string;
    muteLabel: string;
    large?: boolean;
    onvolume: (value: number) => void;
    onmute: () => void;
    icon?: Snippet;
  }
  let { value, muted, name, muteLabel, large = false, onvolume, onmute, icon }: Props = $props();

  const SEND_MS = 50;
  const HOLD_MS = 600;
  /** While the user drags, reports from the system must not move the slider. */
  let held = $state<number | null>(null);
  let sending: ReturnType<typeof setTimeout> | undefined;
  let release: ReturnType<typeof setTimeout> | undefined;
  const shown = $derived(held ?? Math.round(value * 100));

  function input(next: number): void {
    held = next;
    clearTimeout(release);
    release = setTimeout(() => (held = null), HOLD_MS);
    sending ??= setTimeout(() => {
      sending = undefined;
      if (held !== null) onvolume(held / 100);
    }, SEND_MS);
  }
  $effect(() => () => {
    clearTimeout(sending);
    clearTimeout(release);
  });
</script>

<div class={['level', { large, muted }]}>
  <i style:width="{shown}%"></i>
  <input type="range" min="0" max="100" value={shown} aria-label={name} oninput={(e) => input(e.currentTarget.valueAsNumber)} />
  <button type="button" aria-pressed={muted} aria-label={muteLabel} title={muteLabel} onclick={onmute}>
    {#if muted}<VolumeX />{:else if icon}{@render icon()}{:else}<Volume2 />{/if}
  </button>
  <span class="name">{name}</span>
  <span class="number">{shown}</span>
</div>

<style>
  .level { position: relative; flex: none; display: flex; align-items: center; gap: 10px; height: 38px; padding-right: 14px; border-radius: 12px; overflow: hidden; background: rgb(var(--text-rgb) / 0.08); }
  .large { height: 52px; border-radius: 15px; }
  i { position: absolute; inset: 0 auto 0 0; background: rgb(var(--accent-rgb) / 0.5); }
  .muted i { background: rgb(var(--text-rgb) / 0.14); }
  input { position: absolute; inset: 0; width: 100%; height: 100%; margin: 0; opacity: 0; cursor: ew-resize; }
  .level:has(input:focus-visible) { outline: 2px solid var(--accent); outline-offset: 2px; }
  button { position: relative; flex: none; display: grid; place-items: center; width: 38px; height: 100%; padding: 0; border: 0; background: none; }
  .large button { width: 50px; }
  button :global(:is(svg, img, span)) { width: 20px; height: 20px; }
  .name { position: relative; flex: 1; min-width: 0; pointer-events: none; font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .number { position: relative; pointer-events: none; font: 620 15px/1 var(--font-display); font-variant-numeric: tabular-nums; }
  .large .number { font-size: 22px; letter-spacing: -0.02em; }
  .muted :is(.name, .number) { color: var(--muted); }
</style>
