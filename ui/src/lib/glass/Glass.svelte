<script lang="ts">
  // Surface in the material of the current look. Used by widgets, dock and flyouts.
  // Windows are transparent, so CSS cannot blur the wallpaper of another window. The see-through
  // materials draw the part of the wallpaper behind them on their own.
  import { untrack, type Snippet } from 'svelte';
  import type { Material } from '../types';
  import { app } from '../state/app.svelte';
  import { backdrop as wallpaper, view } from './backdrop.svelte';
  import { optics, skinOf, UNKNOWN } from './materials';
  import { paintGlass } from './paint';
  import { extremes } from './samples';
  import { sourceArea, type Area } from './screen';
  import { provideTexture, type TextureName } from './textures';
  import { remeasure, track } from './track';

  interface Props {
    material?: Material;
    radius?: number;
    class?: string;
    /** `none` for places that already lie on a picture in the same window. */
    backdrop?: 'scene' | 'none';
    children: Snippet;
  }
  let { material, radius, class: extra = '', backdrop = 'scene', children }: Props = $props();

  const TEXTURES: Partial<Record<Material, TextureName>> = { paper: 'fibre', brushedMetal: 'brushed', carbon: 'carbon' };

  let root: HTMLDivElement;
  let canvases = $state<HTMLCanvasElement[]>([]);
  let area = $state.raw<Area>();
  /** The canvas in front. A new picture fades in on the other one. */
  let front = $state(0);
  let painted: unknown;

  const look = $derived(app.settings.appearance);
  const m = $derived(material ?? look.surface.material);
  const corner = $derived(radius ?? look.surface.radius);
  const lens = $derived(backdrop === 'scene' ? optics[m] : undefined);
  const shot = $derived(lens ? wallpaper.shot : undefined);

  const behind = $derived.by(() => {
    if (!shot?.samples || !area) return UNKNOWN;
    const picture = shot.still;
    const a = sourceArea(area, view(), picture);
    return extremes(shot.samples, { x: a.x / picture.width, y: a.y / picture.height, w: a.w / picture.width, h: a.h / picture.height });
  });
  const skin = $derived(skinOf(m, look, behind));
  const style = $derived(Object.entries(skin.vars).map(([k, v]) => `${k}:${v}`).join(';'));

  $effect(() => (lens ? wallpaper.use() : undefined));
  $effect(() => (lens ? track(root, (next) => (area = next)) : undefined));
  $effect(() => {
    // Moving a widget with the keyboard or from the hub only changes the settings.
    void look.widgets;
    remeasure();
  });
  $effect(() => {
    provideTexture('grain');
    const texture = TEXTURES[m];
    if (texture) provideTexture(texture);
  });

  $effect(() => {
    if (!lens || !shot || !area || area.w < 1 || area.h < 1) return;
    const shown = untrack(() => front);
    const next = painted !== undefined && painted !== shot ? 1 - shown : shown;
    const canvas = canvases[next];
    const ctx = canvas?.getContext('2d');
    if (!canvas || !ctx) return;
    // Blurred pictures have no details, a quarter of the resolution is enough.
    const scale = lens.blur > 10 ? 0.25 : Math.min(1, window.devicePixelRatio);
    const w = Math.max(2, Math.round(area.w * scale));
    const h = Math.max(2, Math.round(area.h * scale));
    if (canvas.width !== w) canvas.width = w;
    if (canvas.height !== h) canvas.height = h;
    const picture = wallpaper.soft(shot, lens);
    paintGlass(ctx, picture, sourceArea(area, view(), picture), { w, h, radius: corner * scale, scale }, lens);
    painted = shot;
    front = next;
  });
</script>

<div bind:this={root} class={['glass', m, extra, { drawn: shot, pierced: optics[m] && !shot }]} {style} style:--radius="{corner}px">
  {#if lens}
    {#each [0, 1] as i (i)}
      <canvas bind:this={canvases[i]} class={['picture', { front: front === i }]} aria-hidden="true"></canvas>
    {/each}
  {/if}
  <span class="tint" aria-hidden="true"></span>
  <span class="grain" aria-hidden="true"></span>
  {@render children()}
  <span class="rim" aria-hidden="true"></span>
</div>

<style>
  .glass {
    position: relative;
    isolation: isolate;
    overflow: hidden;
    border-radius: var(--radius);
    color: var(--text);
    /* Declared again, because the ones on the root were computed with the text colour of the palette. */
    --line: rgb(var(--text-rgb) / 0.14);
    --hover: rgb(var(--text-rgb) / 0.08);
    --press: rgb(var(--text-rgb) / 0.13);
    --base: rgb(var(--glass-base));
    --edge: 1px;
    /* Strongest shade and highlight of this material, see materials.ts. */
    --shade: rgb(0 0 0 / var(--glass-down));
    --shine: rgb(255 255 255 / var(--glass-up));
    --rim: linear-gradient(172deg, rgb(255 255 255 / 0.5), rgb(255 255 255 / 0.13) 32%, rgb(255 255 255 / 0.05) 68%, rgb(255 255 255 / 0.2));
    box-shadow: 0 0 0 0.5px rgb(0 0 0 / 0.2), 0 1px 2px rgb(0 0 0 / 0.14), 0 12px 30px -8px rgb(0 0 0 / 0.32);
  }

  .picture, .tint, .grain, .rim { position: absolute; inset: 0; width: 100%; height: 100%; border-radius: inherit; pointer-events: none; }
  .picture { z-index: -4; }
  .picture.front { z-index: -3; animation: appear 1.6s ease-in-out; }
  @keyframes appear { from { opacity: 0; } }

  .tint { z-index: -2; background: rgb(var(--glass-base) / var(--glass-opacity)); transition: background-color 1.2s; }
  .pierced .tint { backdrop-filter: blur(18px) saturate(1.3); }
  .grain { z-index: -1; background: var(--glass-grain); }

  /* A border with a gradient: the mask leaves only the outermost pixels. */
  .rim {
    z-index: 1;
    padding: var(--edge);
    background: var(--rim);
    mask: linear-gradient(#000 0 0) content-box exclude, linear-gradient(#000 0 0);
  }

  .frostedGlass .tint { box-shadow: inset 0 14px 28px -20px rgb(255 255 255 / 0.4); }

  .smokedGlass { --rim: linear-gradient(172deg, rgb(255 255 255 / 0.3), rgb(255 255 255 / 0.07) 35%, rgb(255 255 255 / 0.03) 70%, rgb(255 255 255 / 0.12)); }
  .smokedGlass .tint { box-shadow: inset 0 -40px 60px -30px rgb(0 0 0 / 0.35); }

  .tintedGlass { --rim: linear-gradient(172deg, rgb(var(--accent-rgb) / 0.75), rgb(var(--accent-rgb) / 0.22) 38%, rgb(var(--accent-rgb) / 0.12) 70%, rgb(var(--accent-rgb) / 0.4)); }

  .liquidGlass { --rim: linear-gradient(135deg, rgb(255 255 255 / 0.85), rgb(255 255 255 / 0.12) 30%, rgb(255 255 255 / 0.06) 65%, rgb(255 255 255 / 0.6)); }
  .liquidGlass .tint {
    box-shadow: inset 2px 2px 3px -1px rgb(255 255 255 / 0.45), inset -2px -2px 3px -1px rgb(255 255 255 / 0.25), inset 0 0 16px rgb(255 255 255 / 0.14);
  }

  .prismGlass {
    --edge: 1.5px;
    --rim: conic-gradient(from 210deg, #ff8fb8, #ffd37a, #a6f3b4, #7fdcff, #b79bff, #ff9fd6, #ff8fb8);
  }
  .prismGlass .rim { opacity: 0.85; }
  .prismGlass .tint {
    box-shadow: inset 10px 8px 18px -12px rgb(255 120 170 / 0.5), inset -10px -8px 18px -12px rgb(110 200 255 / 0.55), inset 0 0 12px rgb(255 255 255 / 0.12);
  }

  .paper { --rim: linear-gradient(180deg, rgb(255 255 255 / 0.4), rgb(255 255 255 / 0.06) 20%, rgb(0 0 0 / 0.07)); box-shadow: 0 0.5px 1px rgb(0 0 0 / 0.24), 0 3px 6px -2px rgb(0 0 0 / 0.16), 0 14px 24px -14px rgb(0 0 0 / 0.36); }
  .paper .tint { background: var(--glass-fibre), var(--base); }

  .brushedMetal { --edge: 1.5px; --rim: linear-gradient(180deg, rgb(255 255 255 / 0.55), rgb(255 255 255 / 0.12) 12%, rgb(0 0 0 / 0.16) 88%, rgb(0 0 0 / 0.4)); }
  .brushedMetal .tint {
    background:
      linear-gradient(102deg, var(--shine), transparent 24%, var(--shine) 46%, transparent 68%, var(--shine)),
      var(--glass-brushed), linear-gradient(180deg, transparent 40%, var(--shade)), var(--base);
  }

  .chrome {
    --edge: 3px;
    --rim: linear-gradient(180deg, #ffffff, #aab4c0 16%, #f3f6f9 34%, #5b6673 50%, #8b96a3 58%, #eef2f6 78%, #76818e);
  }
  .chrome .tint {
    background: linear-gradient(180deg, var(--shine), transparent 46%, var(--shade) 51%, transparent 82%, var(--shine) 118%), var(--base);
    box-shadow: inset 0 0 0 4px rgb(0 0 0 / 0.35), inset 0 6px 10px rgb(0 0 0 / 0.18);
  }

  .gold { --edge: 2px; --rim: linear-gradient(140deg, #fff2c2, #b98a34 24%, #ffe9a8 44%, #8f661f 66%, #f3d585 86%, #a97b2a); }
  .gold .tint {
    background: linear-gradient(118deg, rgb(255 224 150 / var(--glass-up)), transparent 34%, rgb(255 224 150 / calc(var(--glass-up) * 0.7)) 62%, transparent 88%), linear-gradient(180deg, transparent 35%, var(--shade)), var(--base);
    box-shadow: inset 0 0 0 3px rgb(60 36 6 / 0.35);
  }

  .carbon { --rim: linear-gradient(172deg, rgb(255 255 255 / 0.34), rgb(255 255 255 / 0.06) 30%, rgb(255 255 255 / 0.03) 75%, rgb(255 255 255 / 0.12)); }
  .carbon .tint { background: linear-gradient(168deg, var(--shine), transparent 42%), var(--glass-carbon), var(--base); }

  .flat { --rim: rgb(var(--text-rgb) / 0.1); box-shadow: 0 2px 10px -4px rgb(0 0 0 / 0.22); }
  .flat .tint { background: var(--base); }
  .flat .grain, .paper .grain, .carbon .grain { display: none; }
</style>
