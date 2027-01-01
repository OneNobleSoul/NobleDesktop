<script lang="ts">
  // Draws one companion. Movement and behaviour live in brain.ts.
  import { untrack } from 'svelte';
  import { prefersReducedMotion } from 'svelte/motion';
  import { local } from '../state/i18n.svelte';
  import type { Wear } from '../types';
  import Animal from './Animal.svelte';
  import { skinDef, type Pose } from './skins';
  import { buildFor } from './rig/builds';
  import { Artist, Frame } from './rig/frame';
  import { Motion, type MotionInput } from './rig/motion';
  import { pixelInks } from './rig/inks';
  import { PixelArtist, PixelFrame } from './rig/pixel';
  import { paint } from './rig/paint';
  import type { BodyMotion } from './rig/body-motion';
  import { Loop } from './loop';

  interface Props {
    skin: string;
    pose?: Pose;
    facing?: 'left' | 'right';
    /** Height in px. */
    size?: number;
    /** Direction of the eyes, -1..1 each. */
    gaze?: { x: number; y: number };
    /** False draws a still, for thumbnails. */
    animated?: boolean;
    /** Movement on the screen. Read once per frame, so it can change without being reactive. */
    body?: BodyMotion;
    wear?: Wear;
  }
  let { skin, pose = 'sit', facing = 'right', size = 96, gaze = { x: 0, y: 0 }, animated = true, body, wear }: Props = $props();
  const id = $props.id();
  const def = $derived(skinDef(skin));
  const build = $derived(buildFor(def));
  const colors = $derived(paint(def.coat));
  const pixels = $derived(def.coat.finish === 'pixel' ? { artist: new PixelArtist(build, def.coat), inks: pixelInks(def.coat) } : undefined);
  const artist = $derived(new Artist(build, def.coat));
  const alive = $derived(animated && !prefersReducedMotion.current);

  const mirror = $derived(facing === 'left' ? -1 : 1);
  const still = $derived.by(() => {
    const m = new Motion(build, pose);
    return artist.draw(m.rig, 0, gaze.x * mirror, gaze.y, new Frame());
  });
  const stillGrid = $derived(pixels && pixels.artist.draw(new Motion(build, pose).rig, 0, gaze.x * mirror, new PixelFrame(), wear));
  let side = $state(1);
  let live = $state.raw<Frame>();
  let liveGrid = $state.raw<PixelFrame>();
  const f = $derived(alive && live ? live : still);
  const grid = $derived(alive && liveGrid ? liveGrid : stillGrid);

  let loop: Loop | undefined;
  $effect(() => {
    if (!alive) return;
    const draw = artist;
    const dots = pixels?.artist;
    const grids = [new PixelFrame(), new PixelFrame()] as const;
    const buffers = [new Frame(), new Frame()] as const;
    const motion = new Motion(build, untrack(() => pose));
    motion.side = untrack(() => mirror);
    const input: MotionInput = { pose: 'sit', tilt: 0, squash: 0, side: 1, nod: false, gazeX: 0, gazeY: 0 };
    let turn = 0;
    let walked = body?.walked ?? 0;

    const own = new Loop((dt) => {
      input.pose = pose;
      input.side = mirror;
      input.gazeX = gaze.x * mirror;
      input.gazeY = gaze.y;
      if (body) {
        input.tilt = body.tilt;
        input.squash = body.squash;
        input.nod = body.nod;
        input.travel = ((body.walked - walked) * 200) / size;
        walked = body.walked;
      }
      motion.step(Math.min(0.2, dt), input);
      turn = 1 - turn;
      side = motion.side;
      if (dots) liveGrid = dots.draw(motion.rig, motion.sway, motion.gazeX, grids[turn]!, wear);
      else live = draw.draw(motion.rig, motion.sway, motion.gazeX, motion.gazeY, buffers[turn]!);
      // Pixel art moves in visible steps, anything faster would only shimmer. Scratching needs more of them, or strokes get lost.
      return Math.max(motion.wait, !dots ? 0 : pose === 'scratch' ? 41 : 90);
    });
    loop = own;
    own.start();
    return () => {
      own.stop();
      live = liveGrid = undefined;
    };
  });

  // A new pose must not wait for the slow rhythm of rest.
  $effect(() => {
    void [pose, facing];
    loop?.kick();
  });
</script>

<svg width={size} height={size} viewBox="-100 -188 200 200" overflow="visible" role="img" aria-label={local(def.name)} data-pose={pose}>
  <g transform="scale({alive && (live || liveGrid) ? side : mirror} 1)">
    {#if pixels && grid}
      <g shape-rendering="crispEdges">{#each grid.d as d, i (i)}{#if d}<path {d} fill={pixels.inks[i]} />{/if}{/each}</g>
    {:else}
      <Animal {f} coat={def.coat} {build} paint={colors} {id} {wear} />
    {/if}
  </g>
</svg>
