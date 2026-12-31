<script lang="ts">
  import ChevronRight from '@lucide/svelte/icons/chevron-right';
  import type { Component } from 'svelte';
  import IconButton from '$lib/components/IconButton.svelte';
  import Slider from '$lib/components/Slider.svelte';
  import { throttle, wheelVolume } from '../mixer/volume';

  interface Props {
    icon: Component;
    /** Visible name, for example of the device. */
    name: string;
    /** What the slider changes. */
    label: string;
    /** 0..1 */
    value: number;
    onvalue: (value: number) => void;
    mute?: { label: string; on: boolean; run: () => void };
    more: { label: string; run: () => void };
    /** Pause between two values while the slider moves. */
    every?: number;
  }
  let { icon: Icon, name, label, value, onvalue, mute, more, every = 40 }: Props = $props();

  // While the slider moves, answers of the system arrive late and must not pull it back.
  let own = $state<number | null>(null);
  let timer: ReturnType<typeof setTimeout> | undefined;
  // svelte-ignore state_referenced_locally
  const send = throttle((v: number) => onvalue(v), every);
  const shown = $derived(own ?? value);
  const percent = $derived(Math.round(shown * 100));

  function set(next: number): void {
    own = next;
    send(next);
    clearTimeout(timer);
    timer = setTimeout(() => (own = null), Math.max(500, every * 6));
  }
  $effect(() => () => clearTimeout(timer));
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  class={['level', { muted: mute?.on }]}
  onwheel={(e) => {
    e.preventDefault();
    set(wheelVolume(shown, e.deltaY));
  }}
  oncontextmenu={(e) => {
    e.preventDefault();
    more.run();
  }}
>
  <span class="icon">
    {#if mute}<IconButton label={mute.label} aria-pressed={mute.on} size={34} onclick={mute.run}><Icon /></IconButton>{:else}<Icon />{/if}
  </span>
  <span class="name" title={name}>{name}</span>
  <output>{percent}</output>
  <span class="slider"><Slider value={percent} min={0} max={100} {label} oninput={(v) => set(v / 100)} /></span>
  <span class="more"><IconButton label={more.label} size={28} onclick={more.run}><ChevronRight /></IconButton></span>
</div>

<style>
  .level { display: grid; grid-template: 'icon name value more' 19px 'icon slider slider more' 21px / 34px minmax(0, 1fr) auto 28px; column-gap: 10px; align-items: center; }
  .icon { grid-area: icon; display: grid; place-items: center; width: 34px; height: 34px; color: var(--muted); }
  .icon > :global(svg) { width: 19px; height: 19px; }
  .name { grid-area: name; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 13px; color: var(--muted); }
  output { grid-area: value; font-size: 13px; font-weight: 600; font-variant-numeric: tabular-nums; }
  .slider { grid-area: slider; display: flex; }
  /* A ring around the handle shows the focus better than a box around the whole track. */
  .slider :global(input:focus-visible) { outline: none; }
  .slider :global(input:focus-visible::-webkit-slider-thumb) { box-shadow: 0 0 0 3px rgb(var(--glass-base, var(--surface-rgb))), 0 0 0 5px var(--accent); }
  .muted :is(.slider, output) { opacity: 0.45; }
  .more { grid-area: more; opacity: 0.7; }
</style>
