<script lang="ts">
  // Menu of the animal. Its window never gets the focus, so it is made for the mouse alone
  // and the overlay closes it.
  import { untrack, type Component } from 'svelte';
  import Check from '@lucide/svelte/icons/check';
  import CircleOff from '@lucide/svelte/icons/circle-off';
  import Cookie from '@lucide/svelte/icons/cookie';
  import Crosshair from '@lucide/svelte/icons/crosshair';
  import Monitor from '@lucide/svelte/icons/monitor';
  import Moon from '@lucide/svelte/icons/moon';
  import Rat from '@lucide/svelte/icons/rat';
  import Settings from '@lucide/svelte/icons/settings-2';
  import Sun from '@lucide/svelte/icons/sun';
  import Volleyball from '@lucide/svelte/icons/volleyball';
  import { games } from '$lib/companion/wear/names';
  import { local, translator } from '$lib/state/i18n.svelte';
  import type { CompanionAct, CompanionToy, Rect } from '$lib/types';
  import { EDGE, menuSpot } from './menu-place';

  interface Props {
    /** The animal or its ball. */
    at: Rect;
    /** Size of the window. */
    width: number;
    height: number;
    name: string;
    asleep: boolean;
    /** What is thrown for it. */
    toy: CompanionToy;
    /** What lies on the screen already. */
    there: CompanionToy | undefined;
    laser: boolean;
    /** The monitors it can go to. */
    monitors: { index: number; label: string }[];
    /** Two animals go there together. */
    both: boolean;
    onact: (act: CompanionAct) => void;
    onsend: (monitor: number) => void;
    onsettings: () => void;
    /** Place on the screen while the menu is open. */
    rect?: Rect;
  }
  let { at, width, height, name, asleep, toy, there, laser, monitors, both, onact, onsend, onsettings, rect = $bindable() }: Props = $props();

  const t = translator({
    treat: ['Leckerli geben', 'Give a treat'],
    laser: ['Laserpointer', 'Laser pointer'],
    sleep: ['Schlafen legen', 'Take a nap'],
    wake: ['Aufwecken', 'Wake up'],
    send: ['Auf {name} schicken', 'Send to {name}'],
    sendBoth: ['Beide auf {name} schicken', 'Send both to {name}'],
    settings: ['Einstellungen', 'Settings'],
  });

  let w = $state(0);
  let h = $state(0);
  // The animal goes on moving. The menu stays, so no entry slips away under the pointer.
  const anchor = untrack(() => at);
  const withAway = untrack(() => there);
  const spot = $derived(menuSpot(anchor, w, h, width, height));
  $effect(() => {
    rect = w > 0 ? { x: spot.x, y: spot.y, w, h } : undefined;
  });
  $effect(() => () => (rect = undefined));
</script>

{#snippet row(Icon: Component, label: string, run: () => void, checked?: boolean, name?: string)}
  {const [before, after] = $derived(name === undefined ? [label] : label.split('{name}'))}
  <button type="button" role={checked === undefined ? 'menuitem' : 'menuitemcheckbox'} aria-checked={checked} onclick={run}>
    <span class="mark"><Icon /></span>
    <span class="label">{before}{#if name !== undefined}<span class="name">{name}</span>{after}{/if}</span>
    {#if checked}<span class="mark on"><Check /></span>{/if}
  </button>
{/snippet}

<div
  class={['menu', { ready: w > 0 }]}
  role="menu"
  aria-label={name}
  tabindex="-1"
  style:transform="translate({spot.x}px, {spot.y}px)"
  style:max-height="{height - 2 * EDGE}px"
  bind:offsetWidth={w}
  bind:offsetHeight={h}
  oncontextmenu={(e) => e.preventDefault()}
>
  <p>{name}</p>
  {@render row(toy === 'mouse' ? Rat : Volleyball, local(games[toy].play), () => onact('ball'))}
  {#if withAway}{@render row(CircleOff, local(games[withAway].away), () => onact('putAway'))}{/if}
  {@render row(Cookie, t('treat'), () => onact('treat'))}
  {@render row(Crosshair, t('laser'), () => onact('laser'), laser)}
  <hr />
  {@render row(asleep ? Sun : Moon, t(asleep ? 'wake' : 'sleep'), () => onact('nap'))}
  {#each monitors as m (m.index)}{@render row(Monitor, t(both ? 'sendBoth' : 'send'), () => onsend(m.index), undefined, m.label)}{/each}
  <hr />
  {@render row(Settings, t('settings'), onsettings)}
</div>

<style>
  .menu {
    position: absolute; left: 0; top: 0; width: max-content; min-width: 196px; max-width: 320px; overflow-y: auto; padding: 6px; visibility: hidden; pointer-events: auto;
    border-radius: min(var(--radius), 14px); background: var(--surface); color: var(--text); outline: none;
    box-shadow: 0 0 0 1px var(--line), 0 10px 28px rgb(0 0 0 / 0.34);
  }
  .ready { visibility: visible; animation: open 0.16s var(--ease); }
  p { padding: 6px 10px 4px; color: var(--muted); font-size: 12.5px; font-weight: 600; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  hr { height: 1px; margin: 5px 10px; border: 0; background: var(--line); }
  button { display: flex; align-items: center; gap: 10px; width: 100%; height: 32px; padding: 0 12px 0 10px; border: 0; border-radius: min(var(--radius), 9px); background: transparent; font-size: 13.5px; font-weight: 500; text-align: left; }
  button:hover { background: var(--hover); }
  button:active { background: var(--press); }
  .mark { display: grid; place-items: center; flex: none; width: 16px; }
  .mark :global(svg) { width: 15px; height: 15px; }
  .on { color: var(--accent); }
  .label { display: flex; flex: 1; min-width: 0; white-space: pre; }
  /* Only the name gets shorter, so what happens stays readable. */
  .name { overflow: hidden; text-overflow: ellipsis; }
  @keyframes open { from { opacity: 0; } }
</style>
