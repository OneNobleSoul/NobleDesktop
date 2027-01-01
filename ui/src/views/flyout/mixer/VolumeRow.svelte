<script module lang="ts">
  /** A list that scrolls brings sliders below the pointer. For this long the wheel goes on scrolling there. */
  const SCROLL_MS = 400;
  let scrolledAt = -Infinity;
</script>

<script lang="ts">
  import Volume1 from '@lucide/svelte/icons/volume-1';
  import Volume2 from '@lucide/svelte/icons/volume-2';
  import VolumeX from '@lucide/svelte/icons/volume-x';
  import type { Snippet } from 'svelte';
  import IconButton from '$lib/components/IconButton.svelte';
  import Slider from '$lib/components/Slider.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import { throttle, wheelVolume } from './volume';

  interface Props {
    name: string;
    volume: number;
    muted: boolean;
    large?: boolean;
    icon?: Snippet;
    onvolume: (volume: number) => void;
    onmute: (muted: boolean) => void;
  }
  let { name, volume, muted, large = false, icon, onvolume, onmute }: Props = $props();
  const t = translator({ mute: ['{name} stumm schalten', 'Mute {name}'], unmute: ['{name} wieder anschalten', 'Unmute {name}'], volume: ['Lautstärke von {name}', 'Volume of {name}'] });

  // While the slider moves, answers of the system arrive late and must not pull it back.
  let own = $state<number | null>(null);
  let timer: ReturnType<typeof setTimeout> | undefined;
  const send = throttle((v: number) => onvolume(v), 40);
  const shown = $derived(own ?? volume);

  function set(value: number): void {
    own = value;
    send(value);
    if (muted && value > 0) onmute(false);
    clearTimeout(timer);
    timer = setTimeout(() => (own = null), 500);
  }
  $effect(() => () => clearTimeout(timer));

  function wheel(e: WheelEvent): void {
    if (!(e.target as Element).closest('.slider') || e.timeStamp - scrolledAt < SCROLL_MS) {
      scrolledAt = e.timeStamp;
      return;
    }
    e.preventDefault();
    set(wheelVolume(shown, e.deltaY));
  }
</script>

<div class={['row', { large, muted, bare: !icon }]} role="group" aria-label={name} onwheel={wheel}>
  {#if icon}<span class="icon">{@render icon()}</span>{/if}
  <span class="name">{name}</span>
  <output>{Math.round(shown * 100)}</output>
  <span class="slider"><Slider value={Math.round(shown * 100)} min={0} max={100} label={t('volume', { name })} oninput={(v) => set(v / 100)} /></span>
  <IconButton class="mute" label={t(muted ? 'unmute' : 'mute', { name })} aria-pressed={muted} size={large ? 36 : 30} onclick={() => onmute(!muted)}>
    {#if muted || shown === 0}<VolumeX />{:else if shown < 0.5}<Volume1 />{:else}<Volume2 />{/if}
  </IconButton>
</div>

<style>
  .row { display: grid; grid-template: 'icon name value mute' auto 'icon slider slider mute' 20px / 34px minmax(0, 1fr) auto auto; column-gap: 14px; align-items: center; padding: 8px 0; }
  .bare { grid-template: 'name value mute' auto 'slider slider mute' 26px / minmax(0, 1fr) auto auto; }
  .icon { grid-area: icon; }
  .name { grid-area: name; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-weight: 600; }
  output { grid-area: value; font-size: 13.5px; font-variant-numeric: tabular-nums; color: var(--muted); }
  .slider { grid-area: slider; display: flex; }
  /* A ring around the handle shows the focus better than a box around the whole track. */
  .slider :global(input:focus-visible) { outline: none; }
  .slider :global(input:focus-visible::-webkit-slider-thumb) { box-shadow: 0 0 0 3px rgb(var(--glass-base, var(--surface-rgb))), 0 0 0 5px var(--accent); }
  .row :global(.mute) { grid-area: mute; }
  .muted .slider, .muted .icon { opacity: 0.45; }
  .large .name { font: 650 21px/1.2 var(--font-display); }
  .large output { font: 650 21px/1.2 var(--font-display); color: var(--text); }
</style>
