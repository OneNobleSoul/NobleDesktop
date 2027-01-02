<script lang="ts">
  // Miniature of a desktop: wallpaper, widgets, dock and companion of one appearance.
  import type { Snippet } from 'svelte';
  import Companion from '$lib/companion/Companion.svelte';
  import { app } from '$lib/state/app.svelte';
  import { hasDock } from '$lib/tools/screens';
  import { styleString, themeVars } from '$lib/theme';
  import type { Appearance, ModuleId } from '$lib/types';
  import WidgetFrame from '$lib/widgets/WidgetFrame.svelte';
  import EffectLive from './EffectLive.svelte';
  import { contentZoom, toRect } from '../../desk/layout';
  import { companionSpot, deskArea, deskSize, primaryMonitor } from './layout';
  import { miniMaterial } from './material';
  import MiniDock from './MiniDock.svelte';
  import MiniWidget from './MiniWidget.svelte';
  import WallpaperFill from './WallpaperFill.svelte';

  interface Props {
    appearance: Appearance;
    /** Moves scene, effect and companion. Use it for one miniature at a time. */
    live?: boolean;
    /** Shows the real widgets with sample content instead of drawn stand-ins. */
    detailed?: boolean;
    /** Leaves out what the user has switched off. */
    respectModules?: boolean;
    /** Widget to point out. */
    marked?: string;
    children?: Snippet;
  }
  let { appearance: a, live = false, detailed = false, respectModules = false, marked, children }: Props = $props();

  let width = $state(0);
  const desk = $derived(deskSize(app.env));
  const area = $derived(deskArea(app.env));
  const scale = $derived(width / desk.width);
  const height = $derived(desk.height * scale);
  const has = (id: ModuleId) => !respectModules || app.settings.modules[id];
  const primary = $derived(primaryMonitor(app.env)?.index ?? 0);
  const dock = $derived(!respectModules || hasDock(app.settings, primary, app.env.monitors.length) ? a.dock : null);
  const pet = $derived(Math.round(96 * a.companion.size));
  const spot = $derived(companionSpot(dock, pet, desk));
  const skin = $derived(miniMaterial[a.surface.material]);
</script>

<div class="mini" bind:clientWidth={width} style="{styleString(themeVars(a))};aspect-ratio:{desk.width}/{desk.height}">
  <WallpaperFill wallpaper={a.wallpaper} palette={a.palette} {width} {height} {live} zoom={scale} />
  {#if width > 0}
    <div class="desk" aria-hidden="true" style:width="{desk.width}px" style:height="{desk.height}px" style:transform="scale({scale})">
      {#if has('widgets')}
        {#each a.widgets.filter((w) => w.monitor === primary) as w (w.id)}
          {const at = $derived(toRect(w, area))}
          <div class={['widget', { marked: w.id === marked }]} style:left="{at.x}px" style:top="{at.y}px" style:width="{at.w}px" style:height="{at.h}px">
            {#if detailed}
              <WidgetFrame widget={{ ...w, w: at.w, h: at.h }} zoom={contentZoom(area)} material={a.surface.material} radius={a.surface.radius} />
            {:else}
              <div class="plate" style:background={skin.background} style:box-shadow={skin.shadow}><MiniWidget kind={w.kind} w={at.w} h={at.h} /></div>
            {/if}
          </div>
        {/each}
      {/if}
      {#if dock}<MiniDock {dock} material={a.surface.material} apps={app.settings.dock.pinned.length} />{/if}
      {#if has('companion')}
        <div class="pet" style:left="{spot.left}px" style:top="{spot.top}px"><Companion skin={a.companion.skin} wear={a.companion.wear} size={pet} animated={live} /></div>
      {/if}
    </div>
    {#if live && a.effects.kind !== 'none' && has('effects')}<EffectLive effects={a.effects} color={a.palette.accent} />{/if}
  {/if}
  {@render children?.()}
</div>

<style>
  .mini { position: relative; width: 100%; overflow: hidden; background: var(--bg); color: var(--text); font-family: var(--font); contain: content; }
  .desk { position: absolute; left: 0; top: 0; transform-origin: 0 0; pointer-events: none; }
  .widget { position: absolute; }
  .widget, .plate { border-radius: var(--radius); }
  .plate { height: 100%; overflow: hidden; }
  .marked { outline: 6px solid var(--accent); outline-offset: 6px; }
  .pet { position: absolute; }
</style>
