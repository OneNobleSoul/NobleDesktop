<script lang="ts">
  // The screens with the windows of a workspace, small.
  import { app } from '$lib/state/app.svelte';
  import type { MonitorInfo, WorkspaceEntry } from '$lib/types';
  import EntryIcon from './EntryIcon.svelte';
  import { monitorAt, monitorRefs } from './layout';

  interface Props { entries: WorkspaceEntry[]; width: number; height: number }
  let { entries, width, height }: Props = $props();

  const FALLBACK = { index: 0, name: '', x: 0, y: 0, width: 1920, height: 1080, scale: 1, primary: true, workX: 0, workY: 0, workWidth: 1920, workHeight: 1080 } satisfies MonitorInfo;
  const monitors = $derived(app.env.monitors.length ? app.env.monitors : [FALLBACK]);
  const refs = $derived(monitorRefs(monitors));
  const left = $derived(Math.min(...monitors.map((m) => m.x)));
  const top = $derived(Math.min(...monitors.map((m) => m.y)));
  const across = $derived(Math.max(...monitors.map((m) => m.x + m.width)) - left);
  const down = $derived(Math.max(...monitors.map((m) => m.y + m.height)) - top);
  const scale = $derived(Math.min(width / across, height / down));

  /** The first entry lies on top. Minimized ones are not on any screen. */
  const windows = $derived(
    entries.flatMap(({ id, kind, name, target, window }, order) => {
      if (!window || window.state === 'minimized') return [];
      const m = monitors[monitorAt(window.monitor, refs)]!;
      const { x, y, w, h } = window.state === 'maximized' ? { x: 0, y: 0, w: 1, h: 1 } : window;
      const box = { x: (m.workX + x * m.workWidth - left) * scale, y: (m.workY + y * m.workHeight - top) * scale, w: w * m.workWidth * scale, h: h * m.workHeight * scale };
      return [{ id, kind, name, target, box, z: entries.length - order, icon: Math.min(28, Math.min(box.w, box.h) * 0.6) }];
    }),
  );
</script>

<div class="picture" style:width="{width}px" style:height="{height}px" aria-hidden="true">
  <div class="desk" style:width="{across * scale}px" style:height="{down * scale}px">
    {#each monitors as m (m.index)}
      <span class="screen" style:left="{(m.x - left) * scale}px" style:top="{(m.y - top) * scale}px" style:width="{m.width * scale}px" style:height="{m.height * scale}px"></span>
    {/each}
    {#each windows as { id, kind, name, target, box, z, icon } (id)}
      <span class="window" style:left="{box.x}px" style:top="{box.y}px" style:width="{box.w}px" style:height="{box.h}px" style:z-index={z}>
        {#if icon >= 9}<EntryIcon {kind} {name} {target} size={icon} />{/if}
      </span>
    {/each}
  </div>
</div>

<style>
  .picture { display: grid; place-items: center start; flex: none; margin: 3px; }
  .desk { position: relative; isolation: isolate; }
  .screen, .window { position: absolute; }
  .screen { border: 2px solid var(--surface); border-radius: 7px; background: rgb(var(--text-rgb) / 0.07); background-clip: padding-box; box-shadow: 0 0 0 1.5px rgb(var(--text-rgb) / 0.34); }
  .window { display: grid; place-items: center; border: 2px solid var(--surface); border-radius: 7px; background: color-mix(in oklab, var(--accent) 26%, var(--surface)); overflow: hidden; }
</style>
